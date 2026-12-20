// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/generators.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::redline_error;
use crate::experimental::redline::copies::lib::memory::make_unique_u32;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelector};
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, case, chain,
    class, class_decl, class_field, class_field_expression, class_method, class_method_expression, const_, continue_,
    counted_loop, do_while, expr_stmt, for_in, for_of, function, function_decl, id, if_, index, labeled, let_, logical,
    make, member, method, native, new_target, null, num, object, private_id, private_member, prop, prop_expression,
    return_, seq, spread, str_, switch, template, this_, throw, try_, unary, undefined, update, while_, yield_,
};
use crate::experimental::redline::core_::builder::{
    Builder, BuilderContext, BuilderSlot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, DiscoveredApi, DiscoveredApiKind, DiscoveredMember, Environment, NativeFunction,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, Selector, SelectorRegistry, SelectorRegistryEntry, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WEIGHTED_SELECTOR_NAME, WeightedSelector};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, AssignOp, AssignmentPattern, BinaryOp, CallExpression, ClassBody, Expression,
    FunctionData, FunctionDeclaration, Identifier, LogicalOp, MemberExpression, MethodKind, Node, NumericLiteral,
    ObjectExpression, ObjectPattern, RestElement, SpreadElement, Statement, StaticBlock, StringLiteral, Super,
    SwitchCase, TaggedTemplateExpression, UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration,
    VariableDeclarator, VariableKind, WithStatement,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::api_generators::{ApiGenerator, api_generators};
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, Generator, GeneratorSet};
use crate::experimental::redline::generators::members::{
    ClassMemberPlan, ClassMemberSettings, ScopedPrivateNames, build_class_members, gen_class_member,
    gen_literal_member, gen_private_access, gen_super_access, known_key_of, plan_class_members, record_class_keys,
    record_store,
};
use crate::experimental::redline::generators::shapes_generators::{ShapesGenerator, any_iterable, shapes_generators};
use crate::experimental::redline::generators::template_generators::template_generators;
use crate::experimental::redline::generators::typing_generators::{
    ArgumentLists, iterable_source, register_typing_generators,
};
use crate::experimental::redline::generators::values_generators::{
    add_value_generators, gen_using_block, maybe_insert_gc_native, native_arguments_for,
};
use crate::experimental::redline::generators::wasm_module::{WasmModule, WasmSignature, random_wasm_module, wasm_type};
use crate::lib::functional;
use crate::lib::algorithm::{find_wrap_iter, find_wrap_iter_3, min};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    Delete, UniquePtrGeneratorAdaptiveSelector, UniquePtrGeneratorSelector, UniquePtrGeneratorWeightedSelector,
    allocator, default_delete, make_unique, make_unique_with_args_i8, make_unique_with_args_string_pair, unique_ptr,
};
use crate::lib::optional::{OptionalDestructBaseTrue, __optional_storage_base, optional};
use crate::lib::string::{add, add_str, add_str_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::{CallWithSeed, Call_3};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorGenerator, VectorStringPairF64, VectorStringViewExpression, VectorStringViewI32, vector};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize, to_string_usize};

impl Generator {
    pub unsafe fn applicable(this: *const Self, ctx: *const GenContext) -> bool {
        let s = &raw const (*ctx).syntax;
        if ((*this).requirements & GenRequirement::NeedsFunction as u32) != 0
            && (!(*s).in_function || (*s).in_static_block || (*s).in_class_field)
        {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsAsync as u32) != 0 && (!(*s).in_async || (*s).in_static_block) {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsGenerator as u32) != 0 && !(*s).in_generator {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsLoop as u32) != 0 && !(*s).in_loop {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsBreak as u32) != 0 && !BuilderContext::break_allowed(s) {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsSloppy as u32) != 0 && (*s).strict {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsArguments as u32) != 0 && !(*s).has_arguments {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsThis as u32) != 0 && !(*s).has_this {
            return false;
        }
        if ((*this).requirements & GenRequirement::Recursive as u32) != 0 && (*ctx).depth >= (*ctx).max_depth {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsMethod as u32) != 0 && !(*s).in_method {
            return false;
        }
        if ((*this).requirements & GenRequirement::NeedsPrivate as u32) != 0
            && vector::<PrivateName, allocator<PrivateName>>::empty(&raw const (*s).private_names)
        {
            return false;
        }
        // Member generators run only at a member slot of their kind, and only
        // they run at member slots.
        let class_slot = !(*ctx).member_owner.is_null() && (*(*ctx).member_owner).is::<{ ClassBody::KIND as u8 }>();
        let literal_slot = !(*ctx).member_owner.is_null() && !class_slot;
        if (((*this).requirements & GenRequirement::ClassSlot as u32) != 0) != class_slot
            || (((*this).requirements & GenRequirement::LiteralSlot as u32) != 0) != literal_slot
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
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
}

impl FnGenerator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FnGeneratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Generator::destroy(this as *mut Generator); }
}

rt::forward!(FnGenerator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FnGenerator {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut string,
        description: string_view,
        weight: f64,
        requirements: u32,
        fn_: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
        >,
    ) {
        Generator::construct(
            this as *mut Generator,
            &mut rt::scoped(string::new_move(name)).0,
            description,
            weight,
            requirements,
        );
        (*this).base.base.vptr = rt::table!(FN_GENERATOR_VTABLE);
        (*this).fn_ = fn_;
    }

    #[inline]
    pub unsafe fn generate(
        this: *mut Self,
        ctx: *mut GenContext,
        out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) -> bool {
        let mut cg = CodeGen::new(ctx);
        rt::known((*this).fn_)(ctx, &raw mut cg, out)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FnGeneratorVtable {
    pub destroy: unsafe fn(*mut FnGenerator),
    pub delete: unsafe fn(*mut FnGenerator),
    pub description: unsafe fn(*const FnGenerator) -> string_view,
    pub generate:
        unsafe fn(*mut FnGenerator, *mut GenContext, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
}

pub static FN_GENERATOR_VTABLE: rt::Const<(rt::VTable<FnGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FnGeneratorVtable {
        destroy: FnGenerator::destroy,
        delete: |p0| unsafe {
            FnGenerator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Generator::description(p0 as *const Generator) },
        generate: FnGenerator::generate,
    },
},));

/// Shorthands.
pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut vector<*mut Statement, allocator<*mut Statement>>, s: *mut Statement) -> *mut Statement {
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, s);
    s
}

/// The name declared by the last cg.Declare() (it registers the variable at
/// the front of the visible list).
pub unsafe fn last_declared(ctx: *mut GenContext) -> string_view {
    (*vector::<Variable, allocator<Variable>>::front_mut(&raw mut (*ctx).visible)).name
}

/// A loop counter bound that is small most of the time.
pub unsafe fn loop_count(r: *mut Random) -> f64 {
    // Mostly small: a handful of iterations is enough to warm up feedback,
    // and %OptimizeOsr()/%optimize_function_on_next_call() replace long warm-up
    // loops (which only cost time and timeouts).
    *(LOOP_COUNT_COUNTS.p() as *const f64).add(Random::index(r, rt::len(LOOP_COUNT_COUNTS.p())))
}

/// Mostly small: a handful of iterations is enough to warm up feedback,
/// and %OptimizeOsr()/%optimize_function_on_next_call() replace long warm-up
/// loops (which only cost time and timeouts).
pub static LOOP_COUNT_COUNTS: rt::Const<[f64; 15]> =
    rt::Const::new([1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 8.0, 1e01, 1e01, 16.0, 2e01, 32.0, 1e02, 1e03]);

pub static INNER_BODY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_inner_body_max_statements() {
    Tunable::construct(
        INNER_BODY_MAX_STATEMENTS.p(),
        string_view::of(c"generators.InnerBody.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a nested if/try body unless the generator asks for another bound"),
    );
}

/// A nested body for a loop/if/try at this position.
pub unsafe fn inner_body(
    ret: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    in_loop: bool,
    in_switch: bool,
    max_statements: i32,
) {
    rt::object!(inner = GenContext::inner(ctx, in_loop, in_switch));
    CodeGen::body(
        ret,
        cg,
        inner,
        1i32.wrapping_add(Random::small_count(GenContext::rng(ctx), max_statements.wrapping_sub(1), 0.5)),
    );
}

/// The context of a class field initializer at this position: strict code
/// with `this`, but without `arguments`.
pub unsafe fn class_field_context(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    core::mem::forget(_nested);
}

/// The context of the body of a plain class method at this position.
pub unsafe fn class_method_context(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::nested(ret, ctx, true, false, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_method = true;
    core::mem::forget(_nested);
}

// --- value declarations
// ---------------------------------------------------------

pub unsafe fn gen_wasm_module(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    rt::object!(WasmModule, m = random_wasm_module(GenContext::rng(ctx)));
    // Create Uint8Array with the bytes
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        byte_exprs = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    vector::<*mut Expression, allocator<*mut Expression>>::reserve(
        &raw mut byte_exprs,
        vector::<u8, allocator<u8>>::size(&raw const (*m).bytes),
    );
    for b in rt::values(
        vector::<u8, allocator<u8>>::begin_mut(&raw mut (*m).bytes).__i,
        vector::<u8, allocator<u8>>::end_mut(&raw mut (*m).bytes).__i,
    ) {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
            &raw mut byte_exprs,
            num(self::t(ctx), b as f64) as *mut Expression,
        );
    }
    let arr = array(
        self::t(ctx),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const byte_exprs)).0,
    ) as *mut Expression;
    let typed_arr = make(
        self::t(ctx),
        id(self::t(ctx), string_view::of(c"Uint8Array")) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[arr]),
        ))
        .0,
    ) as *mut Expression;
    let bytes_name = Builder::fresh_name((*ctx).builder, string_view::of(c"bytes"));
    let bytes_decl = const_(self::t(ctx), bytes_name, typed_arr) as *mut Statement;
    push(out, bytes_decl);
    GenContext::declare(ctx, bytes_name, JsType::Object, true);
    // Create import object {m: {f0: ..., f1: ...}}
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, m_props = vector::<*mut Node, allocator<*mut Node>>::new());
    let mut i: usize = 0;
    while i < vector::<WasmSignature, allocator<WasmSignature>>::size(&raw const (*m).imports) {
        {
            let mut func_expr = CodeGen::callable(cg);
            if func_expr.is_null() {
                func_expr = arrow_expr(
                    self::t(ctx),
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    num(self::t(ctx), 0.0) as *mut Expression,
                    false,
                ) as *mut Expression;
            }
            let mut fname = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(&raw mut fname, c"f".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _fname = rt::guard(&raw mut fname);
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut m_props,
                prop(self::t(ctx), string::to_string_view(&raw const fname), func_expr) as *mut Node,
            );
        }
        i += 1;
    }
    let m_obj = object(
        self::t(ctx),
        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_copy(&raw const m_props)).0,
    ) as *mut Expression;
    let import_obj = object(
        self::t(ctx),
        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
            prop(self::t(ctx), string_view::of(c"m"), m_obj) as *mut Node,
        ])))
        .0,
    ) as *mut Expression;
    // new WebAssembly.Module(bytes)
    let module_expr = make(
        self::t(ctx),
        member(
            self::t(ctx),
            id(self::t(ctx), string_view::of(c"WebAssembly")) as *mut Expression,
            string_view::of(c"Module"),
        ) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[id(self::t(ctx), bytes_name) as *mut Expression]),
        ))
        .0,
    ) as *mut Expression;
    let module_name = Builder::fresh_name((*ctx).builder, string_view::of(c"module"));
    let module_decl = const_(self::t(ctx), module_name, module_expr) as *mut Statement;
    push(out, module_decl);
    GenContext::declare(ctx, module_name, JsType::Object, true);
    // new WebAssembly.Instance(module, import_obj)
    let instance_expr = make(
        self::t(ctx),
        member(
            self::t(ctx),
            id(self::t(ctx), string_view::of(c"WebAssembly")) as *mut Expression,
            string_view::of(c"Instance"),
        ) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[id(self::t(ctx), module_name) as *mut Expression, import_obj]),
        ))
        .0,
    ) as *mut Expression;
    let instance_name = Builder::fresh_name((*ctx).builder, string_view::of(c"instance"));
    let instance_decl = const_(self::t(ctx), instance_name, instance_expr) as *mut Statement;
    push(out, instance_decl);
    GenContext::declare(ctx, instance_name, JsType::Object, true);
    // exports = instance.exports
    let exports_expr =
        member(self::t(ctx), id(self::t(ctx), instance_name) as *mut Expression, string_view::of(c"exports"))
            as *mut Expression;
    let exports_name = Builder::fresh_name((*ctx).builder, string_view::of(c"exports"));
    let exports_decl = const_(self::t(ctx), exports_name, exports_expr) as *mut Statement;
    push(out, exports_decl);
    GenContext::declare(ctx, exports_name, JsType::Object, true);
    // exported functions
    let mut i: usize = 0;
    while i < vector::<WasmSignature, allocator<WasmSignature>>::size(&raw const (*m).functions) {
        {
            let mut ename = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(&raw mut ename, c"e".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _ename = rt::guard(&raw mut ename);
            let func_load = member(
                self::t(ctx),
                id(self::t(ctx), exports_name) as *mut Expression,
                string::to_string_view(&raw const ename),
            ) as *mut Expression;
            let func_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
            let func_decl = const_(self::t(ctx), func_name, func_load) as *mut Statement;
            push(out, func_decl);
            GenContext::declare(ctx, func_name, JsType::Function, true);
            // Call it 1-3 times
            let calls: i32 = 1i32.wrapping_add(Random::index(GenContext::rng(ctx), 3) as i32);
            for _ in 0..calls {
                rt::scoped!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    args = vector::<*mut Expression, allocator<*mut Expression>>::new()
                );
                let range = &raw mut (*vector::<WasmSignature, allocator<WasmSignature>>::index_mut(
                    &raw mut (*m).functions,
                    i,
                ))
                .params;
                for t in rt::values(
                    vector::<u8, allocator<u8>>::begin_mut(range).__i,
                    vector::<u8, allocator<u8>>::end_mut(range).__i,
                ) {
                    if t == wasm_type::I64 {
                        {
                            rt::temp!(t_2, string);
                            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                                &raw mut args,
                                bigint(
                                    self::t(ctx),
                                    string::to_string_view({
                                        to_string_isize(t_2.p(), Random::range(GenContext::rng(ctx), 0, 100));
                                        t_2.live()
                                    }),
                                ) as *mut Expression,
                            );
                        }
                    } else {
                        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                            &raw mut args,
                            num(self::t(ctx), Random::double(GenContext::rng(ctx)) * 1e02) as *mut Expression,
                        );
                    }
                }
                let call_expr = call(
                    self::t(ctx),
                    id(self::t(ctx), func_name) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const args)).0,
                ) as *mut Expression;
                push(out, CodeGen::stmt(cg, call_expr));
            }
        }
        i += 1;
    }
    if (*m).memory {
        let mem_load = member(self::t(ctx), id(self::t(ctx), exports_name) as *mut Expression, string_view::of(c"mem"))
            as *mut Expression;
        let mem_name = Builder::fresh_name((*ctx).builder, string_view::of(c"mem"));
        let mem_decl = const_(self::t(ctx), mem_name, mem_load) as *mut Statement;
        push(out, mem_decl);
        GenContext::declare(ctx, mem_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let buf_load =
                member(self::t(ctx), id(self::t(ctx), mem_name) as *mut Expression, string_view::of(c"buffer"))
                    as *mut Expression;
            let view_expr = make(
                self::t(ctx),
                id(self::t(ctx), string_view::of(c"Uint8Array")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[buf_load]),
                ))
                .0,
            ) as *mut Expression;
            let view_name = Builder::fresh_name((*ctx).builder, string_view::of(c"view"));
            let view_decl = const_(self::t(ctx), view_name, view_expr) as *mut Statement;
            push(out, view_decl);
            GenContext::declare(ctx, view_name, JsType::TypedArray, true);
        } else {
            let grow_call = call_method(
                self::t(ctx),
                id(self::t(ctx), mem_name) as *mut Expression,
                string_view::of(c"grow"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[num(self::t(ctx), 1.0) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression;
            push(out, CodeGen::stmt(cg, grow_call));
        }
    }
    if (*m).table {
        let tab_load = member(self::t(ctx), id(self::t(ctx), exports_name) as *mut Expression, string_view::of(c"tab"))
            as *mut Expression;
        let tab_name = Builder::fresh_name((*ctx).builder, string_view::of(c"tab"));
        let tab_decl = const_(self::t(ctx), tab_name, tab_load) as *mut Statement;
        push(out, tab_decl);
        GenContext::declare(ctx, tab_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let get_call = call_method(
                self::t(ctx),
                id(self::t(ctx), tab_name) as *mut Expression,
                string_view::of(c"get"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[num(self::t(ctx), 0.0) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression;
            push(out, CodeGen::stmt(cg, get_call));
        } else {
            let len_load =
                member(self::t(ctx), id(self::t(ctx), tab_name) as *mut Expression, string_view::of(c"length"))
                    as *mut Expression;
            push(out, CodeGen::stmt(cg, len_load));
        }
    }
    let mut g_idx: i32 = 0;
    for t in rt::values(
        vector::<u8, allocator<u8>>::begin_mut(&raw mut (*m).globals).__i,
        vector::<u8, allocator<u8>>::end_mut(&raw mut (*m).globals).__i,
    ) {
        let mut gname = rt::room!(string);
        {
            rt::temp!(t_2, string);
            add_str(&raw mut gname, c"g".as_ptr(), {
                to_string(t_2.p(), g_idx);
                t_2.live()
            });
        }
        let _gname = rt::guard(&raw mut gname);
        g_idx = g_idx.wrapping_add(1);
        let glob_load = member(
            self::t(ctx),
            id(self::t(ctx), exports_name) as *mut Expression,
            string::to_string_view(&raw const gname),
        ) as *mut Expression;
        let glob_name = Builder::fresh_name((*ctx).builder, string_view::of(c"g"));
        let glob_decl = const_(self::t(ctx), glob_name, glob_load) as *mut Statement;
        push(out, glob_decl);
        GenContext::declare(ctx, glob_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let val_load =
                member(self::t(ctx), id(self::t(ctx), glob_name) as *mut Expression, string_view::of(c"value"))
                    as *mut Expression;
            push(out, CodeGen::stmt(cg, val_load));
        } else {
            let val_store = assign(
                self::t(ctx),
                member(self::t(ctx), id(self::t(ctx), glob_name) as *mut Expression, string_view::of(c"value"))
                    as *mut Expression,
                if t == wasm_type::I64 {
                    bigint(self::t(ctx), string_view::of(c"42")) as *mut Expression
                } else {
                    num(self::t(ctx), 42.0) as *mut Expression
                },
                AssignOp::Assign,
            ) as *mut Expression;
            push(out, CodeGen::stmt(cg, val_store));
        }
    }
    true
}

pub unsafe fn gen_integer_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::integer(cg), JsType::Number, string_view::of(c"v")));
    true
}

pub static FLOAT_DECL_INTERESTING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_float_decl_interesting_chance() {
    Tunable::construct(
        FLOAT_DECL_INTERESTING_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::chance(r, Tunable::call(FLOAT_DECL_INTERESTING_CHANCE.p())) {
        num(t(ctx), *Random::pick::<f64>(r, Environment::numbers((*ctx).env))) as *mut Expression
    } else {
        CodeGen::number(cg)
    };
    push(out, CodeGen::declare(cg, v, JsType::Number, string_view::of(c"v")));
    true
}

pub unsafe fn gen_string_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::string(cg), JsType::String, string_view::of(c"s")));
    true
}

pub unsafe fn gen_boolean_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::boolean(cg), JsType::Boolean, string_view::of(c"b")));
    true
}

pub unsafe fn gen_bigint_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::bigint(cg), JsType::BigInt, string_view::of(c"n")));
    true
}

pub unsafe fn gen_regexp_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::regexp(cg), JsType::RegExp, string_view::of(c"re")));
    true
}

pub unsafe fn gen_nullish_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::nullish(cg), JsType::Nullish, string_view::of(c"v")));
    true
}

pub static UNINITIALIZED_DECL_BRANCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_uninitialized_decl_branch_chance() {
    Tunable::construct(
        UNINITIALIZED_DECL_BRANCH_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
    push(out, let_(t, name, std::ptr::null_mut::<Expression>()) as *mut Statement);
    GenContext::declare(ctx, name, JsType::Number, false);
    if Random::chance(GenContext::rng(ctx), Tunable::call(UNINITIALIZED_DECL_BRANCH_CHANCE.p())) {
        let test = CodeGen::condition(cg, 0);
        let value = CodeGen::value(cg, JsType::Number, 0);
        push(
            out,
            if_(
                t,
                test,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::stmt(
                            cg,
                            assign(t, id(t, name) as *mut Expression, value, AssignOp::Assign) as *mut Expression,
                        )]),
                    ))
                    .0,
                ) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    true
}

pub unsafe fn gen_symbol_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::coin(r) {
        call(
            t(ctx),
            id(t(ctx), string_view::of(c"Symbol")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::string(cg)]),
            ))
            .0,
        ) as *mut Expression
    } else {
        member(
            t(ctx),
            id(t(ctx), string_view::of(c"Symbol")) as *mut Expression,
            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"iterator".as_ptr(),
                    c"toPrimitive".as_ptr(),
                    c"hasInstance".as_ptr(),
                    c"species".as_ptr(),
                    c"toStringTag".as_ptr(),
                    c"asyncIterator".as_ptr(),
                ]),
            )),
        ) as *mut Expression
    };
    push(out, CodeGen::declare(cg, v, JsType::Symbol, string_view::of(c"sym")));
    true
}

pub unsafe fn gen_array_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::array_literal(cg, 0), JsType::Array, string_view::of(c"arr")));
    true
}

pub unsafe fn gen_object_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::object_literal(cg, 0), JsType::Object, string_view::of(c"obj")));
    true
}

pub unsafe fn gen_construct_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(
        vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
        ctors = vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::new()
    );
    let range = Environment::globals((*ctx).env);
    for g in rt::each(
        vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::begin(range).__i,
        vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::end(range).__i,
    ) {
        if (*g).constructible {
            vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::push_back_move(&raw mut ctors, g);
        }
    }
    if vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::empty(&raw const ctors) {
        return false;
    }
    let g = *Random::pick_mut::<*const BuiltinGlobal>(r, &raw mut ctors);
    let v = CodeGen::construct(cg, (*g).instance_type);
    if v.is_null() {
        return false;
    }
    push(out, CodeGen::declare(cg, v, (*g).instance_type, string_view::of(c"o")));
    true
}

pub static TYPED_ARRAY_DECL_SAFE_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_array_decl_safe_max_length() {
    Tunable::construct(
        TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    if (*ctx).cannot_throw {
        // A negative or huge length, a misaligned buffer or a BigInt element
        // throws: `new X(n)` with a valid length only.
        rt::object!(
            vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
            kinds = Environment::constructors_of((*ctx).env, JsType::TypedArray)
        );
        if vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::empty(kinds) {
            return false;
        }
        let length = num(
            t(ctx),
            Random::range(GenContext::rng(ctx), 0, Tunable::as_int(TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p()) as isize)
                as f64,
        ) as *mut Expression;
        push(
            out,
            CodeGen::declare(
                cg,
                make(
                    t(ctx),
                    id(t(ctx), (**Random::pick_mut::<*const BuiltinGlobal>(GenContext::rng(ctx), kinds)).name)
                        as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[length]),
                    ))
                    .0,
                ) as *mut Expression,
                JsType::TypedArray,
                string_view::of(c"ta"),
            ),
        );
        return true;
    }
    let v = CodeGen::construct(cg, JsType::TypedArray);
    if v.is_null() {
        return false;
    }
    push(out, CodeGen::declare(cg, v, JsType::TypedArray, string_view::of(c"ta")));
    true
}

pub unsafe fn gen_computed_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let v = CodeGen::expression(cg, 0);
    push(out, CodeGen::declare(cg, v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub static TEMPLATE_DECL_MIN_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_min_substitutions() {
    Tunable::construct(
        TEMPLATE_DECL_MIN_SUBSTITUTIONS.p(),
        string_view::of(c"generators.TemplateDecl.min_substitutions"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest ${...} substitutions in the template literal"),
    );
}

pub static TEMPLATE_DECL_MAX_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_max_substitutions() {
    Tunable::construct(
        TEMPLATE_DECL_MAX_SUBSTITUTIONS.p(),
        string_view::of(c"generators.TemplateDecl.max_substitutions"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most ${...} substitutions in the template literal"),
    );
}

pub static TEMPLATE_DECL_TAGGED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_tagged_chance() {
    Tunable::construct(
        TEMPLATE_DECL_TAGGED_CHANCE.p(),
        string_view::of(c"generators.TemplateDecl.tagged_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the template is tagged (tag`...`) with a function variable or String.raw"),
    );
}

pub unsafe fn gen_template_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(vector<string_view, allocator<string_view>>, strings = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        expressions = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    let n = Random::range(
        r,
        Tunable::as_int(TEMPLATE_DECL_MIN_SUBSTITUTIONS.p()) as isize,
        Tunable::as_int(TEMPLATE_DECL_MAX_SUBSTITUTIONS.p()) as isize,
    ) as i32;
    for _ in 0..n {
        vector::<string_view, allocator<string_view>>::emplace_back_10::<*const i8>(
            &raw mut strings,
            *(GEN_TEMPLATE_DECL_PARTS.p() as *const *const i8)
                .add(Random::index(r, rt::len(GEN_TEMPLATE_DECL_PARTS.p()))),
        );
        if (*ctx).cannot_throw {
            // The conversion of a symbol, or of an object with a generated
            // toString, can throw: only primitives.
            let type_ = Random::pick_initializer_list::<JsType>(
                r,
                initializer_list::of(&[
                    JsType::Number,
                    JsType::String,
                    JsType::Boolean,
                    JsType::BigInt,
                    JsType::Nullish,
                ]),
            );
            let mut value =
                if Random::coin(r) { CodeGen::variable(cg, type_) } else { std::ptr::null_mut::<Identifier>() }
                    as *mut Expression;
            if {
                rt::temp!(t, vector<Variable, allocator<Variable>>);
                !value.is_null()
                    && vector::<Variable, allocator<Variable>>::empty({
                        Builder::of_type(t.p(), &raw const (*ctx).visible, type_);
                        t.live()
                    })
            } {
                value = std::ptr::null_mut::<Expression>(); // a fallback to a variable of unknown type
            }
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut expressions,
                if !value.is_null() { value } else { CodeGen::literal(cg, type_) },
            );
            continue;
        }
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
            &raw mut expressions,
            CodeGen::value(cg, JsType::Unknown, 1),
        );
    }
    vector::<string_view, allocator<string_view>>::emplace_back_10::<*const i8>(
        &raw mut strings,
        *(GEN_TEMPLATE_DECL_PARTS.p() as *const *const i8).add(Random::index(r, rt::len(GEN_TEMPLATE_DECL_PARTS.p()))),
    );
    let literal = template(
        self::t(ctx),
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_move(&raw mut strings)).0,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut expressions)).0,
    );
    if Random::chance(r, Tunable::call(TEMPLATE_DECL_TAGGED_CHANCE.p())) {
        // The tag gets the array of strings and the substituted values. A
        // generated function can throw: String.raw only, where that matters.
        let mut tag = if (*ctx).cannot_throw {
            std::ptr::null_mut::<Identifier>()
        } else {
            CodeGen::variable(cg, JsType::Function)
        } as *mut Expression;
        if tag.is_null() {
            tag = member(
                self::t(ctx),
                id(self::t(ctx), string_view::of(c"String")) as *mut Expression,
                string_view::of(c"raw"),
            ) as *mut Expression;
        }
        let tagged = Tree::make::<TaggedTemplateExpression>(self::t(ctx), -1, -1);
        (*tagged).tag = tag;
        (*tagged).quasi = literal;
        push(out, CodeGen::declare(cg, tagged as *mut Expression, JsType::Unknown, string_view::of(c"s")));
        return true;
    }
    push(out, CodeGen::declare(cg, literal as *mut Expression, JsType::String, string_view::of(c"s")));
    true
}

pub static GEN_TEMPLATE_DECL_PARTS: rt::Const<[*const i8; 8]> = rt::Const::new([
    rt::EMPTY.as_ptr(),
    c"a".as_ptr(),
    c"b".as_ptr(),
    c" ".as_ptr(),
    c"foo".as_ptr(),
    c"x=".as_ptr(),
    c", ".as_ptr(),
    c"!".as_ptr(),
]);

pub static DESTRUCTURING_MIN_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_min_properties() {
    Tunable::construct(
        DESTRUCTURING_MIN_PROPERTIES.p(),
        string_view::of(c"generators.Destructuring.min_properties"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest properties in an object destructuring pattern"),
    );
}

pub static DESTRUCTURING_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_properties() {
    Tunable::construct(
        DESTRUCTURING_MAX_PROPERTIES.p(),
        string_view::of(c"generators.Destructuring.max_properties"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most properties in an object destructuring pattern"),
    );
}

pub static DESTRUCTURING_MIN_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_min_elements() {
    Tunable::construct(
        DESTRUCTURING_MIN_ELEMENTS.p(),
        string_view::of(c"generators.Destructuring.min_elements"),
        1.0,
        0.0,
        64.0,
        string_view::of(c"fewest elements in an array destructuring pattern"),
    );
}

pub static DESTRUCTURING_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_elements() {
    Tunable::construct(
        DESTRUCTURING_MAX_ELEMENTS.p(),
        string_view::of(c"generators.Destructuring.max_elements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most elements in an array destructuring pattern"),
    );
}

pub static DESTRUCTURING_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_default_chance() {
    Tunable::construct(
        DESTRUCTURING_DEFAULT_CHANCE.p(),
        string_view::of(c"generators.Destructuring.default_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a destructured binding gets a default value"),
    );
}

pub static DESTRUCTURING_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_rest_chance() {
    Tunable::construct(
        DESTRUCTURING_REST_CHANCE.p(),
        string_view::of(c"generators.Destructuring.rest_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the pattern ends with a ...rest element"),
    );
}

pub static DESTRUCTURING_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_hole_chance() {
    Tunable::construct(
        DESTRUCTURING_HOLE_CHANCE.p(),
        string_view::of(c"generators.Destructuring.hole_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that an array pattern element is a hole"),
    );
}

pub static DESTRUCTURING_ITERABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_iterable_chance() {
    Tunable::construct(DESTRUCTURING_ITERABLE_CHANCE.p(), string_view::of(c"generators.Destructuring.iterable_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that an array pattern destructures an iterable of any kind (Map, Set, generator, custom iterable) rather than an array or a string"));
}

pub unsafe fn gen_destructuring(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::coin(r) {
        // let {a, b: v1, ...rest} = obj;
        let source = CodeGen::object_like(cg);
        let pattern = Tree::make_2::<ObjectPattern>(t, -1, -1);
        let n = Random::range(
            r,
            Tunable::as_int(DESTRUCTURING_MIN_PROPERTIES.p()) as isize,
            Tunable::as_int(DESTRUCTURING_MAX_PROPERTIES.p()) as isize,
        ) as i32;
        for _ in 0..n {
            let mut key = CodeGen::property_name(cg);
            if !is_identifier_name(key) {
                key = string_view::of(c"a");
            }
            let name = Builder::fresh_name((*ctx).builder, string_view::of(c"d"));
            let p = prop(t, key, ast_builder::id(t, name) as *mut Expression);
            if Random::chance(r, Tunable::call(DESTRUCTURING_DEFAULT_CHANCE.p())) {
                let ap = Tree::make::<AssignmentPattern>(t, -1, -1);
                (*ap).left = ast_builder::id(t, name) as *mut Expression;
                (*ap).right = CodeGen::value(cg, JsType::Unknown, 1);
                (*p).value = ap as *mut Expression;
            }
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(&raw mut (*pattern).properties, p as *mut Node);
            GenContext::declare(ctx, name, JsType::Unknown, false);
        }
        if Random::chance(r, Tunable::call(DESTRUCTURING_REST_CHANCE.p())) {
            let rest = Tree::make::<RestElement>(t, -1, -1);
            let name = Builder::fresh_name((*ctx).builder, string_view::of(c"rest"));
            (*rest).argument = ast_builder::id(t, name) as *mut Expression;
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut (*pattern).properties,
                &raw mut (*rest).base.base,
            );
            GenContext::declare(ctx, name, JsType::Object, false);
        }
        let decl = let_(t, string_view::of(c"x"), source);
        (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
            &raw mut (*decl).declarations,
            0,
        ))
        .target = pattern as *mut Expression;
        push(out, decl as *mut Statement);
    } else {
        // let [a, , b = 1, ...rest] = iterable
        let source: *mut Expression = if Random::chance(r, Tunable::call(DESTRUCTURING_ITERABLE_CHANCE.p())) {
            // Any iterable kind (Fuzzilli's DestructArrayGenerator takes any
            // iterable, CodeGenerators.swift:2487).
            iterable_source(ctx, cg)
        } else {
            let id = CodeGen::variable(cg, JsType::Array);
            if !id.is_null() {
                id as *mut Expression
            } else {
                let id2 = CodeGen::variable(cg, JsType::String);
                if !id2.is_null() { id2 as *mut Expression } else { CodeGen::array_literal(cg, 1) }
            }
        };
        let pattern = Tree::make_2::<ArrayPattern>(t, -1, -1);
        let n = Random::range(
            r,
            Tunable::as_int(DESTRUCTURING_MIN_ELEMENTS.p()) as isize,
            Tunable::as_int(DESTRUCTURING_MAX_ELEMENTS.p()) as isize,
        ) as i32;
        for _ in 0..n {
            if Random::chance(r, Tunable::call(DESTRUCTURING_HOLE_CHANCE.p())) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut (*pattern).elements,
                    std::ptr::null_mut::<Expression>(),
                );
                continue;
            }
            let name = Builder::fresh_name((*ctx).builder, string_view::of(c"d"));
            if Random::chance(r, Tunable::call(DESTRUCTURING_DEFAULT_CHANCE.p())) {
                let ap = Tree::make::<AssignmentPattern>(t, -1, -1);
                (*ap).left = ast_builder::id(t, name) as *mut Expression;
                (*ap).right = CodeGen::value(cg, JsType::Unknown, 1);
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut (*pattern).elements,
                    ap as *mut Expression,
                );
            } else {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut (*pattern).elements,
                    ast_builder::id(t, name) as *mut Expression,
                );
            }
            GenContext::declare(ctx, name, JsType::Unknown, false);
        }
        if Random::chance(r, Tunable::call(DESTRUCTURING_REST_CHANCE.p())) {
            let rest = Tree::make::<RestElement>(t, -1, -1);
            let name = Builder::fresh_name((*ctx).builder, string_view::of(c"rest"));
            (*rest).argument = ast_builder::id(t, name) as *mut Expression;
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut (*pattern).elements,
                rest as *mut Expression,
            );
            GenContext::declare(ctx, name, JsType::Array, false);
        }
        let decl = let_(t, string_view::of(c"x"), source);
        (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
            &raw mut (*decl).declarations,
            0,
        ))
        .target = pattern as *mut Expression;
        push(out, decl as *mut Statement);
    }
    true
}

// --- functions and classes
// ------------------------------------------------------

pub static FUNCTION_DECL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_params() {
    Tunable::construct(
        FUNCTION_DECL_MAX_PARAMS.p(),
        string_view::of(c"generators.FunctionDecl.max_params"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the function"),
    );
}

pub static FUNCTION_DECL_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_async_chance() {
    Tunable::construct(
        FUNCTION_DECL_ASYNC_CHANCE.p(),
        string_view::of(c"generators.FunctionDecl.async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the function is async"),
    );
}

pub static FUNCTION_DECL_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_generator_chance() {
    Tunable::construct(
        FUNCTION_DECL_GENERATOR_CHANCE.p(),
        string_view::of(c"generators.FunctionDecl.generator_chance"),
        0.08,
        0.0,
        1.0,
        string_view::of(c"probability that the function is a generator"),
    );
}

pub static FUNCTION_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_statements() {
    Tunable::construct(
        FUNCTION_DECL_MAX_STATEMENTS.p(),
        string_view::of(c"generators.FunctionDecl.max_statements"),
        5.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the function body before the optional return"),
    );
}

pub static FUNCTION_DECL_RETURN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_return_chance() {
    Tunable::construct(
        FUNCTION_DECL_RETURN_CHANCE.p(),
        string_view::of(c"generators.FunctionDecl.return_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the body ends with a return of a value"),
    );
}

pub static FUNCTION_DECL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_call_chance() {
    Tunable::construct(
        FUNCTION_DECL_CALL_CHANCE.p(),
        string_view::of(c"generators.FunctionDecl.call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the function is called right after its declaration"),
    );
}

pub static FUNCTION_DECL_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_calls() {
    Tunable::construct(
        FUNCTION_DECL_MAX_CALLS.p(),
        string_view::of(c"generators.FunctionDecl.max_calls"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most calls emitted right after the declaration"),
    );
}

pub static FUNCTION_DECL_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_strict_chance() {
    Tunable::construct(
        FUNCTION_DECL_STRICT_CHANCE.p(),
        string_view::of(c"generators.FunctionDecl.strict_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a function with simple parameters starts with a 'use strict' directive"),
    );
}

pub unsafe fn gen_function_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    let n = Random::range(r, 0, Tunable::as_int(FUNCTION_DECL_MAX_PARAMS.p()) as isize) as i32;
    let is_async = Random::chance(r, Tunable::call(FUNCTION_DECL_ASYNC_CHANCE.p()));
    let is_generator = Random::chance(r, Tunable::call(FUNCTION_DECL_GENERATOR_CHANCE.p()));
    rt::object!(nested = GenContext::nested(ctx, true, false, is_async, is_generator));
    // The function may call itself.
    GenContext::declare(nested, name, JsType::Function, false);
    // Typed parameters (Fuzzilli's randomParameters()): the body uses them as
    // values of their types, and the calls pass values of these types.
    rt::scoped!(vector<JsType, allocator<JsType>>, types = vector::<JsType, allocator<JsType>>::new());
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = CodeGen::parameters(
            cg,
            nested,
            n,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            &raw mut types
        )
    );
    vector::<JsType, allocator<JsType>>::assign_x_vector(
        &raw mut (*Builder::record_info((*ctx).builder, name)).parameters,
        &raw const types,
    );
    // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
    // CodeGenerators.swift:1703) needs a simple parameter list.
    let strict = !(*ctx).syntax.strict
        && CodeGen::simple_parameters(params)
        && Random::chance(r, Tunable::call(FUNCTION_DECL_STRICT_CHANCE.p()));
    if strict {
        (*nested).syntax.strict = true;
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(FUNCTION_DECL_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    if Random::chance(r, Tunable::call(FUNCTION_DECL_RETURN_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            body,
            return_(t(ctx), CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
        );
    }
    if strict {
        vector::<*mut Statement, allocator<*mut Statement>>::insert(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body),
            ),
            &mut CodeGen::use_strict(cg),
        );
    }
    let fn_ = function_decl(
        t(ctx),
        name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        is_async,
        is_generator,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*fn_).base_function_data.params,
        params,
    );
    (*fn_).base_function_data.strict = strict;
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    // Use it right away most of the time.
    if Random::chance(r, Tunable::call(FUNCTION_DECL_CALL_CHANCE.p())) {
        let calls: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(FUNCTION_DECL_MAX_CALLS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..calls {
            let mut call = CodeGen::call_with_arguments(cg, id(t(ctx), name) as *mut Expression, n.wrapping_add(1))
                as *mut Expression;
            if is_generator {
                // The call only makes the generator object. next() runs the body.
                call = call_method(
                    t(ctx),
                    call,
                    string_view::of(c"next"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression;
            }
            push(out, CodeGen::stmt(cg, call));
        }
    }
    true
}

pub unsafe fn gen_arrow_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    rt::scoped!(vector<JsType, allocator<JsType>>, types = vector::<JsType, allocator<JsType>>::new());
    let fn_ = CodeGen::function_value(cg, (*ctx).depth, &raw mut types);
    push(out, CodeGen::declare(cg, fn_, JsType::Function, string_view::of(c"f")));
    vector::<JsType, allocator<JsType>>::assign_x_vector(
        &raw mut (*Builder::record_info((*ctx).builder, last_declared(ctx))).parameters,
        &raw const types,
    );
    true
}

pub static CLASS_DECL_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_class_chance() {
    Tunable::construct(
        CLASS_DECL_SUPER_CLASS_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.super_class_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the class extends a visible class or a builtin"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_params() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p(),
        string_view::of(c"generators.ClassDecl.constructor_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the constructor"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_fields() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_FIELDS.p(),
        string_view::of(c"generators.ClassDecl.constructor_max_fields"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most this.x = ... initializations in the constructor"),
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_statements() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ClassDecl.constructor_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most extra statements in the constructor after the field initializations"),
    );
}

pub static CLASS_DECL_MANY_MEMBERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_chance() {
    Tunable::construct(
        CLASS_DECL_MANY_MEMBERS_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.many_members_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that a class has many members"),
    );
}

pub static CLASS_DECL_MANY_MEMBERS_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_count() {
    Tunable::construct(
        CLASS_DECL_MANY_MEMBERS_COUNT.p(),
        string_view::of(c"generators.ClassDecl.many_members_count"),
        5e01,
        1e01,
        2e02,
        string_view::of(c"most members when the class has many"),
    );
}

pub static CLASS_DECL_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_max_members() {
    Tunable::construct(
        CLASS_DECL_MAX_MEMBERS.p(),
        string_view::of(c"generators.ClassDecl.max_members"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most methods, accessors and fields besides the constructor"),
    );
}

pub static CLASS_DECL_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_chance() {
    Tunable::construct(
        CLASS_DECL_STATIC_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.static_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a member is static"),
    );
}

pub static CLASS_DECL_METHOD_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_async_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_ASYNC_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.method_async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a method is async"),
    );
}

pub static CLASS_DECL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_generator_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_GENERATOR_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.method_generator_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a method is a generator"),
    );
}

pub static CLASS_DECL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_params() {
    Tunable::construct(
        CLASS_DECL_METHOD_MAX_PARAMS.p(),
        string_view::of(c"generators.ClassDecl.method_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a method"),
    );
}

pub static CLASS_DECL_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_statements() {
    Tunable::construct(
        CLASS_DECL_METHOD_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ClassDecl.method_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a method body before its return"),
    );
}

pub static CLASS_DECL_METHOD_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_this_store_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_THIS_STORE_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.method_this_store_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a method stores to this.x"),
    );
}

pub static CLASS_DECL_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_call_chance() {
    Tunable::construct(
        CLASS_DECL_SUPER_CALL_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.super_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a method of a derived class calls a super method"),
    );
}

pub static CLASS_DECL_INSTANTIATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_chance() {
    Tunable::construct(
        CLASS_DECL_INSTANTIATE_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.instantiate_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the class is instantiated right after its declaration"),
    );
}

pub static CLASS_DECL_INSTANTIATE_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_max_args() {
    Tunable::construct(
        CLASS_DECL_INSTANTIATE_MAX_ARGS.p(),
        string_view::of(c"generators.ClassDecl.instantiate_max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to new C(...)"),
    );
}

pub static CLASS_DECL_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_expression_chance() {
    Tunable::construct(
        CLASS_DECL_EXPRESSION_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.expression_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that the class is a class expression bound to a const (const C = class {...})"),
    );
}

pub static CLASS_DECL_STATIC_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_chance() {
    Tunable::construct(
        CLASS_DECL_STATIC_BLOCK_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.static_block_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that the class gets a static { ... } block"),
    );
}

pub static CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_max_statements() {
    Tunable::construct(
        CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ClassDecl.static_block_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the static block"),
    );
}

pub unsafe fn gen_class_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
    let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(CLASS_DECL_SUPER_CLASS_CHANCE.p())) {
        let id = CodeGen::variable(cg, JsType::Class);
        if !id.is_null() {
            super_class = id as *mut Expression;
        } else if Random::coin(r) {
            super_class = ast_builder::id(
                t,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"Array".as_ptr(),
                        c"Error".as_ptr(),
                        c"Map".as_ptr(),
                        c"Set".as_ptr(),
                        c"Object".as_ptr(),
                        c"Promise".as_ptr(),
                        c"Uint8Array".as_ptr(),
                        c"Function".as_ptr(),
                        c"RegExp".as_ptr(),
                        c"Date".as_ptr(),
                    ]),
                )),
            ) as *mut Expression;
        }
    }
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, members = vector::<*mut Node, allocator<*mut Node>>::new());
    // Plan the members first: their private names are visible in the whole
    // class body, the constructor and the static block included.
    let mut settings = ClassMemberSettings::new();
    settings.count =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(CLASS_DECL_MAX_MEMBERS.p()).wrapping_sub(1), 0.5));
    if Random::chance(r, Tunable::call(CLASS_DECL_MANY_MEMBERS_CHANCE.p())) {
        settings.count = Random::range(r, 10, Tunable::as_int(CLASS_DECL_MANY_MEMBERS_COUNT.p()) as isize) as i32;
    }
    settings.has_super_class = !super_class.is_null();
    settings.static_chance = Tunable::call(CLASS_DECL_STATIC_CHANCE.p());
    settings.method_async_chance = Tunable::call(CLASS_DECL_METHOD_ASYNC_CHANCE.p());
    settings.method_generator_chance = Tunable::call(CLASS_DECL_METHOD_GENERATOR_CHANCE.p());
    settings.method_max_params = Tunable::as_int(CLASS_DECL_METHOD_MAX_PARAMS.p());
    settings.method_max_statements = Tunable::as_int(CLASS_DECL_METHOD_MAX_STATEMENTS.p());
    settings.method_this_store_chance = Tunable::call(CLASS_DECL_METHOD_THIS_STORE_CHANCE.p());
    settings.super_call_chance = Tunable::call(CLASS_DECL_SUPER_CALL_CHANCE.p());
    rt::object!(ClassMemberPlan, plan = plan_class_members(ctx, cg, &raw const settings));
    rt::object!(private_names = ScopedPrivateNames::construct(ctx, &raw const (*plan).private_names));
    // Constructor.
    rt::scoped!(vector<JsType, allocator<JsType>>, constructor_types = vector::<JsType, allocator<JsType>>::new());
    {
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        (*nested).syntax.strict = true;
        (*nested).syntax.in_method = true;
        (*nested).syntax.in_constructor = true;
        (*nested).syntax.has_super_class = !super_class.is_null();
        (*nested).syntax.class_this = true;
        let n = Random::range(r, 0, Tunable::as_int(CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p()) as isize) as i32;
        rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
        rt::object!(
            vector<*mut Expression, allocator<*mut Expression>>,
            params =
                CodeGen::parameters(cg, nested, n, string_view::of(c"a"), &raw mut names, &raw mut constructor_types)
        );
        let mut inner = CodeGen::new(nested);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        if !super_class.is_null() {
            // Forward the parameters, a rest parameter as a spread.
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            vector::<*mut Expression, allocator<*mut Expression>>::reserve(
                &raw mut args,
                vector::<string_view, allocator<string_view>>::size(&raw const names),
            );
            let mut i: usize = 0;
            while i < vector::<string_view, allocator<string_view>>::size(&raw const names) {
                let mut arg =
                    ast_builder::id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut names, i))
                        as *mut Expression;
                if (**vector::<*mut Expression, allocator<*mut Expression>>::index_mut(params, i))
                    .base
                    .is::<{ RestElement::KIND as u8 }>()
                {
                    arg = spread(t, arg) as *mut Expression;
                }
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(&raw mut args, arg);
                i += 1;
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut inner,
                    call(
                        t,
                        Tree::make::<Super>(t, -1, -1) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args))
                            .0,
                    ) as *mut Expression,
                ),
            );
        }
        let fields: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(CLASS_DECL_CONSTRUCTOR_MAX_FIELDS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..fields {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut inner,
                    assign(
                        t,
                        CodeGen::property_with_name(
                            &raw mut inner,
                            this_(t) as *mut Expression,
                            CodeGen::property_name(&raw mut inner),
                        ),
                        CodeGen::value(&raw mut inner, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            more = CodeGen::body(
                &raw mut inner,
                nested,
                Random::small_count(r, Tunable::as_int(CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p()), 0.5)
            )
        );
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut body),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(more),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(more),
        );
        let constructor = function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            false,
            false,
        );
        vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
            &raw mut (*constructor).base_function_data.params,
            params,
        );
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_method(t, string_view::of(c"constructor"), constructor, MethodKind::Constructor, false) as *mut Node,
        );
    }
    // Methods, accessors, fields.
    build_class_members(ctx, cg, &raw const settings, plan, &raw mut members);
    if Random::chance(r, Tunable::call(CLASS_DECL_STATIC_BLOCK_CHANCE.p())) {
        // static { ... }: runs once when the class is defined; `this` is the
        // class. The same context as the builder computes for a static block
        // of an imported program (Builder::context_at_slot).
        rt::object!(nested = GenContext::nested(ctx, false, false, false, false));
        (*nested).syntax.in_static_block = true;
        (*nested).syntax.in_method = true;
        (*nested).syntax.strict = true;
        (*nested).syntax.in_function = false;
        (*nested).syntax.in_async = false;
        (*nested).syntax.in_generator = false;
        (*nested).syntax.in_loop = false;
        (*nested).syntax.in_switch = false;
        (*nested).syntax.in_constructor = false;
        (*nested).syntax.has_arguments = false;
        (*nested).syntax.has_super_class = !super_class.is_null();
        (*nested).syntax.static_member = true;
        (*nested).syntax.class_this = true;
        vector::<string_view, allocator<string_view>>::clear(&raw mut (*nested).syntax.labels);
        vector::<string_view, allocator<string_view>>::clear(&raw mut (*nested).syntax.loop_labels);
        let mut inner = CodeGen::new(nested);
        let block = Tree::make_2::<StaticBlock>(t, -1, -1);
        {
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(
                t_2.p(),
                &raw mut inner,
                nested,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut (*block).body, t_2.live());
        }
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(&raw mut members, block as *mut Node);
    }
    // Code after the class body cannot use its private names.
    ScopedPrivateNames::restore(private_names);
    if Random::chance(r, Tunable::call(CLASS_DECL_EXPRESSION_CHANCE.p())) {
        push(
            out,
            const_(
                t,
                name,
                class(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    super_class,
                    &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            class_decl(
                t,
                name,
                super_class,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, name, JsType::Class, true);
    vector::<JsType, allocator<JsType>>::assign_x_vector(
        &raw mut (*Builder::record_info((*ctx).builder, name)).parameters,
        &raw const constructor_types,
    );
    record_class_keys(ctx, name, *vector::<*mut Statement, allocator<*mut Statement>>::back_mut(out));
    // Instantiate it, with arguments of the constructor's parameter types.
    if Random::chance(r, Tunable::call(CLASS_DECL_INSTANTIATE_CHANCE.p())) {
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            push(
                out,
                CodeGen::declare(
                    cg,
                    make(t, ast_builder::id(t, name) as *mut Expression, {
                        if vector::<JsType, allocator<JsType>>::empty(&raw const constructor_types) {
                            CodeGen::arguments_i32(
                                t_2.p(),
                                cg,
                                0,
                                Tunable::as_int(CLASS_DECL_INSTANTIATE_MAX_ARGS.p()),
                            );
                        } else {
                            CodeGen::arguments_for(t_2.p(), cg, &raw const constructor_types);
                        }
                        t_2.live()
                    }) as *mut Expression,
                    JsType::Object,
                    string_view::of(c"o"),
                ),
            );
        }
    }
    true
}

pub static IIFE_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iife_async_chance() {
    Tunable::construct(
        IIFE_ASYNC_CHANCE.p(),
        string_view::of(c"generators.Iife.async_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the IIFE is async"),
    );
}

pub static IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iife_max_statements() {
    Tunable::construct(
        IIFE_MAX_STATEMENTS.p(),
        string_view::of(c"generators.Iife.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the IIFE body"),
    );
}

pub unsafe fn gen_iife(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let is_async = Random::chance(r, Tunable::call(IIFE_ASYNC_CHANCE.p()));
    let is_arrow = Random::coin(r);
    rt::object!(nested = GenContext::nested(ctx, true, is_arrow, is_async, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(IIFE_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
        )
    );
    let fn_: *mut Expression = if is_arrow {
        arrow(
            t(ctx),
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            is_async,
        ) as *mut Expression
    } else {
        function(
            t(ctx),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            is_async,
            false,
        ) as *mut Expression
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            call(t(ctx), fn_, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0)
                as *mut Expression,
        ),
    );
    true
}

// --- operations
// -----------------------------------------------------------------

pub unsafe fn gen_binary_op(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let v = CodeGen::binary_operation(cg, 0);
    push(out, CodeGen::declare(cg, v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub unsafe fn gen_compare(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    push(out, CodeGen::declare(cg, CodeGen::comparison(cg, 0), JsType::Boolean, string_view::of(c"b")));
    true
}

pub unsafe fn gen_unary_op(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let v = CodeGen::unary_operation(cg, 0);
    if (*v).base.is::<{ UpdateExpression::KIND as u8 }>()
        || ((*v).base.is::<{ UnaryExpression::KIND as u8 }>()
            && matches!((*Node::cast_mut::<UnaryExpression>(v as *mut Node)).op, UnaryOp::Delete))
    {
        push(out, CodeGen::stmt(cg, v));
        return true;
    }
    push(out, CodeGen::declare(cg, v, Builder::guess_type(v), string_view::of(c"v")));
    true
}

pub unsafe fn gen_update(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut target = CodeGen::mutable_variable(cg, JsType::Number) as *mut Expression;
    if target.is_null() {
        target = CodeGen::target(cg);
    }
    if (*target).base.is::<{ Identifier::KIND as u8 }>()
        && eq((*Node::cast_mut::<Identifier>(target as *mut Node)).name, string_view::of(c"arguments"))
    {
        return false;
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            update(
                t(ctx),
                if Random::coin(r) { UpdateOp::Increment } else { UpdateOp::Decrement },
                Random::coin(r),
                target,
            ) as *mut Expression,
        ),
    );
    true
}

pub static ASSIGNMENT_PLAIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_assignment_plain_chance() {
    Tunable::construct(
        ASSIGNMENT_PLAIN_CHANCE.p(),
        string_view::of(c"generators.Assignment.plain_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of a plain = rather than a compound assignment operator"),
    );
}

pub static ASSIGNMENT_NUMBER_HINT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_assignment_number_hint_chance() {
    Tunable::construct(
        ASSIGNMENT_NUMBER_HINT_CHANCE.p(),
        string_view::of(c"generators.Assignment.number_hint_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the right-hand side of a compound assignment is generated as a number"),
    );
}

pub unsafe fn gen_assignment(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let target = CodeGen::target(cg);
    let op: AssignOp = if Random::chance(r, Tunable::call(ASSIGNMENT_PLAIN_CHANCE.p())) {
        AssignOp::Assign
    } else {
        CodeGen::random_compound_assign_op(r)
    };
    let mut hint = JsType::Unknown;
    if (*target).base.is::<{ Identifier::KIND as u8 }>() {
        for v in rt::each(
            vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
            vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
        ) {
            if eq((*v).name, (*Node::cast_mut::<Identifier>(target as *mut Node)).name) {
                hint = (*v).type_;
            }
        }
    }
    if !matches!(op, AssignOp::Assign) && Random::chance(r, Tunable::call(ASSIGNMENT_NUMBER_HINT_CHANCE.p())) {
        hint = JsType::Number;
    }
    push(out, CodeGen::stmt(cg, assign(t(ctx), target, CodeGen::value(cg, hint, 0), op) as *mut Expression));
    true
}

/// `object?.name` or `object?.[key]` from a property load.
pub unsafe fn optional_chain(t: *mut Tree, load: *mut Expression) -> *mut Expression {
    if !(*load).base.is::<{ MemberExpression::KIND as u8 }>() {
        return load;
    }
    (*Node::cast_mut::<MemberExpression>(load as *mut Node)).optional = true;
    chain(t, load) as *mut Expression
}

pub static PROPERTY_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_load_optional_chance() {
    Tunable::construct(
        PROPERTY_LOAD_OPTIONAL_CHANCE.p(),
        string_view::of(c"generators.PropertyLoad.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the load is an optional chain (o?.p)"),
    );
}

pub unsafe fn gen_property_load(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let mut v = CodeGen::property(cg, CodeGen::object_like(cg));
    if Random::chance(GenContext::rng(ctx), Tunable::call(PROPERTY_LOAD_OPTIONAL_CHANCE.p())) {
        v = optional_chain(t(ctx), v);
    }
    push(out, CodeGen::declare(cg, v, JsType::Unknown, string_view::of(c"v")));
    true
}

pub static PROPERTY_STORE_WRITABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_writable_chance() {
    Tunable::construct(PROPERTY_STORE_WRITABLE_CHANCE.p(), string_view::of(c"generators.PropertyStore.writable_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that a store to a value of known type uses a property that a store changes, for example lastIndex of a regexp or length of an array"));
}

pub static PROPERTY_STORE_KEEP_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_keep_type_chance() {
    Tunable::construct(
        PROPERTY_STORE_KEEP_TYPE_CHANCE.p(),
        string_view::of(c"generators.PropertyStore.keep_type_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a store to a known key stores a value of the type that the key had"),
    );
}

pub unsafe fn gen_property_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut object = CodeGen::object_like(cg);
    if (*object).base.is::<{ ObjectExpression::KIND as u8 }>() || (*object).base.is::<{ ArrayExpression::KIND as u8 }>()
    {
        // Bind literals first so that the store is observable.
        let decl = CodeGen::declare(cg, object, JsType::Object, string_view::of(c"obj"));
        push(out, decl);
        object = ast_builder::id(
            t(ctx),
            (*Node::cast_mut::<Identifier>(
                (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                    &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        ) as *mut Expression;
    }
    let mut target: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(PROPERTY_STORE_WRITABLE_CHANCE.p())) {
        // Most properties of a builtin type are getters of its prototype.
        let mut type_ = Builder::guess_type(object);
        let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(object as *mut Node);
        if !id.is_null() {
            for v in rt::each(
                vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
                vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
            ) {
                if eq((*v).name, (*id).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::for_type((*ctx).env, type_);
        if !bt.is_null() && !vector::<string_view, allocator<string_view>>::empty(&raw const (*bt).writable) {
            target =
                CodeGen::property_with_name(cg, object, *Random::pick::<string_view>(r, &raw const (*bt).writable));
        }
    }
    if target.is_null() {
        target = CodeGen::property(cg, object);
    }
    // A store to a known key mostly keeps the type of its value, so that the
    // field keeps its representation. Other stores generalize the field.
    // Fuzzilli: PropertyAssignmentGenerator, CodeGenerators.swift:1955.
    let mut type_ = JsType::Unknown;
    let mut key = known_key_of(ctx, target);
    if __optional_storage_base::<KnownKey, OptionalDestructBaseTrue<KnownKey>>::has_value_2(
        &raw const key.base.base.base.base.base,
    ) && Random::chance(r, Tunable::call(PROPERTY_STORE_KEEP_TYPE_CHANCE.p()))
    {
        type_ = (*optional::<KnownKey>::arrow_mut(&raw mut key)).type_;
    }
    let value = CodeGen::value(cg, type_, 0);
    record_store(ctx, target, value);
    push(out, CodeGen::stmt(cg, assign(t(ctx), target, value, AssignOp::Assign) as *mut Expression));
    true
}

pub static ELEMENT_LOAD_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_load_variable_key_chance() {
    Tunable::construct(
        ELEMENT_LOAD_VARIABLE_KEY_CHANCE.p(),
        string_view::of(c"generators.ElementLoad.variable_key_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the index is a visible number variable rather than a generated key"),
    );
}

pub static ELEMENT_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_load_optional_chance() {
    Tunable::construct(
        ELEMENT_LOAD_OPTIONAL_CHANCE.p(),
        string_view::of(c"generators.ElementLoad.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that the load is an optional chain (a?.[i])"),
    );
}

pub unsafe fn gen_element_load(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let id = CodeGen::variable(cg, if Random::coin(r) { JsType::Array } else { JsType::TypedArray });
    let object: *mut Expression = if !id.is_null() { id as *mut Expression } else { CodeGen::object_like(cg) };
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(ELEMENT_LOAD_VARIABLE_KEY_CHANCE.p())) {
        let id = CodeGen::variable(cg, JsType::Number);
        if !id.is_null() {
            key = id as *mut Expression;
        }
    }
    if key.is_null() {
        key = CodeGen::key(cg);
    }
    let mut load = index(t(ctx), object, key) as *mut Expression;
    if Random::chance(r, Tunable::call(ELEMENT_LOAD_OPTIONAL_CHANCE.p())) {
        load = optional_chain(t(ctx), load);
    }
    push(out, CodeGen::declare(cg, load, JsType::Unknown, string_view::of(c"v")));
    true
}

pub static ELEMENT_STORE_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_store_variable_key_chance() {
    Tunable::construct(
        ELEMENT_STORE_VARIABLE_KEY_CHANCE.p(),
        string_view::of(c"generators.ElementStore.variable_key_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the index is a visible number variable rather than a generated key"),
    );
}

pub unsafe fn gen_element_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let id = CodeGen::variable(cg, if Random::coin(r) { JsType::Array } else { JsType::TypedArray });
    let object: *mut Expression = if !id.is_null() {
        id as *mut Expression
    } else {
        let id2 = CodeGen::variable(cg, JsType::Object);
        if !id2.is_null() { id2 as *mut Expression } else { return false }
    };
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(ELEMENT_STORE_VARIABLE_KEY_CHANCE.p())) {
        let id = CodeGen::variable(cg, JsType::Number);
        if !id.is_null() {
            key = id as *mut Expression;
        }
    }
    if key.is_null() {
        key = CodeGen::key(cg);
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            assign(
                t(ctx),
                index(t(ctx), object, key) as *mut Expression,
                CodeGen::value(cg, JsType::Unknown, 0),
                AssignOp::Assign,
            ) as *mut Expression,
        ),
    );
    true
}

pub unsafe fn gen_property_delete(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let mut object = CodeGen::variable(cg, JsType::Object);
    if object.is_null() {
        object = CodeGen::variable(cg, JsType::Array);
    }
    if object.is_null() {
        return false;
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            unary(t(ctx), UnaryOp::Delete, CodeGen::property(cg, object as *mut Expression)) as *mut Expression,
        ),
    );
    true
}

pub static METHOD_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_declare_chance() {
    Tunable::construct(
        METHOD_CALL_DECLARE_CHANCE.p(),
        string_view::of(c"generators.MethodCall.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub static METHOD_CALL_KEY_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_key_variable_chance() {
    Tunable::construct(
        METHOD_CALL_KEY_VARIABLE_CHANCE.p(),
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
    Tunable::construct(METHOD_CALL_TYPED_RECEIVER_CHANCE.p(), string_view::of(c"generators.MethodCall.typed_receiver_chance"), 0.6, 0.0, 1.0, string_view::of(c"probability that the receiver is a visible variable of a builtin type with its own methods, if there is one (Fuzzilli's MethodCallGenerator calls the methods of the receiver's type)"));
}

/// The result type of `object.name(...)` in the model, or Unknown.
pub unsafe fn method_result_type(ctx: *mut GenContext, object: *mut Expression, name: string_view) -> JsType {
    let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(object as *mut Node);
    if id.is_null() {
        return JsType::Unknown;
    }
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if !eq((*v).name, (*id).name) {
            continue;
        }
        let bt = Environment::for_type((*ctx).env, (*v).type_);
        if !bt.is_null() {
            for m in rt::each(
                vector::<BuiltinFunction, allocator<BuiltinFunction>>::begin(&raw const (*bt).methods).__i,
                vector::<BuiltinFunction, allocator<BuiltinFunction>>::end(&raw const (*bt).methods).__i,
            ) {
                if eq((*m).name, name) {
                    return (*m).result;
                }
            }
        }
        break;
    }
    JsType::Unknown
}

/// CodeGenerators.swift:2262 (MethodCallGenerator).
pub unsafe fn gen_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut object: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(METHOD_CALL_TYPED_RECEIVER_CHANCE.p())) {
        object = CodeGen::typed_receiver(cg) as *mut Expression;
    }
    if object.is_null() {
        object = CodeGen::object_like(cg);
    }
    let call = CodeGen::method_call(cg, object, Builder::guess_type(object));
    let callee = Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>(
        (*Node::cast_mut::<CallExpression>(call as *mut Node)).callee as *mut Node,
    );
    let mut result = JsType::Unknown;
    if !callee.is_null() && !(*callee).computed {
        let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*callee).property as *mut Node);
        if !id.is_null() {
            result = method_result_type(ctx, object, (*id).name);
        }
    }
    if !callee.is_null() && Random::chance(r, Tunable::call(METHOD_CALL_KEY_VARIABLE_CHANCE.p())) {
        // The name goes to a const k, and the call reads the method with o[k].
        let mut name = string_view::new();
        if !(*callee).computed {
            let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*callee).property as *mut Node);
            if !id.is_null() {
                name = (*id).name;
            }
        } else {
            let key = Node::as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>((*callee).property as *mut Node);
            if !key.is_null() {
                name = Tree::intern(t, string::to_string_view(&raw const (*key).value));
            }
        }
        if !name.empty() {
            push(out, CodeGen::declare(cg, str_(t, name) as *mut Expression, JsType::String, string_view::of(c"k")));
            (*callee).property = ast_builder::id(t, last_declared(ctx)) as *mut Expression;
            (*callee).computed = true;
        }
    }
    if Random::chance(r, Tunable::call(METHOD_CALL_DECLARE_CHANCE.p())) {
        // The result type lets later calls use the result (an iterator of
        // m.keys(), the Temporal.Duration of d.until(x)).
        push(out, CodeGen::declare(cg, call, result, string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static FUNCTION_CALL_UNTYPED_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_untyped_callee_chance() {
    Tunable::construct(
        FUNCTION_CALL_UNTYPED_CALLEE_CHANCE.p(),
        string_view::of(c"generators.FunctionCall.untyped_callee_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of calling an untyped variable when no function variable is visible"),
    );
}

pub static FUNCTION_CALL_CALL_APPLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_call_apply_chance() {
    Tunable::construct(
        FUNCTION_CALL_CALL_APPLY_CHANCE.p(),
        string_view::of(c"generators.FunctionCall.call_apply_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability of f.call(thisArg, ...)/f.apply(thisArg, [...]) rather than a direct call"),
    );
}

pub static FUNCTION_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_declare_chance() {
    Tunable::construct(
        FUNCTION_CALL_DECLARE_CHANCE.p(),
        string_view::of(c"generators.FunctionCall.declare_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub unsafe fn gen_function_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut callee = CodeGen::variable(cg, JsType::Function);
    if callee.is_null() && Random::chance(r, Tunable::call(FUNCTION_CALL_UNTYPED_CALLEE_CHANCE.p())) {
        callee = CodeGen::variable(cg, JsType::Unknown);
    }
    if callee.is_null() {
        return false;
    }
    let mut call = CodeGen::call_with_arguments(cg, callee as *mut Expression, 3) as *mut Expression;
    if Random::chance(r, Tunable::call(FUNCTION_CALL_CALL_APPLY_CHANCE.p())) {
        // f.call(thisArg, ...) / f.apply(thisArg, [...]), with arguments of the
        // parameter types if they are known.
        let info = Builder::info_of((*ctx).builder, (*callee).name);
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            typed = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        if !info.is_null() && !vector::<JsType, allocator<JsType>>::empty(&raw const (*info).parameters) {
            {
                rt::temp!(t, vector<*mut Expression, allocator<*mut Expression>>);
                CodeGen::arguments_for(t.p(), cg, &raw const (*info).parameters);
                vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut typed, t.live());
            }
        }
        if Random::coin(r) {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::object_like(cg)])
                )
            );
            if vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const typed) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    CodeGen::value(cg, JsType::Unknown, 1),
                );
            }
            vector::<*mut Expression, allocator<*mut Expression>>::insert_copy_with_last(
                &raw mut args,
                __wrap_iter::<*const *mut Expression>::from_ptr(
                    vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut args),
                ),
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut typed),
                vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut typed),
            );
            call = call_method(
                self::t(ctx),
                callee as *mut Expression,
                string_view::of(c"call"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
        } else {
            let list: *mut Expression =
                if vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const typed) {
                    CodeGen::array_literal(cg, 1)
                } else {
                    array(
                        self::t(ctx),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(
                            &raw const typed,
                        ))
                        .0,
                    ) as *mut Expression
                };
            call = call_method(
                self::t(ctx),
                callee as *mut Expression,
                string_view::of(c"apply"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::object_like(cg), list]),
                ))
                .0,
            ) as *mut Expression;
        }
    }
    if Random::chance(r, Tunable::call(FUNCTION_CALL_DECLARE_CHANCE.p())) {
        push(out, CodeGen::declare(cg, call, JsType::Unknown, string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static BUILTIN_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_call_declare_chance() {
    Tunable::construct(
        BUILTIN_CALL_DECLARE_CHANCE.p(),
        string_view::of(c"generators.BuiltinCall.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the call result is bound to a variable rather than discarded"),
    );
}

pub unsafe fn gen_builtin_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let call = CodeGen::builtin_call(cg);
    if Random::chance(r, Tunable::call(BUILTIN_CALL_DECLARE_CHANCE.p())) {
        push(out, CodeGen::declare(cg, call, Builder::guess_type(call), string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static CONSTRUCT_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_max_args() {
    Tunable::construct(
        CONSTRUCT_MAX_ARGS.p(),
        string_view::of(c"generators.Construct.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to new on a visible class or function"),
    );
}

pub unsafe fn gen_construct(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut v: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::coin(r) {
        let id = CodeGen::variable(cg, JsType::Class);
        if !id.is_null() {
            {
                rt::temp!(t, vector<*mut Expression, allocator<*mut Expression>>);
                v = make(self::t(ctx), id as *mut Expression, {
                    CodeGen::arguments_i32(t.p(), cg, 0, Tunable::as_int(CONSTRUCT_MAX_ARGS.p()));
                    t.live()
                }) as *mut Expression;
            }
        }
    }
    if v.is_null() && Random::coin(r) {
        let id = CodeGen::variable(cg, JsType::Function);
        if !id.is_null() {
            {
                rt::temp!(t, vector<*mut Expression, allocator<*mut Expression>>);
                v = make(self::t(ctx), id as *mut Expression, {
                    CodeGen::arguments_i32(t.p(), cg, 0, Tunable::as_int(CONSTRUCT_MAX_ARGS.p()));
                    t.live()
                }) as *mut Expression;
            }
        }
    }
    if v.is_null() {
        v = CodeGen::construct(cg, JsType::Unknown);
    }
    if v.is_null() {
        return false;
    }
    push(out, CodeGen::declare(cg, v, Builder::guess_type(v), string_view::of(c"o")));
    true
}

pub unsafe fn gen_type_check(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = match Random::index(r, 4) {
        0 => unary(t(ctx), UnaryOp::Typeof, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
        1 => {
            let mut ctor = CodeGen::variable(cg, JsType::Class) as *mut Expression;
            if ctor.is_null() {
                ctor = id(
                    t(ctx),
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"Object".as_ptr(),
                            c"Array".as_ptr(),
                            c"Function".as_ptr(),
                            c"Error".as_ptr(),
                            c"Map".as_ptr(),
                            c"Set".as_ptr(),
                        ]),
                    )),
                ) as *mut Expression;
            }
            binary(t(ctx), BinaryOp::Instanceof, CodeGen::value(cg, JsType::Unknown, 1), ctor) as *mut Expression
        }
        2 => binary(
            t(ctx),
            BinaryOp::In,
            if Random::coin(r) {
                CodeGen::key(cg)
            } else {
                str_(t(ctx), CodeGen::property_name(cg)) as *mut Expression
            },
            CodeGen::object_like(cg),
        ) as *mut Expression,
        _ => {
            let type_str = str_(
                t(ctx),
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"undefined".as_ptr(),
                        c"object".as_ptr(),
                        c"boolean".as_ptr(),
                        c"number".as_ptr(),
                        c"bigint".as_ptr(),
                        c"string".as_ptr(),
                        c"symbol".as_ptr(),
                        c"function".as_ptr(),
                    ]),
                )),
            ) as *mut Expression;
            binary(
                t(ctx),
                CodeGen::random_comparison_op(r),
                unary(t(ctx), UnaryOp::Typeof, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
                type_str,
            ) as *mut Expression
        }
    };
    push(out, CodeGen::declare(cg, v, Builder::guess_type(v), string_view::of(c"b")));
    true
}

pub static SPREAD_CALL_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_method_chance() {
    Tunable::construct(SPREAD_CALL_METHOD_CHANCE.p(), string_view::of(c"generators.SpreadCall.method_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that the spread goes to a method call on an object (o.m(...arr), o[\"m\"](...arr)) rather than to a function call"));
}

pub static SPREAD_CALL_CONSTRUCT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_construct_chance() {
    Tunable::construct(
        SPREAD_CALL_CONSTRUCT_CHANCE.p(),
        string_view::of(c"generators.SpreadCall.construct_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a function call spread is a new C(...it) of a visible class instead"),
    );
}

pub static SPREAD_CALL_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_max_args() {
    Tunable::construct(
        SPREAD_CALL_MAX_ARGS.p(),
        string_view::of(c"generators.SpreadCall.max_args"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most arguments of a function call with spreads"),
    );
}

pub static SPREAD_CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_spread_chance() {
    Tunable::construct(
        SPREAD_CALL_SPREAD_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    if Random::chance(r, Tunable::call(SPREAD_CALL_METHOD_CHANCE.p())) {
        let object = CodeGen::object_like(cg);
        let call = Node::cast_mut::<CallExpression>(
            CodeGen::method_call(cg, object, Builder::guess_type(object)) as *mut Node
        );
        if vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*call).arguments)
            || !(**vector::<*mut Expression, allocator<*mut Expression>>::back_mut(&raw mut (*call).arguments))
                .base
                .is::<{ SpreadElement::KIND as u8 }>()
        {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut (*call).arguments,
                spread(t(ctx), any_iterable(cg)) as *mut Expression,
            );
        }
        push(out, CodeGen::declare(cg, call as *mut Expression, JsType::Unknown, string_view::of(c"v")));
        return true;
    }
    // The first spread is at a random position, the other arguments are
    // spreads or values.
    let n: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(SPREAD_CALL_MAX_ARGS.p()) as usize) as i32);
    let first = Random::index(r, n as usize);
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for i in 0..n {
        if i as usize == first || Random::chance(r, Tunable::call(SPREAD_CALL_SPREAD_CHANCE.p())) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut args,
                spread(t(ctx), any_iterable(cg)) as *mut Expression,
            );
        } else {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut args,
                CodeGen::value(cg, JsType::Unknown, 1),
            );
        }
    }
    if Random::chance(r, Tunable::call(SPREAD_CALL_CONSTRUCT_CHANCE.p())) {
        let cls = CodeGen::variable(cg, JsType::Class);
        if !cls.is_null() {
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                make(
                    t(ctx),
                    cls as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                ) as *mut Expression,
                JsType::Object,
                string_view::of(c"o"),
                1.0,
            );
            return true;
        }
    }
    let callee = CodeGen::callable(cg);
    push(
        out,
        CodeGen::declare(
            cg,
            ast_builder::call(
                t(ctx),
                callee,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"v"),
        ),
    );
    true
}

// --- control flow
// ---------------------------------------------------------------

pub static COUNTED_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_max_statements() {
    Tunable::construct(
        COUNTED_LOOP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.CountedLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static COUNTED_LOOP_LITERAL_COUNT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_literal_count_chance() {
    Tunable::construct(
        COUNTED_LOOP_LITERAL_COUNT_CHANCE.p(),
        string_view::of(c"generators.CountedLoop.literal_count_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the loop bound is a literal count rather than a computed number"),
    );
}

pub static COUNTED_LOOP_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_length_chance() {
    Tunable::construct(COUNTED_LOOP_LENGTH_CHANCE.p(), string_view::of(c"generators.CountedLoop.length_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that the loop bound is the length of a visible variable (no iteration if the value has no length)"));
}

pub static COUNTED_LOOP_ZERO_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_zero_chance() {
    Tunable::construct(
        COUNTED_LOOP_ZERO_CHANCE.p(),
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
pub unsafe fn length_of_variable(ctx: *mut GenContext) -> *mut Expression {
    rt::scoped!(
        vector<*const Variable, allocator<*const Variable>>,
        candidates = vector::<*const Variable, allocator<*const Variable>>::new()
    );
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if matches!((*v).type_, JsType::Nullish)
            || (eq((*v).name, string_view::of(c"arguments")) && !(*ctx).syntax.has_arguments)
        {
            continue;
        }
        vector::<*const Variable, allocator<*const Variable>>::push_back_move(&raw mut candidates, v);
    }
    if vector::<*const Variable, allocator<*const Variable>>::empty(&raw const candidates) {
        return std::ptr::null_mut::<Expression>();
    }
    let v = *Random::pick_mut::<*const Variable>(GenContext::rng(ctx), &raw mut candidates);
    let length =
        member(t(ctx), id(t(ctx), (*v).name) as *mut Expression, string_view::of(c"length")) as *mut Expression;
    if matches!((*v).type_, JsType::Unknown) { optional_chain(t(ctx), length) } else { length }
}

pub unsafe fn gen_counted_loop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(COUNTED_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    let mut count: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(COUNTED_LOOP_LENGTH_CHANCE.p())) {
        count = length_of_variable(ctx);
    }
    if count.is_null() && Random::chance(r, Tunable::call(COUNTED_LOOP_ZERO_CHANCE.p())) {
        count = num(t(ctx), 0.0) as *mut Expression;
    }
    if count.is_null() {
        count = if Random::chance(r, Tunable::call(COUNTED_LOOP_LITERAL_COUNT_CHANCE.p())) {
            num(t(ctx), loop_count(r)) as *mut Expression
        } else {
            CodeGen::value(cg, JsType::Number, 1)
        };
    }
    push(
        out,
        counted_loop(
            t(ctx),
            counter,
            count,
            block(t(ctx), &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static WHILE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_max_statements() {
    Tunable::construct(
        WHILE_LOOP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.WhileLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static WHILE_LOOP_DO_WHILE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_do_while_chance() {
    Tunable::construct(
        WHILE_LOOP_DO_WHILE_CHANCE.p(),
        string_view::of(c"generators.WhileLoop.do_while_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of do-while rather than while"),
    );
}

pub unsafe fn gen_while_loop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Bounded: let n = 0; while (cond && n++ < N) { ... }
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"n"));
    push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(WHILE_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    let bound = binary(
        t,
        BinaryOp::LessThan,
        update(t, UpdateOp::Increment, false, id(t, counter) as *mut Expression) as *mut Expression,
        num(t, loop_count(r)) as *mut Expression,
    ) as *mut Expression;
    let test: *mut Expression = if Random::coin(r) {
        bound
    } else {
        logical(t, LogicalOp::And, CodeGen::condition(cg, 1), bound) as *mut Expression
    };
    if Random::chance(r, Tunable::call(WHILE_LOOP_DO_WHILE_CHANCE.p())) {
        push(
            out,
            do_while(
                t,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                    as *mut Statement,
                test,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            while_(
                t,
                test,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                    as *mut Statement,
            ) as *mut Statement,
        );
    }
    true
}

pub static FOR_OF_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_max_statements() {
    Tunable::construct(
        FOR_OF_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ForOf.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static FOR_OF_AWAIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_await_chance() {
    Tunable::construct(
        FOR_OF_AWAIT_CHANCE.p(),
        string_view::of(c"generators.ForOf.await_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of for await when in an async context"),
    );
}

pub static FOR_OF_CONST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_const_chance() {
    Tunable::construct(
        FOR_OF_CONST_CHANCE.p(),
        string_view::of(c"generators.ForOf.const_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the loop variable is const rather than let"),
    );
}

pub unsafe fn gen_for_of(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut iterable: *mut Expression = std::ptr::null_mut::<Expression>();
    match Random::index(r, 6) {
        0 => {
            iterable = CodeGen::variable(cg, JsType::Array) as *mut Expression;
        }
        1 => {
            iterable = CodeGen::variable(cg, JsType::String) as *mut Expression;
        }
        2 => {
            iterable =
                CodeGen::variable(cg, if Random::coin(r) { JsType::Map } else { JsType::Set }) as *mut Expression;
        }
        3 => {
            iterable = CodeGen::variable(cg, JsType::TypedArray) as *mut Expression;
        }
        4 => {
            iterable = call_method(
                t,
                id(t, string_view::of(c"Object")) as *mut Expression,
                if Random::coin(r) { string_view::of(c"keys") } else { string_view::of(c"entries") },
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::object_like(cg)]),
                ))
                .0,
            ) as *mut Expression;
        }
        _ => {}
    }
    if iterable.is_null() {
        iterable = CodeGen::array_literal(cg, 1);
    }
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, name, JsType::Unknown, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(FOR_OF_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
        )
    );
    let is_await = (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::chance(r, Tunable::call(FOR_OF_AWAIT_CHANCE.p()));
    push(
        out,
        for_of(
            t,
            if Random::chance(r, Tunable::call(FOR_OF_CONST_CHANCE.p())) {
                VariableKind::Const
            } else {
                VariableKind::Let
            },
            name,
            iterable,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
            is_await,
        ) as *mut Statement,
    );
    true
}

pub static FOR_IN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_max_statements() {
    Tunable::construct(
        FOR_IN_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ForIn.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the loop body"),
    );
}

pub static FOR_IN_TOUCH_PROPERTY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_touch_property_chance() {
    Tunable::construct(
        FOR_IN_TOUCH_PROPERTY_CHANCE.p(),
        string_view::of(c"generators.ForIn.touch_property_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the body starts by loading obj[k] when the object is a variable"),
    );
}

pub unsafe fn gen_for_in(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"k"));
    let object = CodeGen::object_like(cg);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, name, JsType::String, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(FOR_IN_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
        )
    );
    if Random::chance(r, Tunable::call(FOR_IN_TOUCH_PROPERTY_CHANCE.p()))
        && (*object).base.is::<{ Identifier::KIND as u8 }>()
    {
        // Touch the property inside the loop.
        vector::<*mut Statement, allocator<*mut Statement>>::insert(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body),
            ),
            &mut CodeGen::declare(
                &raw mut icg,
                index(
                    t,
                    id(t, (*Node::cast_mut::<Identifier>(object as *mut Node)).name) as *mut Expression,
                    id(t, name) as *mut Expression,
                ) as *mut Expression,
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
    }
    push(
        out,
        for_in(
            t,
            VariableKind::Let,
            name,
            object,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static IF_ELSE_ELSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_if_else_else_chance() {
    Tunable::construct(
        IF_ELSE_ELSE_CHANCE.p(),
        string_view::of(c"generators.IfElse.else_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the if has an else branch"),
    );
}

pub unsafe fn gen_if_else(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        consequent = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
    );
    let mut alternate: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::chance(r, Tunable::call(IF_ELSE_ELSE_CHANCE.p())) {
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            alt = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
        );
        alternate = block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(alt)).0)
            as *mut Statement;
    }
    push(
        out,
        if_(
            t,
            CodeGen::condition(cg, 0),
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(consequent)).0)
                as *mut Statement,
            alternate,
        ) as *mut Statement,
    );
    true
}

pub static SWITCH_MAX_CASES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_max_cases() {
    Tunable::construct(
        SWITCH_MAX_CASES.p(),
        string_view::of(c"generators.Switch.max_cases"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most case clauses, not counting default"),
    );
}

pub static SWITCH_CASE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_case_max_statements() {
    Tunable::construct(
        SWITCH_CASE_MAX_STATEMENTS.p(),
        string_view::of(c"generators.Switch.case_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in a case or default body"),
    );
}

pub static SWITCH_BREAK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_break_chance() {
    Tunable::construct(
        SWITCH_BREAK_CHANCE.p(),
        string_view::of(c"generators.Switch.break_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a case ends with break"),
    );
}

pub static SWITCH_INTEGER_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_integer_label_chance() {
    Tunable::construct(
        SWITCH_INTEGER_LABEL_CHANCE.p(),
        string_view::of(c"generators.Switch.integer_label_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a case label is an integer literal rather than an arbitrary value"),
    );
}

pub static SWITCH_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_default_chance() {
    Tunable::construct(
        SWITCH_DEFAULT_CHANCE.p(),
        string_view::of(c"generators.Switch.default_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the switch has a default clause"),
    );
}

pub unsafe fn gen_switch(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let discriminant = CodeGen::value(cg, if Random::coin(r) { JsType::Number } else { JsType::Unknown }, 0);
    rt::scoped!(
        vector<*mut SwitchCase, allocator<*mut SwitchCase>>,
        cases = vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::new()
    );
    let n: i32 = 1i32.wrapping_add(Random::small_count(r, Tunable::as_int(SWITCH_MAX_CASES.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        rt::object!(inner = GenContext::inner(ctx, false, true));
        let mut icg = CodeGen::new(inner);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = CodeGen::body(
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(SWITCH_CASE_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5
                ))
            )
        );
        if Random::chance(r, Tunable::call(SWITCH_BREAK_CHANCE.p())) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                break_(t, string_view::new()) as *mut Statement,
            );
        }
        vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::push_back_move(
            &raw mut cases,
            case(
                t,
                if Random::chance(r, Tunable::call(SWITCH_INTEGER_LABEL_CHANCE.p())) {
                    CodeGen::integer(cg)
                } else {
                    CodeGen::value(cg, JsType::Unknown, 1)
                },
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            ),
        );
    }
    if Random::chance(r, Tunable::call(SWITCH_DEFAULT_CHANCE.p())) {
        rt::object!(inner = GenContext::inner(ctx, false, true));
        let mut icg = CodeGen::new(inner);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = CodeGen::body(
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(SWITCH_CASE_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5
                ))
            )
        );
        vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::insert(
            &raw mut cases,
            __wrap_iter::<*const *mut SwitchCase>::from_ptr(
                vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::begin_mut(&raw mut cases).add(Random::index(
                    r,
                    vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::size(&raw const cases).wrapping_add(1),
                )
                    as isize),
            ),
            &mut case(
                t,
                std::ptr::null_mut::<Expression>(),
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            ),
        );
    }
    push(
        out,
        switch(
            t,
            discriminant,
            &mut rt::scoped(vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::new_move(&raw mut cases)).0,
        ) as *mut Statement,
    );
    true
}

pub static TRY_CATCH_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_throw_chance() {
    Tunable::construct(
        TRY_CATCH_THROW_CHANCE.p(),
        string_view::of(c"generators.TryCatch.throw_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the try block ends with a throw"),
    );
}

pub static TRY_CATCH_PARAM_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_param_chance() {
    Tunable::construct(
        TRY_CATCH_PARAM_CHANCE.p(),
        string_view::of(c"generators.TryCatch.param_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the catch clause binds the exception"),
    );
}

pub static TRY_CATCH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_handler_max_statements() {
    Tunable::construct(
        TRY_CATCH_HANDLER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.TryCatch.handler_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the catch handler"),
    );
}

pub static TRY_CATCH_FINALLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_chance() {
    Tunable::construct(
        TRY_CATCH_FINALLY_CHANCE.p(),
        string_view::of(c"generators.TryCatch.finally_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of a finally block"),
    );
}

pub static TRY_CATCH_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_max_statements() {
    Tunable::construct(
        TRY_CATCH_FINALLY_MAX_STATEMENTS.p(),
        string_view::of(c"generators.TryCatch.finally_max_statements"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the finally block"),
    );
}

pub static TRY_CATCH_RICH_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_chance() {
    Tunable::construct(TRY_CATCH_RICH_HANDLER_CHANCE.p(), string_view::of(c"generators.TryCatch.rich_handler_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the catch handler gets a full nested body (loops, and await or yield where the function allows them)"));
}

pub static TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_max_statements() {
    Tunable::construct(
        TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.TryCatch.rich_handler_max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in such a catch handler"),
    );
}

pub unsafe fn gen_try_catch(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        block = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
    );
    if Random::chance(r, Tunable::call(TRY_CATCH_THROW_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            block,
            throw(t, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Statement,
        );
    }
    let param: string_view = if Random::chance(r, Tunable::call(TRY_CATCH_PARAM_CHANCE.p())) {
        Builder::fresh_name((*ctx).builder, string_view::of(c"e"))
    } else {
        string_view::new()
    };
    rt::object!(inner = GenContext::inner(ctx, false, false));
    if !param.empty() {
        GenContext::declare(inner, param, JsType::Error, false);
    }
    let mut icg = CodeGen::new(inner);
    // The handler is a merge point of the exception edges of the try block.
    let handler_statements: i32 = if Random::chance(r, Tunable::call(TRY_CATCH_RICH_HANDLER_CHANCE.p())) {
        1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS.p()).wrapping_sub(1),
            0.5,
        ))
    } else {
        Random::small_count(r, Tunable::as_int(TRY_CATCH_HANDLER_MAX_STATEMENTS.p()), 0.5)
    };
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        handler = CodeGen::body(&raw mut icg, inner, handler_statements)
    );
    if Random::chance(r, Tunable::call(TRY_CATCH_FINALLY_CHANCE.p())) {
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            finalizer = inner_body(ctx, cg, false, false, Tunable::as_int(TRY_CATCH_FINALLY_MAX_STATEMENTS.p()))
        );
        push(
            out,
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(block)).0,
                param,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(handler)).0,
                finalizer,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(block)).0,
                param,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(handler)).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement,
        );
    }
    true
}

pub static THROW_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_chance() {
    Tunable::construct(
        THROW_HANDLER_CHANCE.p(),
        string_view::of(c"generators.Throw.handler_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the catch handler gets statements, which can use the exception"),
    );
}

pub static THROW_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_max_statements() {
    Tunable::construct(
        THROW_HANDLER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.Throw.handler_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in such a catch handler"),
    );
}

pub unsafe fn gen_throw(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let error = Random::coin(r);
    let value: *mut Expression = if error {
        make(
            t,
            id(
                t,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"Error".as_ptr(),
                        c"TypeError".as_ptr(),
                        c"RangeError".as_ptr(),
                        c"SyntaxError".as_ptr(),
                    ]),
                )),
            ) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::string(cg)]),
            ))
            .0,
        ) as *mut Expression
    } else {
        CodeGen::value(cg, JsType::Unknown, 1)
    };
    // Only inside a try so that execution continues.
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        block =
            vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[throw(
                t, value
            )
                as *mut Statement]))
    );
    let param = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        handler = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if Random::chance(r, Tunable::call(THROW_HANDLER_CHANCE.p())) {
        rt::object!(inner = GenContext::inner(ctx, false, false));
        GenContext::declare(inner, param, if error { JsType::Error } else { JsType::Unknown }, false);
        let mut icg = CodeGen::new(inner);
        {
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(
                t_2.p(),
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(THROW_HANDLER_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut handler, t_2.live());
        }
    }
    push(
        out,
        try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut block)).0,
            param,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut handler)).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement,
    );
    true
}

pub static LABELED_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_block_max_statements() {
    Tunable::construct(
        LABELED_BLOCK_MAX_STATEMENTS.p(),
        string_view::of(c"generators.LabeledBlock.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the labeled block"),
    );
}

pub unsafe fn gen_labeled_block(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let label = Builder::fresh_name((*ctx).builder, string_view::of(c"L"));
    rt::object!(inner = GenContext::inner(ctx, false, false));
    vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut (*inner).syntax.labels, label);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(LABELED_BLOCK_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    if Random::coin(r) {
        vector::<*mut Statement, allocator<*mut Statement>>::insert(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).add(Random::index(
                    r,
                    vector::<*mut Statement, allocator<*mut Statement>>::size(body).wrapping_add(1),
                ) as isize),
            ),
            &mut (if_(
                t,
                CodeGen::condition(&raw mut icg, 1),
                break_(t, label) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    } else {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, break_(t, label) as *mut Statement);
    }
    push(
        out,
        labeled(
            t,
            label,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static RETURN_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_value_chance() {
    Tunable::construct(
        RETURN_VALUE_CHANCE.p(),
        string_view::of(c"generators.Return.value_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that the return has a value"),
    );
}

pub static RETURN_CONDITIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_conditional_chance() {
    Tunable::construct(
        RETURN_CONDITIONAL_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    // Conditional returns keep the rest of the function reachable.
    let ret_ = return_(
        t(ctx),
        if Random::chance(r, Tunable::call(RETURN_VALUE_CHANCE.p())) {
            CodeGen::value(cg, JsType::Unknown, 0)
        } else {
            std::ptr::null_mut::<Expression>()
        },
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(RETURN_CONDITIONAL_CHANCE.p())) {
        push(
            out,
            if_(
                t(ctx),
                CodeGen::condition(cg, 0),
                block(
                    t(ctx),
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[ret_]),
                    ))
                    .0,
                ) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    } else {
        push(out, ret_);
    }
    true
}

pub static BREAK_CONTINUE_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_break_continue_label_chance() {
    Tunable::construct(
        BREAK_CONTINUE_LABEL_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // The loop labels that are still in reach.
    rt::scoped!(vector<string_view, allocator<string_view>>, loop_labels = vector::<string_view, allocator<string_view>>::new());
    for label in rt::values(
        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut (*ctx).syntax.loop_labels).__i,
        vector::<string_view, allocator<string_view>>::end_mut(&raw mut (*ctx).syntax.loop_labels).__i,
    ) {
        if !eq_wrap_iter::<string_view>(
            find_wrap_iter_3::<*mut string_view, string_view>(
                vector::<string_view, allocator<string_view>>::begin_mut(&raw mut (*ctx).syntax.labels),
                vector::<string_view, allocator<string_view>>::end_mut(&raw mut (*ctx).syntax.labels),
                &raw const label,
            ),
            vector::<string_view, allocator<string_view>>::end_mut(&raw mut (*ctx).syntax.labels),
        ) {
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut loop_labels, label);
        }
    }
    let labeled = Random::chance(r, Tunable::call(BREAK_CONTINUE_LABEL_CHANCE.p()));
    let s: *mut Statement = if (*ctx).syntax.in_loop && Random::coin(r) {
        continue_(
            t,
            if labeled && !vector::<string_view, allocator<string_view>>::empty(&raw const loop_labels) {
                *Random::pick_mut::<string_view>(r, &raw mut loop_labels)
            } else {
                string_view::new()
            },
        ) as *mut Statement
    } else {
        break_(
            t,
            if labeled && !vector::<string_view, allocator<string_view>>::empty(&raw const (*ctx).syntax.labels) {
                *Random::pick_mut::<string_view>(r, &raw mut (*ctx).syntax.labels)
            } else {
                string_view::new()
            },
        ) as *mut Statement
    };
    push(
        out,
        if_(
            t,
            CodeGen::condition(cg, 0),
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[s]),
                ))
                .0,
            ) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement,
    );
    true
}

// --- JIT
// ------------------------------------------------------------------------

/// Picks a function to compile: a visible function variable, or a fresh one.
/// `*is_generator` tells if the function is a fresh generator function.
pub unsafe fn function_for_jit(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    is_generator: *mut bool,
) -> *mut Identifier {
    if !is_generator.is_null() {
        *is_generator = false;
    }
    let f = CodeGen::variable(cg, JsType::Function);
    if !f.is_null() {
        return f;
    }
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        decl = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if !gen_function_decl(ctx, cg, &raw mut decl) {
        return std::ptr::null_mut::<Identifier>();
    }
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            out,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut decl),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut decl),
    );
    if !is_generator.is_null() {
        *is_generator =
            (*rt::base_after::<Statement, _, FunctionData>(Node::cast_mut::<FunctionDeclaration>(*vector::<
                *mut Statement,
                allocator<*mut Statement>,
            >::front_mut(
                &raw mut decl
            )
                as *mut Node)))
            .is_generator;
    }
    // The declaration registered the name as the newest visible function.
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if matches!((*v).type_, JsType::Function) {
            return id(t(ctx), (*v).name);
        }
    }
    std::ptr::null_mut::<Identifier>()
}

pub static JIT_OPTIMIZE_MAX_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_max_warmup_calls() {
    Tunable::construct(
        JIT_OPTIMIZE_MAX_WARMUP_CALLS.p(),
        string_view::of(c"generators.JitOptimize.max_warmup_calls"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most calls between %PrepareFunctionForOptimization and the optimization request"),
    );
}

pub static JIT_OPTIMIZE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_turbofan_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_TURBOFAN_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static JIT_OPTIMIZE_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_extra_call_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.extra_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of a second call of the optimized function"),
    );
}

pub static JIT_OPTIMIZE_DEOPT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_deopt_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_DEOPT_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.deopt_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of a %DeoptimizeFunction followed by another call"),
    );
}

pub static JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_constant_caller_chance() {
    Tunable::construct(JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p(), string_view::of(c"generators.JitOptimize.constant_caller_chance"), 0.2, 0.0, 1.0, string_view::of(c"probability that the optimized function is a new caller passing literal arguments to the warmed-up function"));
}

pub static JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_outline_callee_chance() {
    Tunable::construct(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p(), string_view::of(c"generators.JitOptimize.outline_callee_chance"), 0.25, 0.0, 1.0, string_view::of(c"probability that the optimized function is a new caller and the callee gets %NeverOptimizeFunction or %DisableEagerInlining"));
}

pub static JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_never_optimize_callee_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p(),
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
    Tunable::construct(
        JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.JitOptimize.caller_max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the caller of an outlined callee"),
    );
}

pub static JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_caller_post_call_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.caller_post_call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a generated caller runs statements after the inner call before returning"),
    );
}

pub static JIT_OPTIMIZE_PREPARE_HELPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_prepare_helper_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.prepare_helper_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that another visible function is prepared for inlining before the warm-up calls"),
    );
}

pub static JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_array_warmup_chance() {
    Tunable::construct(JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE.p(), string_view::of(c"generators.JitOptimize.array_warmup_chance"), 0.2, 0.0, 1.0, string_view::of(c"probability that each warm-up call passes a new array literal first, so that the calls see arrays of different elements kinds"));
}

pub static JIT_OPTIMIZE_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_max_argument_lists() {
    Tunable::construct(
        JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p(),
        string_view::of(c"generators.JitOptimize.max_argument_lists"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"most different argument lists among the calls of the function to optimize"),
    );
}

pub static JIT_OPTIMIZE_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_warmup_reuse_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.warmup_reuse_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a warm-up call after the first one reuses an earlier argument list"),
    );
}

pub static JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_optimized_reuse_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p(),
        string_view::of(c"generators.JitOptimize.optimized_reuse_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a call of the optimized function reuses an earlier argument list"),
    );
}

pub static JIT_OPTIMIZE_OTHER_TYPES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_other_types_chance() {
    Tunable::construct(JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p(), string_view::of(c"generators.JitOptimize.other_types_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability that the first call of the optimized function passes arguments of other types than the warm-up, to force a deoptimization"));
}

pub unsafe fn gen_jit_optimize(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let mut is_generator = false;
    let f = function_for_jit(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    if !vector::<*mut Statement, allocator<*mut Statement>>::empty(out) {
        // A function that function_for_jit just declared: maybe a GC inside it.
        let decl = Node::as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(*vector::<
            *mut Statement,
            allocator<*mut Statement>,
        >::back_mut(out)
            as *mut Node);
        if !decl.is_null()
            && !(*rt::base_after::<Statement, _, FunctionData>(decl)).name.is_null()
            && eq((*(*rt::base_after::<Statement, _, FunctionData>(decl)).name).name, (*f).name)
            && !(*rt::base_after::<Statement, _, FunctionData>(decl)).body.is_null()
        {
            maybe_insert_gc_native(
                ctx,
                cg,
                &raw mut (*(*rt::base_after::<Statement, _, FunctionData>(decl)).body).body,
            );
        }
    }
    let mut name = (*f).name;
    let mut target_name = name;
    let constant_caller = Random::chance(r, Tunable::call(JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p()));
    let outline_callee = Random::chance(r, Tunable::call(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p()));
    let wrapped_caller = constant_caller || outline_callee;
    if wrapped_caller {
        target_name = Builder::fresh_name((*ctx).builder, string_view::of(c"caller"));
        rt::object!(caller_ctx = GenContext::nested(ctx, true, false, false, false));
        let mut caller_cg = CodeGen::new(caller_ctx);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            caller_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let mut inner_call: *mut Expression = if constant_caller {
            // Literal arguments, of the parameter types if they are known.
            rt::scoped!(vector<JsType, allocator<JsType>>, types = vector::<JsType, allocator<JsType>>::new());
            let info = Builder::info_of((*ctx).builder, name);
            if !info.is_null() {
                vector::<JsType, allocator<JsType>>::assign_x_vector(&raw mut types, &raw const (*info).parameters);
            }
            if vector::<JsType, allocator<JsType>>::empty(&raw const types) {
                vector::<JsType, allocator<JsType>>::assign_usize(
                    &raw mut types,
                    1usize.wrapping_add(Random::index(r, 3)),
                    &JsType::Unknown,
                );
            }
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            vector::<*mut Expression, allocator<*mut Expression>>::reserve(
                &raw mut args,
                vector::<JsType, allocator<JsType>>::size(&raw const types),
            );
            for type_ in rt::values(
                vector::<JsType, allocator<JsType>>::begin_mut(&raw mut types).__i,
                vector::<JsType, allocator<JsType>>::end_mut(&raw mut types).__i,
            ) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    CodeGen::literal(cg, type_),
                );
            }
            ast_builder::call(
                t,
                id(t, name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression
        } else {
            {
                rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                CodeGen::body(
                    t_2.p(),
                    &raw mut caller_cg,
                    caller_ctx,
                    1i32.wrapping_add(Random::small_count(
                        r,
                        Tunable::as_int(JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p()).wrapping_sub(1),
                        0.5,
                    )),
                );
                vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut caller_body, t_2.live());
            }
            CodeGen::call_with_arguments(&raw mut caller_cg, id(t, name) as *mut Expression, 3) as *mut Expression
        };
        if is_generator {
            // Without next(), the body of the generator does not run.
            inner_call = call_method(
                t,
                inner_call,
                string_view::of(c"next"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression;
        }
        if Random::chance(r, Tunable::call(JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p())) {
            let res = Builder::fresh_name((*ctx).builder, string_view::of(c"r"));
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut caller_body,
                let_(t, res, inner_call) as *mut Statement,
            );
            GenContext::declare(caller_ctx, res, JsType::Unknown, false);
            rt::object!(
                vector<*mut Statement, allocator<*mut Statement>>,
                post_body = CodeGen::body(
                    &raw mut caller_cg,
                    caller_ctx,
                    1i32.wrapping_add(Random::small_count(
                        r,
                        Tunable::as_int(JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p()).wrapping_sub(1),
                        0.5
                    ))
                )
            );
            for stmt in rt::values(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(post_body).__i,
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(post_body).__i,
            ) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut caller_body, stmt);
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut caller_body,
                return_(t, id(t, res) as *mut Expression) as *mut Statement,
            );
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut caller_body,
                return_(t, inner_call) as *mut Statement,
            );
        }
        maybe_insert_gc_native(ctx, cg, &raw mut caller_body);
        push(
            out,
            function_decl(
                t,
                target_name,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut caller_body)).0,
                false,
                false,
            ) as *mut Statement,
        );
        GenContext::declare(ctx, target_name, JsType::Function, false);
        if outline_callee {
            // Mark the callee so that the optimized caller emits a non-inlined or
            // non-eagerly-inlined call.
            if Random::chance(r, Tunable::call(JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p())) {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            string_view::of(c"NeverOptimizeFunction"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, name) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            } else {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            string_view::of(c"PrepareFunctionForOptimization"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, name) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            string_view::of(c"DisableEagerInlining"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, name) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
        } else {
            // The callee gets feedback too, so that the caller can inline it.
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, name) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
    } else if Random::chance(r, Tunable::call(JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p())) {
        rt::scoped!(vector<string_view, allocator<string_view>>, helpers = vector::<string_view, allocator<string_view>>::new());
        for v in rt::each(
            vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
            vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
        ) {
            if matches!((*v).type_, JsType::Function) && !eq((*v).name, name) {
                vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut helpers, (*v).name);
            }
        }
        if !vector::<string_view, allocator<string_view>>::empty(&raw const helpers) {
            let helper = *vector::<string_view, allocator<string_view>>::index_mut(
                &raw mut helpers,
                Random::index(r, vector::<string_view, allocator<string_view>>::size(&raw const helpers)),
            );
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, helper) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
            if Random::chance(r, Tunable::call(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p())) {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            string_view::of(c"DisableEagerInlining"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, helper) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
        }
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, target_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    let array_warmup = Random::chance(r, Tunable::call(JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE.p()));
    // A call of the function to optimize. A call of a generator function also
    // runs the body up to the first yield. The calls share at most a few
    // argument lists, with the reuse probabilities of Fuzzilli's
    // chooseArgumentLists() (V8CommonProfile.swift:155-194). The optimized
    // code then sees the types of the warm-up. Sometimes only the optimized
    // call gets arguments of other types, to force a deoptimization. A new
    // list has the arguments of call_with_arguments().
    rt::local!(lists, ArgumentLists);
    {
        rt::temp!(t_2, functional::function<*mut vector<*mut Expression, allocator<*mut Expression>>>);
        <functional::function<*mut vector<*mut Expression, allocator<*mut Expression>>>>::construct::<
            GenJitOptimizeClosure,
        >(t_2.p(), GenJitOptimizeClosure { cg, t: &raw mut t, name: &raw mut name });
        ArgumentLists::construct(lists, cg, t_2.live(), Tunable::as_int(JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p()));
    }
    let _lists = rt::guard(lists);
    let other_types = Random::chance(r, Tunable::call(JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p()));
    let call_target = {
        let t = &raw const t;
        let target_name = &raw const target_name;
        let name = &raw const name;
        let is_generator = &raw const is_generator;
        move |warmup: bool, call_idx: i32| -> *mut Statement {
            if wrapped_caller {
                return CodeGen::stmt(
                    cg,
                    ast_builder::call(
                        *t,
                        id(*t, *target_name) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                );
            }
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            if warmup {
                {
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    ArgumentLists::next(
                        t_2.p(),
                        lists,
                        if call_idx == 0 { 1.0 } else { Tunable::call(JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p()) },
                    );
                    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut args, t_2.live());
                }
            } else if call_idx == 0 && other_types {
                {
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    ArgumentLists::other_types(t_2.p(), lists);
                    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut args, t_2.live());
                }
            }
            if !warmup && vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const args) {
                {
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    ArgumentLists::next(t_2.p(), lists, Tunable::call(JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p()));
                    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut args, t_2.live());
                }
            }
            let call = ast_builder::call(
                *t,
                id(*t, *name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            );
            if warmup && array_warmup {
                vector::<*mut Expression, allocator<*mut Expression>>::insert(
                    &raw mut (*call).arguments,
                    __wrap_iter::<*const *mut Expression>::from_ptr(vector::<
                        *mut Expression,
                        allocator<*mut Expression>,
                    >::begin_mut(
                        &raw mut (*call).arguments
                    )),
                    &mut CodeGen::array_literal(cg, 1),
                );
            }
            if *is_generator {
                return CodeGen::stmt(
                    cg,
                    call_method(
                        *t,
                        call as *mut Expression,
                        string_view::of(c"next"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                );
            }
            CodeGen::stmt(cg, call as *mut Expression)
        }
    };
    let warmup: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(JIT_OPTIMIZE_MAX_WARMUP_CALLS.p()).wrapping_sub(1),
        0.5,
    ));
    for i in 0..warmup {
        push(out, call_target(true, i));
    }
    let tier: *const i8 = if Random::chance(r, Tunable::call(JIT_OPTIMIZE_TURBOFAN_CHANCE.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::from_s(tier),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, target_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(out, call_target(false, 0));
    if Random::chance(r, Tunable::call(JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p())) {
        push(out, call_target(false, 1));
    }
    if Random::chance(r, Tunable::call(JIT_OPTIMIZE_DEOPT_CHANCE.p())) {
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::of(c"DeoptimizeFunction"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, target_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
        push(out, call_target(false, 2));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitOptimizeClosure {
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub name: *mut string_view,
}

impl GenJitOptimizeClosure {
    #[inline]
    pub unsafe fn call(ret: *mut vector<*mut Expression, allocator<*mut Expression>>, this: *const Self) {
        *ret = vector::<*mut Expression, allocator<*mut Expression>>::new_copy(
            &raw const (*CodeGen::call_with_arguments((*this).cg, id(*(*this).t, *(*this).name) as *mut Expression, 3))
                .arguments,
        );
    }
}

rt::forward!(GenJitOptimizeClosure as Call_3<vector<*mut Expression, allocator<*mut Expression>>>: call(ret: *mut vector<*mut Expression, allocator<*mut Expression>>, this: *const Self) = Self::call);

pub unsafe fn gen_jit_baseline(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let f = function_for_jit(ctx, cg, out, std::ptr::null_mut::<bool>());
    if f.is_null() {
        return false;
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"CompileBaseline"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[f as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(
        out,
        CodeGen::stmt(cg, CodeGen::call_with_arguments(cg, id(t, (*f).name) as *mut Expression, 3) as *mut Expression),
    );
    true
}

pub static DEOPT_DEOPTIMIZE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_deopt_deoptimize_function_chance() {
    Tunable::construct(
        DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p(),
        string_view::of(c"generators.Deopt.deoptimize_function_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of %DeoptimizeFunction(f) rather than %NeverOptimizeFunction(f)"),
    );
}

pub unsafe fn gen_deopt(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::coin(r) {
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::of(c"DeoptimizeNow"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression,
            ),
        );
        return true;
    }
    let f = CodeGen::variable(cg, JsType::Function);
    if f.is_null() {
        return false;
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                if Random::chance(r, Tunable::call(DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p())) {
                    string_view::of(c"DeoptimizeFunction")
                } else {
                    string_view::of(c"NeverOptimizeFunction")
                },
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[f as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    true
}

pub static OSR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_statements() {
    Tunable::construct(
        OSR_LOOP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.OsrLoop.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the OSR loop body"),
    );
}

pub static OSR_LOOP_MIN_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_min_trigger_iteration() {
    Tunable::construct(
        OSR_LOOP_MIN_TRIGGER_ITERATION.p(),
        string_view::of(c"generators.OsrLoop.min_trigger_iteration"),
        1.0,
        0.0,
        256.0,
        string_view::of(c"earliest loop iteration at which %OptimizeOsr/%BaselineOsr is requested"),
    );
}

pub static OSR_LOOP_MAX_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_trigger_iteration() {
    Tunable::construct(
        OSR_LOOP_MAX_TRIGGER_ITERATION.p(),
        string_view::of(c"generators.OsrLoop.max_trigger_iteration"),
        5e01,
        1.0,
        256.0,
        string_view::of(c"latest loop iteration at which %OptimizeOsr/%BaselineOsr is requested"),
    );
}

pub static OSR_LOOP_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_function_chance() {
    Tunable::construct(
        OSR_LOOP_FUNCTION_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // The loop runs here, or in a new function that gets
    // %PrepareFunctionForOptimization before its call. Then the OSR request
    // finds a function with feedback.
    let in_function = Random::chance(r, Tunable::call(OSR_LOOP_FUNCTION_CHANCE.p()));
    rt::object!(function_ctx = GenContext::nested(ctx, true, false, false, false));
    let at: *mut GenContext = if in_function { function_ctx } else { ctx };
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    rt::object!(inner = GenContext::inner(at, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(OSR_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    let osr = CodeGen::stmt(
        &raw mut icg,
        native(
            t,
            if Random::coin(r) { string_view::of(c"OptimizeOsr") } else { string_view::of(c"BaselineOsr") },
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ) as *mut Expression,
    );
    vector::<*mut Statement, allocator<*mut Statement>>::insert(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(
            body,
        )),
        &mut (if_(
            t,
            binary(
                t,
                BinaryOp::StrictEq,
                id(t, counter) as *mut Expression,
                num(
                    t,
                    Random::range(
                        r,
                        Tunable::as_int(OSR_LOOP_MIN_TRIGGER_ITERATION.p()) as isize,
                        Tunable::as_int(OSR_LOOP_MAX_TRIGGER_ITERATION.p()) as isize,
                    ) as f64,
                ) as *mut Expression,
            ) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[osr]),
                ))
                .0,
            ) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement),
    );
    let loop_ = counted_loop(
        t,
        counter,
        num(t, Random::pick_initializer_list::<f64>(r, initializer_list::<f64>::of(&[5.0, 7.0, 10.0, 20.0, 100.0])))
            as *mut Expression,
        block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
            as *mut Statement,
    ) as *mut Statement;
    if !in_function {
        push(out, loop_);
        return true;
    }
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[loop_]),
            ))
            .0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, name, JsType::Function, false);
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            call(
                t,
                id(t, name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        ),
    );
    true
}

pub static JIT_TRICKY_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_iterations() {
    Tunable::construct(
        JIT_TRICKY_ITERATIONS.p(),
        string_view::of(c"generators.JitTricky.iterations"),
        5e01,
        1e01,
        1e03,
        string_view::of(c"iterations of each loop that calls the function"),
    );
}

pub static JIT_TRICKY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_params() {
    Tunable::construct(
        JIT_TRICKY_MAX_PARAMS.p(),
        string_view::of(c"generators.JitTricky.max_params"),
        2.0,
        0.0,
        8.0,
        string_view::of(c"most parameters after the iteration count"),
    );
}

pub static JIT_TRICKY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_statements() {
    Tunable::construct(
        JIT_TRICKY_MAX_STATEMENTS.p(),
        string_view::of(c"generators.JitTricky.max_statements"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"most statements in each part of the function body and in a gated block"),
    );
}

pub static JIT_TRICKY_ONE_ITERATION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_one_iteration_chance() {
    Tunable::construct(
        JIT_TRICKY_ONE_ITERATION_CHANCE.p(),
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
    Tunable::construct(
        JIT_TRICKY_LATE_CHANCE.p(),
        string_view::of(c"generators.JitTricky.late_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the one iteration is among the last ones"),
    );
}

pub static JIT_TRICKY_LATE_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_late_iterations() {
    Tunable::construct(
        JIT_TRICKY_LATE_ITERATIONS.p(),
        string_view::of(c"generators.JitTricky.late_iterations"),
        5.0,
        1.0,
        1e03,
        string_view::of(c"number of last iterations that a late gate picks from"),
    );
}

pub static JIT_TRICKY_MAX_MODULUS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_modulus() {
    Tunable::construct(
        JIT_TRICKY_MAX_MODULUS.p(),
        string_view::of(c"generators.JitTricky.max_modulus"),
        25.0,
        2.0,
        1e03,
        string_view::of(c"largest m of a gate that runs in every m-th iteration"),
    );
}

pub static JIT_TRICKY_CALLER_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_caller_gate_chance() {
    Tunable::construct(
        JIT_TRICKY_CALLER_GATE_CHANCE.p(),
        string_view::of(c"generators.JitTricky.caller_gate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a calling loop runs gated code too"),
    );
}

pub static JIT_TRICKY_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_optimize_chance() {
    Tunable::construct(
        JIT_TRICKY_OPTIMIZE_CHANCE.p(),
        string_view::of(c"generators.JitTricky.optimize_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of an optimization request in the calling loop"),
    );
}

pub static JIT_TRICKY_MAX_OPTIMIZE_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_optimize_iteration() {
    Tunable::construct(
        JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p(),
        string_view::of(c"generators.JitTricky.max_optimize_iteration"),
        25.0,
        0.0,
        1e03,
        string_view::of(c"latest iteration of the optimization request"),
    );
}

pub static JIT_TRICKY_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_turbofan_chance() {
    Tunable::construct(
        JIT_TRICKY_TURBOFAN_CHANCE.p(),
        string_view::of(c"generators.JitTricky.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static JIT_TRICKY_REPEAT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_repeat_chance() {
    Tunable::construct(
        JIT_TRICKY_REPEAT_CHANCE.p(),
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
    Tunable::construct(
        JIT_TRICKY_MAX_ROUNDS.p(),
        string_view::of(c"generators.JitTricky.max_rounds"),
        2.0,
        2.0,
        8.0,
        string_view::of(c"most runs of a repeated calling loop"),
    );
}

pub static JIT_TRICKY_FINAL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_final_loop_chance() {
    Tunable::construct(
        JIT_TRICKY_FINAL_LOOP_CHANCE.p(),
        string_view::of(c"generators.JitTricky.final_loop_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of a last calling loop with other arguments"),
    );
}

pub static JIT_TRICKY_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_guard_chance() {
    Tunable::construct(JIT_TRICKY_GUARD_CHANCE.p(), string_view::of(c"generators.JitTricky.guard_chance"), 0.8, 0.0, 1.0, string_view::of(c"probability that the call in a calling loop is in a try block whose handler ends the loop, so that an exception does not end the program"));
}

/// Fuzzilli's JITTrickyFunction template. A function gets the iteration count
/// of a calling loop as its first parameter, and it runs some code only in
/// some iterations. The function gets feedback without that code, and the
/// loop requests its optimization. Then the gated code runs in optimized code.
/// A repeated loop can optimize the function again after a deopt.
pub unsafe fn gen_jit_tricky(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let iterations = Tunable::as_int(JIT_TRICKY_ITERATIONS.p());
    let max_statements = Tunable::as_int(JIT_TRICKY_MAX_STATEMENTS.p());
    let statements = move || 1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5));
    // `if (gate) { ... }`: code that runs in one iteration of `counter`
    // (often a late one) or in every m-th iteration.
    let gated = {
        let iterations = &raw const iterations;
        move |at: *mut GenContext, counter: string_view| -> *mut Statement {
            let test: *mut Expression = if Random::chance(r, Tunable::call(JIT_TRICKY_ONE_ITERATION_CHANCE.p())) {
                let late = Tunable::as_int(JIT_TRICKY_LATE_ITERATIONS.p()).min(*iterations);
                let k: isize = if Random::chance(r, Tunable::call(JIT_TRICKY_LATE_CHANCE.p())) {
                    Random::range(r, (*iterations).wrapping_sub(late) as isize, (*iterations).wrapping_sub(1) as isize)
                } else {
                    Random::range(r, 0, (*iterations).wrapping_sub(1) as isize)
                };
                binary(t, BinaryOp::StrictEq, id(t, counter) as *mut Expression, num(t, k as f64) as *mut Expression)
                    as *mut Expression
            } else {
                let m = Random::range(r, 2, Tunable::as_int(JIT_TRICKY_MAX_MODULUS.p()) as isize);
                binary(
                    t,
                    BinaryOp::StrictEq,
                    binary(t, BinaryOp::Mod, id(t, counter) as *mut Expression, num(t, m as f64) as *mut Expression)
                        as *mut Expression,
                    num(t, 0.0) as *mut Expression,
                ) as *mut Expression
            };
            rt::object!(block = GenContext::inner(at, false, false));
            let mut bcg = CodeGen::new(block);
            {
                rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                if_(
                    t,
                    test,
                    ast_builder::block(t, {
                        CodeGen::body(t_2.p(), &raw mut bcg, block, statements());
                        t_2.live()
                    }) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement
            }
        }
    };
    // The function: its parameters are the iteration count and the generated
    // parameters. Its body has generated code, a gated block, more generated
    // code and a return.
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    GenContext::declare(nested, counter, JsType::Number, false);
    let params_count = Random::range(r, 0, Tunable::as_int(JIT_TRICKY_MAX_PARAMS.p()) as isize) as i32;
    rt::scoped!(vector<JsType, allocator<JsType>>, param_types = vector::<JsType, allocator<JsType>>::new());
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = CodeGen::parameters(
            cg,
            nested,
            params_count,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            &raw mut param_types
        )
    );
    vector::<*mut Expression, allocator<*mut Expression>>::insert(
        params,
        __wrap_iter::<*const *mut Expression>::from_ptr(
            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(params),
        ),
        &mut (id(t, counter) as *mut Expression),
    );
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut inner, nested, statements())
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, gated(nested, counter));
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        rest = CodeGen::body(&raw mut inner, nested, statements())
    );
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            body,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(rest),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(rest),
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    let fn_ = function_decl(
        t,
        name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*fn_).base_function_data.params,
        params,
    );
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    // The signature: the iteration count, then the generated parameters.
    let signature = &raw mut (*Builder::record_info((*ctx).builder, name)).parameters;
    vector::<JsType, allocator<JsType>>::assign_initializer_list_initializer_list_3(
        signature,
        initializer_list::of(&[JsType::Number]),
    );
    vector::<JsType, allocator<JsType>>::insert_copy_with_last_wrap_iter_wrap_iter(
        signature,
        __wrap_iter::<*const JsType>::from_ptr(vector::<JsType, allocator<JsType>>::end_mut(signature)),
        vector::<JsType, allocator<JsType>>::begin_mut(&raw mut param_types),
        vector::<JsType, allocator<JsType>>::end_mut(&raw mut param_types),
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    // A calling loop over the iteration count j. Its body has an optional
    // gated block, the call f(j, ...) and an optional optimization request in
    // iteration k.
    let param_types = &raw mut param_types;
    let iterations = &raw const iterations;
    let calling_loop = move |optimize: bool| -> *mut Statement {
        let loop_counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
        rt::object!(loop_ = GenContext::inner(ctx, true, false));
        GenContext::declare(loop_, loop_counter, JsType::Number, false);
        let mut lcg = CodeGen::new(loop_);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            loop_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        if Random::chance(r, Tunable::call(JIT_TRICKY_CALLER_GATE_CHANCE.p())) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut loop_body,
                gated(loop_, loop_counter),
            );
        }
        // Arguments of the parameter types: the same types in each iteration.
        let call: *mut CallExpression = {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            ast_builder::call(t, id(t, name) as *mut Expression, {
                CodeGen::arguments_for(t_2.p(), &raw mut lcg, param_types);
                t_2.live()
            })
        };
        vector::<*mut Expression, allocator<*mut Expression>>::insert(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*call).arguments),
            ),
            &mut (id(t, loop_counter) as *mut Expression),
        );
        if Random::chance(r, Tunable::call(JIT_TRICKY_GUARD_CHANCE.p())) {
            // A function that throws once usually throws in each iteration, so
            // the handler ends the loop.
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut loop_body,
                try_(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::stmt(&raw mut lcg, call as *mut Expression)]),
                    ))
                    .0,
                    Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[break_(t, string_view::new()) as *mut Statement]),
                    ))
                    .0,
                    std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                ) as *mut Statement,
            );
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut loop_body,
                CodeGen::stmt(&raw mut lcg, call as *mut Expression),
            );
        }
        if optimize {
            let at = Random::range(
                r,
                0,
                Tunable::as_int(JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p()).min((*iterations).wrapping_sub(1)) as isize,
            );
            let tier: *const i8 = if Random::chance(r, Tunable::call(JIT_TRICKY_TURBOFAN_CHANCE.p())) {
                c"OptimizeFunctionOnNextCall".as_ptr()
            } else {
                c"OptimizeMaglevOnNextCall".as_ptr()
            };
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut loop_body,
                if_(
                    t,
                    binary(
                        t,
                        BinaryOp::StrictEq,
                        id(t, loop_counter) as *mut Expression,
                        num(t, at as f64) as *mut Expression,
                    ) as *mut Expression,
                    ast_builder::block(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[CodeGen::stmt(
                                &raw mut lcg,
                                native(
                                    t,
                                    string_view::from_s(tier),
                                    &mut rt::scoped(
                                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                            initializer_list::of(&[id(t, name) as *mut Expression]),
                                        ),
                                    )
                                    .0,
                                ) as *mut Expression,
                            )]),
                        ))
                        .0,
                    ) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
        }
        counted_loop(
            t,
            loop_counter,
            num(t, *iterations as f64) as *mut Expression,
            ast_builder::block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut loop_body)).0,
            ) as *mut Statement,
        ) as *mut Statement
    };
    let mut loop_: *mut Statement = calling_loop(Random::chance(r, Tunable::call(JIT_TRICKY_OPTIMIZE_CHANCE.p())));
    if Random::chance(r, Tunable::call(JIT_TRICKY_REPEAT_CHANCE.p())) {
        let rounds = Random::range(r, 2, Tunable::as_int(JIT_TRICKY_MAX_ROUNDS.p()) as isize) as i32;
        loop_ = counted_loop(
            t,
            Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
            num(t, rounds as f64) as *mut Expression,
            ast_builder::block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[loop_]),
                ))
                .0,
            ) as *mut Statement,
        ) as *mut Statement;
    }
    push(out, loop_);
    // A last loop passes other arguments to the optimized function.
    if Random::chance(r, Tunable::call(JIT_TRICKY_FINAL_LOOP_CHANCE.p())) {
        push(out, calling_loop(false));
    }
    true
}

pub static LAZY_DEOPT_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_params() {
    Tunable::construct(
        LAZY_DEOPT_MAX_PARAMS.p(),
        string_view::of(c"generators.LazyDeopt.max_params"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most parameters after the first parameter of the function"),
    );
}

pub static LAZY_DEOPT_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_statements() {
    Tunable::construct(
        LAZY_DEOPT_MAX_STATEMENTS.p(),
        string_view::of(c"generators.LazyDeopt.max_statements"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"most statements before and after the deoptimization point"),
    );
}

pub static LAZY_DEOPT_TRIGGER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_trigger_max_statements() {
    Tunable::construct(
        LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.LazyDeopt.trigger_max_statements"),
        2.0,
        0.0,
        32.0,
        string_view::of(c"most statements in the callback or coercion hook"),
    );
}

pub static LAZY_DEOPT_MAX_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_warmup_calls() {
    Tunable::construct(
        LAZY_DEOPT_MAX_WARMUP_CALLS.p(),
        string_view::of(c"generators.LazyDeopt.max_warmup_calls"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"most warm-up calls before the optimization request"),
    );
}

pub static LAZY_DEOPT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_depth() {
    Tunable::construct(
        LAZY_DEOPT_MAX_DEPTH.p(),
        string_view::of(c"generators.LazyDeopt.max_depth"),
        5.0,
        2.0,
        32.0,
        string_view::of(c"largest depth of the bounded recursion"),
    );
}

pub static LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_deoptimize_function_chance() {
    Tunable::construct(
        LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.deoptimize_function_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %DeoptimizeFunction rather than %DeoptimizeNow"),
    );
}

pub static LAZY_DEOPT_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_gate_chance() {
    Tunable::construct(
        LAZY_DEOPT_GATE_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.gate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a counter gates the deoptimization until the optimized call"),
    );
}

pub static LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_outline_trigger_chance() {
    Tunable::construct(
        LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.outline_trigger_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the callback gets %NeverOptimizeFunction or %DisableEagerInlining"),
    );
}

pub static LAZY_DEOPT_ARRAY_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_array_callback_chance() {
    Tunable::construct(
        LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.array_callback_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an array method calls the callback"),
    );
}

pub static LAZY_DEOPT_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_turbofan_chance() {
    Tunable::construct(
        LAZY_DEOPT_TURBOFAN_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub static LAZY_DEOPT_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_guard_chance() {
    Tunable::construct(
        LAZY_DEOPT_GUARD_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.guard_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a top-level call is in a try statement"),
    );
}

pub static LAZY_DEOPT_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_extra_call_chance() {
    Tunable::construct(
        LAZY_DEOPT_EXTRA_CALL_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.extra_call_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of one more call after the deoptimization"),
    );
}

pub static LAZY_DEOPT_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_argument_lists() {
    Tunable::construct(
        LAZY_DEOPT_MAX_ARGUMENT_LISTS.p(),
        string_view::of(c"generators.LazyDeopt.max_argument_lists"),
        2.0,
        1.0,
        8.0,
        string_view::of(c"most different lists of the arguments after the first one among the calls of the function"),
    );
}

pub static LAZY_DEOPT_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_warmup_reuse_chance() {
    Tunable::construct(
        LAZY_DEOPT_WARMUP_REUSE_CHANCE.p(),
        string_view::of(c"generators.LazyDeopt.warmup_reuse_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a warm-up call after the first one reuses an earlier argument list"),
    );
}

pub static LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_optimized_reuse_chance() {
    Tunable::construct(
        LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    let warmup: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(LAZY_DEOPT_MAX_WARMUP_CALLS.p()).wrapping_sub(1),
        0.5,
    ));
    let max_statements = Tunable::as_int(LAZY_DEOPT_MAX_STATEMENTS.p());
    let statements = move || 1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5));
    let deopt_stmt = move || -> *mut Statement {
        if Random::chance(r, Tunable::call(LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p())) {
            return expr_stmt(
                t,
                native(
                    t,
                    string_view::of(c"DeoptimizeFunction"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ) as *mut Statement;
        }
        expr_stmt(
            t,
            native(
                t,
                string_view::of(c"DeoptimizeNow"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        ) as *mut Statement
    };
    let mode = GenLazyDeoptMode::from_raw(Random::index(r, 3) as u32);
    let gated = Random::chance(r, Tunable::call(LAZY_DEOPT_GATE_CHANCE.p()));
    let mut counter = string_view::new();
    if matches!(mode, GenLazyDeoptMode::Recursive) || gated {
        counter = Builder::fresh_name((*ctx).builder, string_view::of(c"c"));
        push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
        // Mark the counter constant so that generated statements do not change it.
        GenContext::declare(ctx, counter, JsType::Number, true);
    }
    let gated_deopt = {
        let counter = &raw const counter;
        move || -> *mut Statement {
            let d: *mut Statement = deopt_stmt();
            if !gated {
                return d;
            }
            let inc = update(t, UpdateOp::Increment, true, id(t, *counter) as *mut Expression) as *mut Expression;
            let test = binary(t, BinaryOp::GreaterThanEq, inc, num(t, warmup.wrapping_add(1) as f64) as *mut Expression)
                as *mut Expression;
            if_(
                t,
                test,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[d]),
                    ))
                    .0,
                ) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
    };
    let mut trig_name = string_view::new();
    let mut trig_params_count: i32 = 0;
    let mut obj_name = string_view::new();
    let mut string_coercion = false;
    let mut max_depth: isize = 0;
    if matches!(mode, GenLazyDeoptMode::Callback) {
        // A callback function that requests a deoptimization of the outer frame.
        trig_name = Builder::fresh_name((*ctx).builder, string_view::of(c"trig"));
        rt::object!(trig_ctx = GenContext::nested(ctx, true, false, false, false));
        trig_params_count = Random::range(r, 0, Tunable::as_int(LAZY_DEOPT_MAX_PARAMS.p()) as isize) as i32;
        rt::object!(
            vector<*mut Expression, allocator<*mut Expression>>,
            trig_params = CodeGen::parameters(
                cg,
                trig_ctx,
                trig_params_count,
                string_view::of(c"a"),
                std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
            )
        );
        let mut trig_cg = CodeGen::new(trig_ctx);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            trig_body = CodeGen::body(
                &raw mut trig_cg,
                trig_ctx,
                Random::small_count(r, Tunable::as_int(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(trig_body, gated_deopt());
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            trig_body,
            return_(t, CodeGen::value(&raw mut trig_cg, JsType::Unknown, 1)) as *mut Statement,
        );
        let trig_fn = function_decl(
            t,
            trig_name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(trig_body)).0,
            false,
            false,
        );
        vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
            &raw mut (*trig_fn).base_function_data.params,
            trig_params,
        );
        push(out, trig_fn as *mut Statement);
        GenContext::declare(ctx, trig_name, JsType::Function, false);
        if Random::chance(r, Tunable::call(LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p())) {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        if Random::coin(r) {
                            string_view::of(c"NeverOptimizeFunction")
                        } else {
                            string_view::of(c"DisableEagerInlining")
                        },
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, trig_name) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        } else {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        string_view::of(c"PrepareFunctionForOptimization"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, trig_name) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        // An object whose coercion method requests a deoptimization of the caller.
        obj_name = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        push(out, let_(t, obj_name, CodeGen::object_literal(cg, 1)) as *mut Statement);
        GenContext::declare(ctx, obj_name, JsType::Object, false);
        rt::object!(hook_ctx = GenContext::nested(ctx, true, false, false, false));
        let mut hook_cg = CodeGen::new(hook_ctx);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            hook_body = CodeGen::body(
                &raw mut hook_cg,
                hook_ctx,
                Random::small_count(r, Tunable::as_int(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(hook_body, gated_deopt());
        let hook_kind = Random::index(r, 3);
        string_coercion = hook_kind == 1;
        // Return a primitive value so that the conversion succeeds.
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            hook_body,
            return_(
                t,
                if string_coercion { CodeGen::string(&raw mut hook_cg) } else { CodeGen::number(&raw mut hook_cg) },
            ) as *mut Statement,
        );
        let target: *mut Expression = if hook_kind == 0 {
            member(t, id(t, obj_name) as *mut Expression, string_view::of(c"valueOf")) as *mut Expression
        } else if hook_kind == 1 {
            member(t, id(t, obj_name) as *mut Expression, string_view::of(c"toString")) as *mut Expression
        } else {
            index(
                t,
                id(t, obj_name) as *mut Expression,
                member(t, id(t, string_view::of(c"Symbol")) as *mut Expression, string_view::of(c"toPrimitive"))
                    as *mut Expression,
            ) as *mut Expression
        };
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    target,
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(hook_body)).0,
                        false,
                        false,
                    ) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    } else {
        max_depth = Random::range(r, 2, Tunable::as_int(LAZY_DEOPT_MAX_DEPTH.p()) as isize);
    }
    // The target function: code before the trigger, the trigger, code after
    // the trigger, and a return.
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let mut first_param = Builder::fresh_name((*ctx).builder, string_view::of(c"a"));
    GenContext::declare(
        f_ctx,
        first_param,
        if matches!(mode, GenLazyDeoptMode::Callback) { JsType::Function } else { JsType::Unknown },
        false,
    );
    let extra_params = Random::range(r, 0, Tunable::as_int(LAZY_DEOPT_MAX_PARAMS.p()) as isize) as i32;
    rt::scoped!(vector<JsType, allocator<JsType>>, param_types = vector::<JsType, allocator<JsType>>::new());
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = CodeGen::parameters(
            cg,
            f_ctx,
            extra_params,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            &raw mut param_types
        )
    );
    vector::<*mut Expression, allocator<*mut Expression>>::insert(
        params,
        __wrap_iter::<*const *mut Expression>::from_ptr(
            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(params),
        ),
        &mut (id(t, first_param) as *mut Expression),
    );
    let mut f_cg = CodeGen::new(f_ctx);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut f_cg, f_ctx, statements())
    );
    if matches!(mode, GenLazyDeoptMode::Callback) {
        let callee = id(t, *if !gated || Random::coin(r) { &raw mut first_param } else { &raw mut trig_name })
            as *mut Expression;
        let call: *mut Expression = if Random::chance(r, Tunable::call(LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p())) {
            let method = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"map".as_ptr(),
                    c"forEach".as_ptr(),
                    c"filter".as_ptr(),
                    c"some".as_ptr(),
                    c"every".as_ptr(),
                    c"find".as_ptr(),
                    c"findIndex".as_ptr(),
                    c"flatMap".as_ptr(),
                ]),
            );
            let arr = array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
                        CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
                    ]),
                ))
                .0,
            ) as *mut Expression;
            call_method(
                t,
                arr,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[callee]),
                ))
                .0,
            ) as *mut Expression
        } else {
            CodeGen::call_with_arguments(&raw mut f_cg, callee, trig_params_count) as *mut Expression
        };
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            body,
            CodeGen::declare(&raw mut f_cg, call, JsType::Unknown, string_view::of(c"v")),
        );
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        let operand = id(t, first_param) as *mut Expression;
        let coerced: *mut Expression = if string_coercion {
            {
                rt::temp!(t_3, vector<string_view, allocator<string_view>>);
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                if Random::coin(r) {
                    binary(t, BinaryOp::Add, operand, CodeGen::string(&raw mut f_cg)) as *mut Expression
                } else {
                    *t_3.p() =
                        vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
                            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        ]));
                    template(t, t_3.live(), {
                        *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[operand]),
                        );
                        t_2.live()
                    }) as *mut Expression
                }
            }
        } else {
            match Random::index(r, 3) {
                0 => binary(t, CodeGen::random_arithmetic_op(r), operand, CodeGen::number(&raw mut f_cg))
                    as *mut Expression,
                1 => unary(t, UnaryOp::Plus, operand) as *mut Expression,
                _ => binary(t, BinaryOp::Eq, operand, CodeGen::integer(&raw mut f_cg)) as *mut Expression,
            }
        };
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            body,
            CodeGen::declare(&raw mut f_cg, coerced, JsType::Unknown, string_view::of(c"v")),
        );
    } else {
        // Recurse while counter < max_depth, then deoptimize all active frames.
        let cond = binary(
            t,
            BinaryOp::LessThan,
            id(t, counter) as *mut Expression,
            num(t, max_depth as f64) as *mut Expression,
        ) as *mut Expression;
        let inc = CodeGen::stmt(
            &raw mut f_cg,
            assign(
                t,
                id(t, counter) as *mut Expression,
                binary(t, BinaryOp::Add, id(t, counter) as *mut Expression, num(t, 1.0) as *mut Expression)
                    as *mut Expression,
                AssignOp::Assign,
            ) as *mut Expression,
        );
        let rec_call: *mut CallExpression = {
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            ast_builder::call(t, id(t, fn_name) as *mut Expression, {
                CodeGen::arguments_for(t_3.p(), &raw mut f_cg, &raw const param_types);
                t_3.live()
            })
        };
        vector::<*mut Expression, allocator<*mut Expression>>::insert(
            &raw mut (*rec_call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*rec_call).arguments),
            ),
            &mut CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
        );
        let rec_stmt =
            CodeGen::declare(&raw mut f_cg, rec_call as *mut Expression, JsType::Unknown, string_view::of(c"v"));
        if gated {
            let else_block = block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::<*mut Statement>::of(&[deopt_stmt()]),
                ))
                .0,
            ) as *mut Statement;
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                if_(
                    t,
                    cond,
                    block(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[inc, rec_stmt]),
                        ))
                        .0,
                    ) as *mut Statement,
                    else_block,
                ) as *mut Statement,
            );
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                if_(
                    t,
                    cond,
                    block(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[inc, rec_stmt]),
                        ))
                        .0,
                    ) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, deopt_stmt());
        }
    }
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        after = CodeGen::body(&raw mut f_cg, f_ctx, statements())
    );
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            body,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(after),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(after),
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    maybe_insert_gc_native(ctx, cg, body);
    let fn_ = function_decl(
        t,
        fn_name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*fn_).base_function_data.params,
        params,
    );
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // The signature: the trigger (a callback or any value), then the
    // generated parameters.
    let signature = &raw mut (*Builder::record_info((*ctx).builder, fn_name)).parameters;
    vector::<JsType, allocator<JsType>>::assign_initializer_list_initializer_list_3(
        signature,
        initializer_list::<JsType>::of(&[if matches!(mode, GenLazyDeoptMode::Callback) {
            JsType::Function
        } else {
            JsType::Unknown
        }]),
    );
    vector::<JsType, allocator<JsType>>::insert_copy_with_last_wrap_iter_wrap_iter(
        signature,
        __wrap_iter::<*const JsType>::from_ptr(vector::<JsType, allocator<JsType>>::end_mut(signature)),
        vector::<JsType, allocator<JsType>>::begin_mut(&raw mut param_types),
        vector::<JsType, allocator<JsType>>::end_mut(&raw mut param_types),
    );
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
    let guard = Random::chance(r, Tunable::call(LAZY_DEOPT_GUARD_CHANCE.p()));
    // The arguments after the first one share a few lists, as in JitOptimize,
    // so that the optimized code sees the types of the warm-up.
    rt::local!(lists, ArgumentLists);
    {
        rt::temp!(t_2, functional::function<*mut vector<*mut Expression, allocator<*mut Expression>>>);
        <functional::function<*mut vector<*mut Expression, allocator<*mut Expression>>>>::construct::<
            GenLazyDeoptClosure,
        >(t_2.p(), GenLazyDeoptClosure { cg, param_types: &raw mut param_types });
        ArgumentLists::construct(lists, cg, t_2.live(), Tunable::as_int(LAZY_DEOPT_MAX_ARGUMENT_LISTS.p()));
    }
    let _lists = rt::guard(lists);
    let mut calls: i32 = 0;
    let counter = &raw const counter;
    let trig_name = &raw const trig_name;
    let obj_name = &raw const obj_name;
    let string_coercion = &raw const string_coercion;
    let calls = &raw mut calls;
    let emit_call = move |trigger_active: bool| {
        if matches!(mode, GenLazyDeoptMode::Recursive) {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(t, id(t, *counter) as *mut Expression, num(t, 0.0) as *mut Expression, AssignOp::Assign)
                        as *mut Expression,
                ),
            );
        }
        let first_arg: *mut Expression = if matches!(mode, GenLazyDeoptMode::Callback) {
            {
                rt::temp!(t_2, vector<string_view, allocator<string_view>>);
                if trigger_active || gated {
                    id(t, *trig_name) as *mut Expression
                } else {
                    *t_2.p() = vector::<string_view, allocator<string_view>>::new();
                    arrow_expr(t, t_2.live(), CodeGen::integer(cg), false) as *mut Expression
                }
            }
        } else if matches!(mode, GenLazyDeoptMode::Coercion) {
            if trigger_active || gated {
                id(t, *obj_name) as *mut Expression
            } else if *string_coercion {
                CodeGen::string(cg)
            } else {
                CodeGen::number(cg)
            }
        } else {
            CodeGen::value(cg, JsType::Unknown, 1)
        };
        let reuse_chance: f64 = if *calls == 0 {
            1.0
        } else if trigger_active {
            Tunable::call(LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p())
        } else {
            Tunable::call(LAZY_DEOPT_WARMUP_REUSE_CHANCE.p())
        };
        *calls = (*calls).wrapping_add(1);
        let call: *mut CallExpression = {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            ast_builder::call(t, id(t, fn_name) as *mut Expression, {
                ArgumentLists::next(t_2.p(), lists, reuse_chance);
                t_2.live()
            })
        };
        vector::<*mut Expression, allocator<*mut Expression>>::insert_copy(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*call).arguments),
            ),
            &raw const first_arg,
        );
        let mut stmt = CodeGen::stmt(cg, call as *mut Expression);
        if guard {
            stmt = try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[stmt]),
                ))
                .0,
                Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement;
        }
        push(out, stmt);
    };
    for _ in 0..warmup {
        emit_call(false);
    }
    let tier: *const i8 = if Random::chance(r, Tunable::call(LAZY_DEOPT_TURBOFAN_CHANCE.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::from_s(tier),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    emit_call(true);
    if Random::chance(r, Tunable::call(LAZY_DEOPT_EXTRA_CALL_CHANCE.p())) {
        emit_call(true);
    }
    true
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeoptClosure {
    pub cg: *mut CodeGen,
    pub param_types: *mut vector<JsType, allocator<JsType>>,
}

impl GenLazyDeoptClosure {
    #[inline]
    pub unsafe fn call(ret: *mut vector<*mut Expression, allocator<*mut Expression>>, this: *const Self) {
        CodeGen::arguments_for(ret, (*this).cg, (*this).param_types);
    }
}

rt::forward!(GenLazyDeoptClosure as Call_3<vector<*mut Expression, allocator<*mut Expression>>>: call(ret: *mut vector<*mut Expression, allocator<*mut Expression>>, this: *const Self) = Self::call);

pub static NATIVE_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_native_call_declare_chance() {
    Tunable::construct(
        NATIVE_CALL_DECLARE_CHANCE.p(),
        string_view::of(c"generators.NativeCall.declare_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the result of the %Native call is bound to a variable"),
    );
}

pub unsafe fn gen_native_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let n = Random::pick::<NativeFunction>(r, Environment::natives((*ctx).env));
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    // Some natives need a fixed argument shape, for example an integer offset
    // for %ConstructSlicedString (values_generators.cc).
    let shaped = native_arguments_for(cg, (*n).name, &raw mut args);
    let mut i: i32 = 0;
    while i < (*n).args && !shaped {
        let mut arg: *mut Expression = std::ptr::null_mut::<Expression>();
        if !matches!((*n).arg_type, JsType::Unknown) {
            arg = CodeGen::variable(cg, (*n).arg_type) as *mut Expression;
        }
        if arg.is_null() {
            arg = if i == 0 && matches!((*n).arg_type, JsType::Function) {
                CodeGen::callable(cg)
            } else {
                CodeGen::value(cg, (*n).arg_type, 1)
            };
        }
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(&raw mut args, arg);
        i += 1;
    }
    let call = native(
        t,
        (*n).name,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression;
    if Random::chance(r, Tunable::call(NATIVE_CALL_DECLARE_CHANCE.p())) {
        push(out, CodeGen::declare(cg, call, JsType::Unknown, string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub unsafe fn gen_gc(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 5) {
        0 => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call(
                        t,
                        id(t, string_view::of(c"gc")) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        1 => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call(
                        t,
                        id(t, string_view::of(c"gc")) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[object(
                                t,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                    initializer_list::of(&[prop(
                                        t,
                                        string_view::of(c"type"),
                                        str_(t, string_view::of(c"minor")) as *mut Expression,
                                    ) as *mut Node]),
                                ))
                                .0,
                            ) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
        2 => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        string_view::of(c"SimulateNewspaceFull"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        _ => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call(
                        t,
                        id(t, string_view::of(c"gc")) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[object(
                                t,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                    initializer_list::of(&[prop(
                                        t,
                                        string_view::of(c"execution"),
                                        str_(t, string_view::of(c"async")) as *mut Expression,
                                    ) as *mut Node]),
                                ))
                                .0,
                            ) as *mut Expression]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
    }
    true
}

// --- object model games
// ---------------------------------------------------------

pub static PROTOTYPE_SET_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_set_null_chance() {
    Tunable::construct(
        PROTOTYPE_SET_NULL_CHANCE.p(),
        string_view::of(c"generators.PrototypeSet.null_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the new prototype is null"),
    );
}

pub unsafe fn gen_prototype_set(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    let proto: *mut Expression = if Random::chance(r, Tunable::call(PROTOTYPE_SET_NULL_CHANCE.p())) {
        null(t) as *mut Expression
    } else {
        CodeGen::object_like(cg)
    };
    if Random::coin(r) {
        push(
            out,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, string_view::of(c"Object")) as *mut Expression,
                    string_view::of(c"setPrototypeOf"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[object, proto]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
    } else {
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(t, member(t, object, string_view::of(c"__proto__")) as *mut Expression, proto, AssignOp::Assign)
                    as *mut Expression,
            ),
        );
    }
    true
}

pub static DEFINE_PROPERTY_STRING_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_define_property_string_key_chance() {
    Tunable::construct(
        DEFINE_PROPERTY_STRING_KEY_CHANCE.p(),
        string_view::of(c"generators.DefineProperty.string_key_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the defined key is a property name string rather than a computed key"),
    );
}

pub unsafe fn gen_define_property(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, descriptor = vector::<*mut Node, allocator<*mut Node>>::new());
    if Random::coin(r) {
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        let mut inner = CodeGen::new(nested);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            getter =
                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
                    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement
                ]))
        );
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut descriptor,
            prop(
                t,
                string_view::of(c"get"),
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut getter)).0,
                    false,
                    false,
                ) as *mut Expression,
            ) as *mut Node,
        );
        if Random::coin(r) {
            let p = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                setter = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::stmt(
                        &raw mut inner,
                        assign(
                            t,
                            member(t, this_(t) as *mut Expression, string_view::of(c"x")) as *mut Expression,
                            id(t, p) as *mut Expression,
                            AssignOp::Assign
                        ) as *mut Expression
                    )])
                )
            );
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut descriptor,
                prop(
                    t,
                    string_view::of(c"set"),
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[p]),
                        ))
                        .0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut setter))
                            .0,
                        false,
                        false,
                    ) as *mut Expression,
                ) as *mut Node,
            );
        }
    } else {
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut descriptor,
            prop(t, string_view::of(c"value"), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node,
        );
        if Random::coin(r) {
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut descriptor,
                prop(t, string_view::of(c"writable"), CodeGen::boolean(cg)) as *mut Node,
            );
        }
    }
    if Random::coin(r) {
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut descriptor,
            prop(t, string_view::of(c"configurable"), CodeGen::boolean(cg)) as *mut Node,
        );
    }
    if Random::coin(r) {
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut descriptor,
            prop(t, string_view::of(c"enumerable"), CodeGen::boolean(cg)) as *mut Node,
        );
    }
    let key: *mut Expression = if Random::chance(r, Tunable::call(DEFINE_PROPERTY_STRING_KEY_CHANCE.p())) {
        str_(t, CodeGen::property_name(cg)) as *mut Expression
    } else {
        CodeGen::key(cg)
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            call_method(
                t,
                id(t, string_view::of(c"Object")) as *mut Expression,
                string_view::of(c"defineProperty"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        object,
                        key,
                        ast_builder::object(
                            t,
                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut descriptor)).0,
                        ) as *mut Expression,
                    ]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    true
}

pub unsafe fn gen_value_of_override(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut object = CodeGen::variable(cg, JsType::Object) as *mut Expression;
    if object.is_null() {
        object = CodeGen::variable(cg, JsType::Array) as *mut Expression;
    }
    if object.is_null() {
        object = CodeGen::object_like(cg);
    }
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    let mut inner = CodeGen::new(nested);
    let fn_ = arrow_expr(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        CodeGen::value(&raw mut inner, if Random::coin(r) { JsType::Number } else { JsType::Unknown }, 1),
        false,
    ) as *mut Expression;
    let target: *mut Expression = match Random::index(r, 3) {
        0 => member(t, object, string_view::of(c"valueOf")) as *mut Expression,
        1 => member(t, object, string_view::of(c"toString")) as *mut Expression,
        _ => index(
            t,
            object,
            member(t, id(t, string_view::of(c"Symbol")) as *mut Expression, string_view::of(c"toPrimitive"))
                as *mut Expression,
        ) as *mut Expression,
    };
    push(out, CodeGen::stmt(cg, assign(t, target, fn_, AssignOp::Assign) as *mut Expression));
    // Trigger a conversion.
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                binary(t, if Random::coin(r) { BinaryOp::Add } else { BinaryOp::Mul }, object, CodeGen::number(cg))
                    as *mut Expression,
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
    }
    true
}

pub static ELEMENTS_KIND_MAX_TRANSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_elements_kind_max_transitions() {
    Tunable::construct(
        ELEMENTS_KIND_MAX_TRANSITIONS.p(),
        string_view::of(c"generators.ElementsKind.max_transitions"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most elements-kind transitions applied to the array"),
    );
}

pub unsafe fn gen_elements_kind(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut arr = CodeGen::variable(cg, JsType::Array);
    if arr.is_null() {
        let decl = CodeGen::declare(cg, CodeGen::array_literal(cg, 1), JsType::Array, string_view::of(c"arr"));
        push(out, decl);
        arr = id(
            t,
            (*Node::cast_mut::<Identifier>(
                (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                    &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(ELEMENTS_KIND_MAX_TRANSITIONS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..n {
        let a = id(t, (*arr).name);
        match Random::index(r, 9) {
            0 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            string_view::of(c"push"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[num(t, 1.5) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
            1 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            string_view::of(c"push"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[CodeGen::object_like(cg)]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
            2 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        assign(
                            t,
                            index(
                                t,
                                a as *mut Expression,
                                num(
                                    t,
                                    Random::pick_initializer_list::<f64>(
                                        r,
                                        initializer_list::<f64>::of(&[10.0, 100.0, 1000.0, 100000.0, 4294967294.0]),
                                    ),
                                ) as *mut Expression,
                            ) as *mut Expression,
                            CodeGen::value(cg, JsType::Number, 1),
                            AssignOp::Assign,
                        ) as *mut Expression,
                    ),
                );
            }
            3 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        assign(
                            t,
                            member(t, a as *mut Expression, string_view::of(c"length")) as *mut Expression,
                            CodeGen::integer(cg),
                            AssignOp::Assign,
                        ) as *mut Expression,
                    ),
                );
            }
            4 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                                r,
                                initializer_list::<*const i8>::of(&[
                                    c"pop".as_ptr(),
                                    c"shift".as_ptr(),
                                    c"reverse".as_ptr(),
                                    c"sort".as_ptr(),
                                ]),
                            )),
                            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                        ) as *mut Expression,
                    ),
                );
            }
            5 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        assign(
                            t,
                            index(t, a as *mut Expression, num(t, 0.0) as *mut Expression) as *mut Expression,
                            CodeGen::value(cg, if Random::coin(r) { JsType::String } else { JsType::Number }, 1),
                            AssignOp::Assign,
                        ) as *mut Expression,
                    ),
                );
            }
            6 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        unary(
                            t,
                            UnaryOp::Delete,
                            index(t, a as *mut Expression, CodeGen::integer(cg)) as *mut Expression,
                        ) as *mut Expression,
                    ),
                );
            }
            7 => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            string_view::of(c"unshift"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
            _ => {
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            string_view::of(c"NormalizeElements"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[a as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ),
                );
            }
        }
    }
    true
}

pub unsafe fn gen_freeze_seal(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    push(
        out,
        CodeGen::stmt(
            cg,
            call_method(
                t,
                id(t, string_view::of(c"Object")) as *mut Expression,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"freeze".as_ptr(),
                        c"seal".as_ptr(),
                        c"preventExtensions".as_ptr(),
                    ]),
                )),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[object]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    true
}

pub static PROXY_DECL_MAX_TRAPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_max_traps() {
    Tunable::construct(
        PROXY_DECL_MAX_TRAPS.p(),
        string_view::of(c"generators.ProxyDecl.max_traps"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most traps in the proxy handler"),
    );
}

pub static PROXY_DECL_TRAP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_trap_max_statements() {
    Tunable::construct(
        PROXY_DECL_TRAP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ProxyDecl.trap_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in a trap body before its return"),
    );
}

pub unsafe fn gen_proxy_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let target = CodeGen::object_like(cg);
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, handler = vector::<*mut Node, allocator<*mut Node>>::new());
    let n: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROXY_DECL_MAX_TRAPS.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let trap = Random::pick_initializer_list::<*const i8>(
            r,
            initializer_list::<*const i8>::of(&[
                c"get".as_ptr(),
                c"set".as_ptr(),
                c"has".as_ptr(),
                c"deleteProperty".as_ptr(),
                c"ownKeys".as_ptr(),
                c"getOwnPropertyDescriptor".as_ptr(),
                c"apply".as_ptr(),
                c"construct".as_ptr(),
                c"getPrototypeOf".as_ptr(),
                c"defineProperty".as_ptr(),
            ]),
        );
        let p1 = Builder::fresh_name((*ctx).builder, string_view::of(c"t"));
        let p2 = Builder::fresh_name((*ctx).builder, string_view::of(c"k"));
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        GenContext::declare(nested, p1, JsType::Object, false);
        GenContext::declare(nested, p2, JsType::Unknown, false);
        let mut inner = CodeGen::new(nested);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = CodeGen::body(
                &raw mut inner,
                nested,
                Random::small_count(r, Tunable::as_int(PROXY_DECL_TRAP_MAX_STATEMENTS.p()), 0.5)
            )
        );
        let trap_name = string_view::from_s(trap);
        let result: *mut Expression = if eq(trap_name, string_view::of(c"set"))
            || eq(trap_name, string_view::of(c"has"))
            || eq(trap_name, string_view::of(c"deleteProperty"))
            || eq(trap_name, string_view::of(c"defineProperty"))
        {
            bool_(t, true) as *mut Expression
        } else if eq(trap_name, string_view::of(c"ownKeys")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")) as *mut Expression,
                string_view::of(c"ownKeys"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, p1) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        } else if eq(trap_name, string_view::of(c"getOwnPropertyDescriptor")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")) as *mut Expression,
                string_view::of(c"getOwnPropertyDescriptor"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, p1) as *mut Expression, id(t, p2) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        } else if eq(trap_name, string_view::of(c"getPrototypeOf")) {
            call_method(
                t,
                id(t, string_view::of(c"Reflect")) as *mut Expression,
                string_view::of(c"getPrototypeOf"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, p1) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        } else if eq(trap_name, string_view::of(c"get")) {
            {
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                if Random::coin(r) {
                    call_method(t, id(t, string_view::of(c"Reflect")) as *mut Expression, string_view::of(c"get"), {
                        *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[id(t, p1) as *mut Expression, id(t, p2) as *mut Expression]),
                        );
                        t_2.live()
                    }) as *mut Expression
                } else {
                    CodeGen::value(&raw mut inner, JsType::Unknown, 1)
                }
            }
        } else {
            CodeGen::value(&raw mut inner, JsType::Unknown, 1)
        };
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, return_(t, result) as *mut Statement);
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut handler,
            method(
                t,
                string_view::from_s(trap),
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[p1, p2]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                    false,
                    false,
                ),
            ) as *mut Node,
        );
    }
    push(
        out,
        CodeGen::declare(
            cg,
            make(
                t,
                id(t, string_view::of(c"Proxy")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        target,
                        object(
                            t,
                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut handler)).0,
                        ) as *mut Expression,
                    ]),
                ))
                .0,
            ) as *mut Expression,
            JsType::Object,
            string_view::of(c"proxy"),
        ),
    );
    true
}

pub static WITH_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_with_max_statements() {
    Tunable::construct(
        WITH_MAX_STATEMENTS.p(),
        string_view::of(c"generators.With.max_statements"),
        2.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the with body"),
    );
}

pub unsafe fn gen_with(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let w = Tree::make::<WithStatement>(t, -1, -1);
    (*w).object = CodeGen::object_like(cg);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = inner_body(ctx, cg, false, false, Tunable::as_int(WITH_MAX_STATEMENTS.p()))
    );
    (*w).body = block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
        as *mut Statement;
    push(out, w as *mut Statement);
    true
}

pub static SHAPE_CHANGE_MAX_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_changes() {
    Tunable::construct(
        SHAPE_CHANGE_MAX_CHANGES.p(),
        string_view::of(c"generators.ShapeChange.max_changes"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most property additions/deletions on the object"),
    );
}

pub static SHAPE_CHANGE_ADD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_add_chance() {
    Tunable::construct(
        SHAPE_CHANGE_ADD_CHANCE.p(),
        string_view::of(c"generators.ShapeChange.add_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a change stores a property rather than deleting one"),
    );
}

pub static SHAPE_CHANGE_HOMOMORPHIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_homomorphic_chance() {
    Tunable::construct(
        SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p(),
        string_view::of(c"generators.ShapeChange.homomorphic_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of building an offset-shifted object family and an optimized consumer function"),
    );
}

pub static SHAPE_CHANGE_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_min_objects() {
    Tunable::construct(
        SHAPE_CHANGE_MIN_OBJECTS.p(),
        string_view::of(c"generators.ShapeChange.min_objects"),
        5.0,
        2.0,
        16.0,
        string_view::of(c"fewest objects in the offset-shifted object family"),
    );
}

pub static SHAPE_CHANGE_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_objects() {
    Tunable::construct(
        SHAPE_CHANGE_MAX_OBJECTS.p(),
        string_view::of(c"generators.ShapeChange.max_objects"),
        8.0,
        2.0,
        16.0,
        string_view::of(c"most objects in the offset-shifted object family"),
    );
}

pub static SHAPE_CHANGE_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_warmup_objects() {
    Tunable::construct(
        SHAPE_CHANGE_WARMUP_OBJECTS.p(),
        string_view::of(c"generators.ShapeChange.warmup_objects"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"number of objects passed to the consumer function before the optimization request"),
    );
}

pub static SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_consumer_max_statements() {
    Tunable::construct(
        SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ShapeChange.consumer_max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in the consumer function of the object family"),
    );
}

pub static SHAPE_CHANGE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_turbofan_chance() {
    Tunable::construct(SHAPE_CHANGE_TURBOFAN_CHANCE.p(), string_view::of(c"generators.ShapeChange.turbofan_chance"), 0.6, 0.0, 1.0, string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the consumer function"));
}

pub static SHAPE_CHANGE_PROTO_SEQ_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_chance() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_CHANCE.p(),
        string_view::of(c"generators.ShapeChange.proto_seq_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a sequential prototype property assignment pattern followed by new"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_existing_ctor_chance() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p(),
        string_view::of(c"generators.ShapeChange.proto_seq_existing_ctor_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the prototype assignment sequence uses a visible function or class"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_min_props() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p(),
        string_view::of(c"generators.ShapeChange.proto_seq_min_props"),
        2.0,
        2.0,
        16.0,
        string_view::of(c"fewest properties assigned to the prototype in sequence"),
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_max_props() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p(),
        string_view::of(c"generators.ShapeChange.proto_seq_max_props"),
        8.0,
        2.0,
        32.0,
        string_view::of(c"most properties assigned to the prototype in sequence"),
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_chance() {
    Tunable::construct(
        SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p(),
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
    Tunable::construct(
        SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p(),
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
    Tunable::construct(SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p(), string_view::of(c"generators.ShapeChange.shared_prefix_rename_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the last sibling adds another name instead of the same name with a value of another representation"));
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_consumer_chance() {
    Tunable::construct(
        SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p(),
        string_view::of(c"generators.ShapeChange.shared_prefix_consumer_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of a function that loads the last field of each sibling and is then optimized"),
    );
}

/// A value for a field in the representation `rep`: 0 is a small integer, 1
/// a double, 2 a heap object and 3 a string.
pub unsafe fn field_value(ctx: *mut GenContext, cg: *mut CodeGen, rep: i32) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match rep {
        0 => num(t, Random::range(r, -5, 100) as f64) as *mut Expression,
        1 => num(t, Random::range(r, -100, 100) as f64 + 0.5) as *mut Expression,
        2 => {
            if Random::coin(r) {
                CodeGen::object_literal(cg, 1)
            } else {
                CodeGen::array_literal(cg, 1)
            }
        }
        _ => CodeGen::string(cg),
    }
}

/// Fuzzilli's ObjectHierarchyGenerator (CodeGenerators.swift:3519). Four
/// objects get the property sequences (a), (a, b), (a, b, c) and (a, b, c')
/// or (a, b, d). Thus the last sibling changes the representation of the last
/// field (smi, double, object, string), or adds another name. Their maps
/// make a transition tree with a shared prefix.
pub unsafe fn shared_prefix_family(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    while vector::<string_view, allocator<string_view>>::size(&raw const names) < 4 {
        let mut name = CodeGen::property_name(cg);
        if eq(name, string_view::of(c"__proto__"))
            || !is_identifier_name(name)
            || !eq_wrap_iter::<string_view>(
                find_wrap_iter_3::<*mut string_view, string_view>(
                    vector::<string_view, allocator<string_view>>::begin_mut(&raw mut names),
                    vector::<string_view, allocator<string_view>>::end_mut(&raw mut names),
                    &raw const name,
                ),
                vector::<string_view, allocator<string_view>>::end_mut(&raw mut names),
            )
        {
            name = Builder::fresh_name((*ctx).builder, string_view::of(c"p"));
        }
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut names, name);
    }
    // The shared values of the prefix: generated once, used by all siblings.
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        prefix_values = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for _ in 0..2i32 {
        let mut value = CodeGen::value(cg, JsType::Unknown, 1);
        if !(*value).base.is::<{ Identifier::KIND as u8 }>() && !(*value).base.is::<{ NumericLiteral::KIND as u8 }>() {
            push(out, CodeGen::declare(cg, value, Builder::guess_type(value), string_view::of(c"v")));
            value = id(t, last_declared(ctx)) as *mut Expression;
        }
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(&raw mut prefix_values, value);
    }
    let rep = Random::index(r, 4) as i32;
    let mut other_rep = Random::index(r, 3) as i32;
    if other_rep >= rep {
        other_rep = other_rep.wrapping_add(1);
    }
    let rename = Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p()));
    let literals = Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p()));
    rt::scoped!(vector<string_view, allocator<string_view>>, objects = vector::<string_view, allocator<string_view>>::new());
    for i in 0..4i32 {
        // Sibling i has i + 1 fields, except the last one, which has 3.
        let fields: i32 = if i < 3 { i + 1 } else { 3 };
        rt::scoped!(VectorStringViewExpression, props = VectorStringViewExpression::new());
        for k in 0..fields {
            let mut name = *vector::<string_view, allocator<string_view>>::index_mut(&raw mut names, k as usize);
            let mut value: *mut Expression = if k < 2 {
                if (**vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                    &raw mut prefix_values,
                    k as usize,
                ))
                .base
                .is::<{ Identifier::KIND as u8 }>()
                {
                    id(
                        t,
                        (*Node::cast_mut::<Identifier>(
                            *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                                &raw mut prefix_values,
                                k as usize,
                            ) as *mut Node,
                        ))
                        .name,
                    ) as *mut Expression
                } else {
                    num(
                        t,
                        (*Node::cast_mut::<NumericLiteral>(
                            *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                                &raw mut prefix_values,
                                k as usize,
                            ) as *mut Node,
                        ))
                        .value,
                    ) as *mut Expression
                }
            } else if i < 3 {
                field_value(ctx, cg, rep)
            } else if rename {
                name = *vector::<string_view, allocator<string_view>>::index_mut(&raw mut names, 3);
                field_value(ctx, cg, rep)
            } else {
                field_value(ctx, cg, other_rep)
            };
            VectorStringViewExpression::emplace_back::<
                string_view,
                *mut Expression,
                *mut string_view,
                *mut *mut Expression,
            >(&raw mut props, name, value);
        }
        let obj = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        if literals {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                nodes = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            let mut begin = VectorStringViewExpression::begin_mut(&raw mut props);
            let end = VectorStringViewExpression::end_mut(&raw mut props);
            while !eq_wrap_iter::<pair<string_view, *mut Expression>>(begin, end) {
                let parts = begin.deref() as *const pair<string_view, *mut Expression>;
                let mut name = &raw const (*parts).first;
                let mut value = &raw const (*parts).second;
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut nodes,
                    prop(t, *name, *value) as *mut Node,
                );
                __wrap_iter::<*mut pair<string_view, *mut Expression>>::inc(&raw mut begin);
            }
            push(
                out,
                const_(
                    t,
                    obj,
                    object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut nodes)).0)
                        as *mut Expression,
                ) as *mut Statement,
            );
        } else {
            push(
                out,
                const_(
                    t,
                    obj,
                    object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0) as *mut Expression,
                ) as *mut Statement,
            );
            let mut begin = VectorStringViewExpression::begin_mut(&raw mut props);
            let end = VectorStringViewExpression::end_mut(&raw mut props);
            while !eq_wrap_iter::<pair<string_view, *mut Expression>>(begin, end) {
                let parts = begin.deref() as *const pair<string_view, *mut Expression>;
                let mut name = &raw const (*parts).first;
                let mut value = &raw const (*parts).second;
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        assign(
                            t,
                            member(t, id(t, obj) as *mut Expression, *name) as *mut Expression,
                            *value,
                            AssignOp::Assign,
                        ) as *mut Expression,
                    ),
                );
                __wrap_iter::<*mut pair<string_view, *mut Expression>>::inc(&raw mut begin);
            }
        }
        GenContext::declare(ctx, obj, JsType::Object, true);
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut objects, obj);
    }
    if !Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p())) {
        return;
    }
    // A load of the last field that sees all siblings, then optimized.
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    let param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
    push(
        out,
        function_decl(
            t,
            fn_name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[param]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[return_(
                    t,
                    member(
                        t,
                        id(t, param) as *mut Expression,
                        *vector::<string_view, allocator<string_view>>::index_mut(
                            &raw mut names,
                            if rename { 3i32 } else { 2i32 } as usize,
                        ),
                    ) as *mut Expression,
                ) as *mut Statement]),
            ))
            .0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, fn_name, JsType::Function, false);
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
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        all = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for obj in rt::values(
        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut objects).__i,
        vector::<string_view, allocator<string_view>>::end_mut(&raw mut objects).__i,
    ) {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
            &raw mut all,
            id(t, obj) as *mut Expression,
        );
    }
    let elem = Builder::fresh_name((*ctx).builder, string_view::of(c"x"));
    push(
        out,
        for_of(
            t,
            VariableKind::Const,
            elem,
            array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const all)).0)
                as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::stmt(
                        cg,
                        call(
                            t,
                            id(t, fn_name) as *mut Expression,
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, elem) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    )]),
                ))
                .0,
            ) as *mut Statement,
            false,
        ) as *mut Statement,
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                if Random::chance(r, Tunable::call(SHAPE_CHANGE_TURBOFAN_CHANCE.p())) {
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
    push(
        out,
        CodeGen::declare(
            cg,
            call(
                t,
                id(t, fn_name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        id(t, *Random::pick_mut::<string_view>(r, &raw mut objects)) as *mut Expression
                    ]),
                ))
                .0,
            ) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"v"),
        ),
    );
}

pub unsafe fn gen_shape_change(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p())) {
        shared_prefix_family(ctx, cg, out);
        return true;
    }
    let safe_prop = move || -> string_view {
        let mut name = CodeGen::property_name(cg);
        if eq(name, string_view::of(c"__proto__")) || !is_identifier_name(name) { string_view::of(c"x") } else { name }
    };
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p())) {
        // Several objects share one property at different offsets. A consumer
        // function warms up on a subset, optimizes, and then runs on all objects.
        let common: string_view = safe_prop();
        let min_objs = Tunable::as_int(SHAPE_CHANGE_MIN_OBJECTS.p());
        let max_objs = min_objs.max(Tunable::as_int(SHAPE_CHANGE_MAX_OBJECTS.p()));
        let total = Random::range(r, min_objs as isize, max_objs as isize) as i32;
        let warmup_count = Tunable::as_int(SHAPE_CHANGE_WARMUP_OBJECTS.p()).max(1).min(total.wrapping_sub(1));
        rt::scoped!(vector<string_view, allocator<string_view>>, objs = vector::<string_view, allocator<string_view>>::new());
        vector::<string_view, allocator<string_view>>::reserve(&raw mut objs, total as usize);
        for _ in 0..total {
            let prefix = Builder::fresh_name((*ctx).builder, string_view::of(c"p"));
            let obj = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
            push(
                out,
                let_(
                    t,
                    obj,
                    ast_builder::object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[
                                prop(t, prefix, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node
                            ]),
                        ))
                        .0,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
            GenContext::declare(ctx, obj, JsType::Object, false);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(t, id(t, obj) as *mut Expression, common) as *mut Expression,
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
            let suffix = Builder::fresh_name((*ctx).builder, string_view::of(c"q"));
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(t, id(t, obj) as *mut Expression, suffix) as *mut Expression,
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut objs, obj);
        }
        let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
        let param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
        GenContext::declare(f_ctx, param, JsType::Object, false);
        let mut f_cg = CodeGen::new(f_ctx);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            CodeGen::declare(
                &raw mut f_cg,
                member(t, id(t, param) as *mut Expression, common) as *mut Expression,
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            extra = CodeGen::body(
                &raw mut f_cg,
                f_ctx,
                Random::small_count(r, Tunable::as_int(SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut body),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(extra),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(extra),
        );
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
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            warmup_elems = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            all_elems = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        for i in 0..total {
            if i < warmup_count {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut warmup_elems,
                    id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut objs, i as usize))
                        as *mut Expression,
                );
            }
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut all_elems,
                id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut objs, i as usize))
                    as *mut Expression,
            );
        }
        let elem1 = Builder::fresh_name((*ctx).builder, string_view::of(c"x"));
        push(
            out,
            for_of(
                t,
                VariableKind::Const,
                elem1,
                array(
                    t,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                        &raw mut warmup_elems,
                    ))
                    .0,
                ) as *mut Expression,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::stmt(
                            cg,
                            call(
                                t,
                                id(t, fn_name) as *mut Expression,
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[id(t, elem1) as *mut Expression]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        )]),
                    ))
                    .0,
                ) as *mut Statement,
                false,
            ) as *mut Statement,
        );
        let tier: *const i8 = if Random::chance(r, Tunable::call(SHAPE_CHANGE_TURBOFAN_CHANCE.p())) {
            c"OptimizeFunctionOnNextCall".as_ptr()
        } else {
            c"OptimizeMaglevOnNextCall".as_ptr()
        };
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::from_s(tier),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, fn_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
        let elem2 = Builder::fresh_name((*ctx).builder, string_view::of(c"x"));
        push(
            out,
            for_of(
                t,
                VariableKind::Const,
                elem2,
                array(
                    t,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                        &raw mut all_elems,
                    ))
                    .0,
                ) as *mut Expression,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::stmt(
                            cg,
                            call(
                                t,
                                id(t, fn_name) as *mut Expression,
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[id(t, elem2) as *mut Expression]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        )]),
                    ))
                    .0,
                ) as *mut Statement,
                false,
            ) as *mut Statement,
        );
        return true;
    }
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_PROTO_SEQ_CHANCE.p())) {
        // Fuzzilli's ProtoAssignSeqOptFuzzer template. A sequence of stores on
        // C.prototype followed by new C(...) exercises set_prototype_properties.
        let mut ctor: *mut Identifier = std::ptr::null_mut::<Identifier>();
        if Random::chance(r, Tunable::call(SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p())) {
            ctor = CodeGen::variable(cg, if Random::coin(r) { JsType::Class } else { JsType::Function });
        }
        let ctor_name: string_view;
        if !ctor.is_null() {
            ctor_name = (*ctor).name;
        } else {
            ctor_name = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
            let param = Builder::fresh_name((*ctx).builder, string_view::of(c"a"));
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                cbody = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[expr_stmt(
                        t,
                        assign(
                            t,
                            member(t, this_(t) as *mut Expression, safe_prop()) as *mut Expression,
                            id(t, param) as *mut Expression,
                            AssignOp::Assign
                        ) as *mut Expression
                    ) as *mut Statement])
                )
            );
            push(
                out,
                function_decl(
                    t,
                    ctor_name,
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[param]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut cbody)).0,
                    false,
                    false,
                ) as *mut Statement,
            );
            GenContext::declare(ctx, ctor_name, JsType::Class, false);
        }
        let min_props = Tunable::as_int(SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p());
        let max_props = min_props.max(Tunable::as_int(SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p()));
        let count = Random::range(r, min_props as isize, max_props as isize) as i32;
        for _ in 0..count {
            let proto =
                member(t, id(t, ctor_name) as *mut Expression, string_view::of(c"prototype")) as *mut Expression;
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(t, proto, safe_prop()) as *mut Expression,
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                make(t, id(t, ctor_name) as *mut Expression, {
                    CodeGen::arguments_i32(t_2.p(), cg, 0, 2);
                    t_2.live()
                }) as *mut Expression,
                JsType::Object,
                string_view::of(c"o"),
                1.0,
            );
        }
        return true;
    }
    let mut object = CodeGen::variable(cg, JsType::Object);
    if object.is_null() {
        let decl = CodeGen::declare(cg, CodeGen::object_literal(cg, 1), JsType::Object, string_view::of(c"obj"));
        push(out, decl);
        object = id(
            t,
            (*Node::cast_mut::<Identifier>(
                (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                    &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(SHAPE_CHANGE_MAX_CHANGES.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = id(t, (*object).name);
        if Random::chance(r, Tunable::call(SHAPE_CHANGE_ADD_CHANCE.p())) {
            let mut name = CodeGen::property_name(cg);
            if eq(name, string_view::of(c"__proto__")) {
                name = string_view::of(c"x");
            }
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        CodeGen::property_with_name(cg, o as *mut Expression, name),
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        } else {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    unary(t, UnaryOp::Delete, CodeGen::property(cg, o as *mut Expression)) as *mut Expression,
                ),
            );
        }
    }
    true
}

pub static ITERATION_ARRAY_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iteration_array_type_chance() {
    Tunable::construct(
        ITERATION_ARRAY_TYPE_CHANCE.p(),
        string_view::of(c"generators.Iteration.array_type_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that the result variable is declared as an array rather than an object"),
    );
}

pub unsafe fn gen_iteration(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let source = CodeGen::object_like(cg);
    let v: *mut Expression = match Random::index(r, 4) {
        0 => call_method(
            t,
            id(t, string_view::of(c"Array")) as *mut Expression,
            string_view::of(c"from"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[source]),
            ))
            .0,
        ) as *mut Expression,
        1 => array(
            t,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[spread(t, source) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression,
        2 => object(
            t,
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                &raw mut (*spread(t, source)).base.base,
            ])))
            .0,
        ) as *mut Expression,
        _ => call_method(
            t,
            id(t, string_view::of(c"Object")) as *mut Expression,
            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"keys".as_ptr(),
                    c"values".as_ptr(),
                    c"entries".as_ptr(),
                    c"getOwnPropertyNames".as_ptr(),
                ]),
            )),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[source]),
            ))
            .0,
        ) as *mut Expression,
    };
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            if Random::chance(r, Tunable::call(ITERATION_ARRAY_TYPE_CHANCE.p())) {
                JsType::Array
            } else {
                JsType::Object
            },
            string_view::of(c"arr"),
        ),
    );
    true
}

// --- discovered APIs and builtin plumbing
// -----------------------------------------

/// "Intl.NumberFormat" -> Intl.NumberFormat (a member chain on identifiers).
pub unsafe fn path_expression(t: *mut Tree, path: string_view) -> *mut Expression {
    let mut dot = path.find_i8(b'.' as i8, 0);
    let mut e = id(t, path.substr_i8(0, dot)) as *mut Expression;
    while dot != usize::MAX {
        let next = path.find_i8(b'.' as i8, dot + 1);
        let part = path
            .substr_i8(dot + 1, if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) });
        e = if is_identifier_name(part) {
            member(t, e, part) as *mut Expression
        } else {
            index(t, e, str_(t, part) as *mut Expression) as *mut Expression
        };
        dot = next;
    }
    e
}

pub unsafe fn member_of(t: *mut Tree, object: *mut Expression, name: string_view) -> *mut Expression {
    if is_identifier_name(name) {
        return member(t, object, name) as *mut Expression;
    }
    index(t, object, str_(t, name) as *mut Expression) as *mut Expression
}

pub static DISCOVERED_API_STATIC_NEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_static_new_chance() {
    Tunable::construct(DISCOVERED_API_STATIC_NEW_CHANCE.p(), string_view::of(c"generators.DiscoveredApi.static_new_chance"), 0.9, 0.0, 1.0, string_view::of(c"probability that a static which the target also reported as a constructor (Intl.Locale, Temporal.PlainDate) is called with new"));
}

/// Arguments for a discovered callable: typed if the model knows its
/// signature (Environment::discovered_signature), else 0 to `arity` values.
pub unsafe fn discovered_arguments(
    ret: *mut vector<*mut Expression, allocator<*mut Expression>>,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    path: string_view,
    member: string_view,
    prototype: bool,
    arity: i32,
) {
    let f = Environment::discovered_signature((*ctx).env, path, member, prototype);
    if !f.is_null() {
        CodeGen::arguments(ret, cg, f);
        return;
    }
    CodeGen::arguments_i32(ret, cg, 0, arity);
}

/// The type of `new Path(...)` in the model, or `fallback`.
pub unsafe fn discovered_instance_type(ctx: *mut GenContext, path: string_view, fallback: JsType) -> JsType {
    let g = Environment::global((*ctx).env, path);
    if !g.is_null() && (*g).constructible { (*g).instance_type } else { fallback }
}

/// A call of the static `m` of `api`. A static that is a constructor of its
/// own gets `new`. `*type` receives the result type that the model knows.
pub unsafe fn discovered_static_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    api: *const DiscoveredApi,
    m: *const DiscoveredMember,
    type_: *mut JsType,
) -> *mut Expression {
    let t = self::t(ctx);
    let callee = member_of(t, path_expression(t, (*api).path), (*m).name);
    if (*m).constructor && Random::chance(GenContext::rng(ctx), Tunable::call(DISCOVERED_API_STATIC_NEW_CHANCE.p())) {
        let mut path = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            add_str_string(
                t_4.p(),
                {
                    *t_2.p() = string::with_t((*api).path, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                c".".as_ptr(),
            );
            add(&raw mut path, t_4.live(), {
                *t_3.p() = string::with_t((*m).name, rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        let _path = rt::guard(&raw mut path);
        if !type_.is_null() {
            *type_ = discovered_instance_type(ctx, string::to_string_view(&raw const path), JsType::Object);
        }
        return {
            rt::temp!(t_4, vector<*mut Expression, allocator<*mut Expression>>);
            discovered_arguments(
                t_4.p(),
                ctx,
                cg,
                string::to_string_view(&raw const path),
                string_view::new(),
                false,
                (*m).arity,
            );
            make(t, callee, t_4.live()) as *mut Expression
        };
    }
    let f = Environment::discovered_signature((*ctx).env, (*api).path, (*m).name, false);
    if !type_.is_null() {
        *type_ = if !f.is_null() { (*f).result } else { JsType::Unknown };
    }
    {
        rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
        if !f.is_null() {
            CodeGen::arguments(t_2.p(), cg, f);
        } else {
            CodeGen::arguments_i32(t_2.p(), cg, 0, (*m).arity);
        }
        call(t, callee, t_2.live()) as *mut Expression
    }
}

/// A value produced by something the target reported about itself: an
/// instance of a discovered class, or the result of a discovered function or
/// namespace static. nullptr if nothing was discovered. Such values are the
/// embedder's own object kinds (API objects, interceptors, access-checked
/// objects, ...), which plain generation never produces. `*source` receives
/// the API the value came from.
pub unsafe fn discovered_value(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    source: *mut *const DiscoveredApi,
) -> *mut Expression {
    let apis = Environment::discovered((*ctx).env);
    if vector::<DiscoveredApi, allocator<DiscoveredApi>>::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Draw by surface: a namespace counts once per static it offers, a
    // function or constructor once, so every producer the target reported
    // is equally likely regardless of how the embedder grouped them.
    let mut total: usize = 0;
    for a in rt::each(
        vector::<DiscoveredApi, allocator<DiscoveredApi>>::begin(apis).__i,
        vector::<DiscoveredApi, allocator<DiscoveredApi>>::end(apis).__i,
    ) {
        total = total.wrapping_add(if matches!((*a).kind, DiscoveredApiKind::Namespace) {
            vector::<DiscoveredMember, allocator<DiscoveredMember>>::size(&raw const (*a).statics)
        } else {
            1
        });
    }
    if total == 0 {
        return std::ptr::null_mut::<Expression>();
    }
    let mut pick = Random::index(r, total);
    let mut found: *const DiscoveredApi = std::ptr::null::<DiscoveredApi>();
    for a in rt::each(
        vector::<DiscoveredApi, allocator<DiscoveredApi>>::begin(apis).__i,
        vector::<DiscoveredApi, allocator<DiscoveredApi>>::end(apis).__i,
    ) {
        let weight: usize = if matches!((*a).kind, DiscoveredApiKind::Namespace) {
            vector::<DiscoveredMember, allocator<DiscoveredMember>>::size(&raw const (*a).statics)
        } else {
            1
        };
        if pick < weight {
            found = a;
            break;
        }
        pick = pick.wrapping_sub(weight);
    }
    if found.is_null() {
        // not reachable: the weights sum to `total`
        return std::ptr::null_mut::<Expression>();
    }
    let api = found;
    if !source.is_null() {
        *source = api;
    }
    match (*api).kind {
        DiscoveredApiKind::Constructor => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            make(t, path_expression(t, (*api).path), {
                discovered_arguments(t_2.p(), ctx, cg, (*api).path, string_view::new(), false, (*api).arity);
                t_2.live()
            }) as *mut Expression
        }
        DiscoveredApiKind::Function => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            call(t, path_expression(t, (*api).path), {
                discovered_arguments(t_2.p(), ctx, cg, (*api).path, string_view::new(), false, (*api).arity);
                t_2.live()
            }) as *mut Expression
        }
        DiscoveredApiKind::Namespace => {
            if vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics) {
                return std::ptr::null_mut::<Expression>();
            }
            let m = Random::pick::<DiscoveredMember>(r, &raw const (*api).statics);
            discovered_static_call(ctx, cg, api, m, std::ptr::null_mut::<JsType>())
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    value: *mut Expression,
    preferred: *const DiscoveredApi,
) -> *mut Expression {
    let apis = Environment::discovered((*ctx).env);
    if vector::<DiscoveredApi, allocator<DiscoveredApi>>::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    for attempt in 0..8i32 {
        let api: *const DiscoveredApi = if !preferred.is_null() && attempt < 4 {
            preferred
        } else {
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::index(
                apis,
                Random::index(r, vector::<DiscoveredApi, allocator<DiscoveredApi>>::size(apis)),
            )
        };
        let mut callee: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut arity: i32 = 0;
        if matches!((*api).kind, DiscoveredApiKind::Function)
            && (vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics)
                || Random::coin(r))
        {
            callee = path_expression(t, (*api).path);
            arity = (*api).arity;
        } else if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics) {
            let m = Random::pick::<DiscoveredMember>(r, &raw const (*api).statics);
            callee = member_of(t, path_expression(t, (*api).path), (*m).name);
            arity = (*m).arity;
        }
        if callee.is_null() || arity < 1 {
            continue;
        }
        rt::object!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = CodeGen::arguments_i32(cg, 0, arity - 1)
        );
        vector::<*mut Expression, allocator<*mut Expression>>::insert_copy(
            args,
            __wrap_iter::<*const *mut Expression>::from_ptr(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args),
            ),
            &raw const value,
        );
        return call(t, callee, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0)
            as *mut Expression;
    }
    std::ptr::null_mut::<Expression>()
}

/// Signatures are unknown, so most calls are guarded; the unguarded
/// minority keeps exceptions (and their handlers) in the picture.
pub static DISCOVERED_API_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_guard_chance() {
    Tunable::construct(
        DISCOVERED_API_GUARD_CHANCE.p(),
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
    Tunable::construct(
        DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p(),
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
    Tunable::construct(
        DISCOVERED_API_METHOD_CHANCE.p(),
        string_view::of(c"generators.DiscoveredApi.method_chance"),
        0.85,
        0.0,
        1.0,
        string_view::of(c"probability of calling a prototype method on the new instance rather than loading a getter"),
    );
}

pub static DISCOVERED_API_FUNCTION_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_function_static_chance() {
    Tunable::construct(
        DISCOVERED_API_FUNCTION_STATIC_CHANCE.p(),
        string_view::of(c"generators.DiscoveredApi.function_static_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of calling a static of a discovered function instead of the function itself"),
    );
}

pub static DISCOVERED_API_NAMESPACE_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_namespace_static_chance() {
    Tunable::construct(
        DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let apis = Environment::discovered((*ctx).env);
    if vector::<DiscoveredApi, allocator<DiscoveredApi>>::empty(apis) {
        return false;
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let api = vector::<DiscoveredApi, allocator<DiscoveredApi>>::index(
        apis,
        Random::index(r, vector::<DiscoveredApi, allocator<DiscoveredApi>>::size(apis)),
    );
    let call_static = move |m: *const DiscoveredMember| {
        let mut type_ = JsType::Unknown;
        let call = discovered_static_call(ctx, cg, api, m, &raw mut type_);
        CodeGen::declare_maybe_guarded(
            cg,
            out,
            call,
            type_,
            string_view::of(c"r"),
            Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
        );
    };
    match (*api).kind {
        DiscoveredApiKind::Constructor => {
            let model = Environment::global((*ctx).env, (*api).path);
            let no_new = !model.is_null() && !(*model).constructible;
            if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics)
                && (no_new || Random::chance(r, Tunable::call(DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p())))
            {
                // `new` throws for some constructors that the model knows (BigInt,
                // Symbol, Iterator): call a static of them instead.
                call_static(Random::pick::<DiscoveredMember>(r, &raw const (*api).statics));
                return true;
            }
            let value: *mut Expression = {
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                make(t, path_expression(t, (*api).path), {
                    discovered_arguments(t_2.p(), ctx, cg, (*api).path, string_view::new(), false, (*api).arity);
                    t_2.live()
                }) as *mut Expression
            };
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                value,
                discovered_instance_type(ctx, (*api).path, JsType::Object),
                string_view::of(c"o"),
                Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
            );
            let name = last_declared(ctx);
            if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).methods)
                && Random::chance(r, Tunable::call(DISCOVERED_API_METHOD_CHANCE.p()))
            {
                let m = Random::pick::<DiscoveredMember>(r, &raw const (*api).methods);
                let f = Environment::discovered_signature((*ctx).env, (*api).path, (*m).name, true);
                {
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    CodeGen::declare_maybe_guarded(
                        cg,
                        out,
                        ast_builder::call(t, member_of(t, id(t, name) as *mut Expression, (*m).name), {
                            if !f.is_null() {
                                CodeGen::arguments(t_2.p(), cg, f);
                            } else {
                                CodeGen::arguments_i32(t_2.p(), cg, 0, (*m).arity);
                            }
                            t_2.live()
                        }) as *mut Expression,
                        if !f.is_null() { (*f).result } else { JsType::Unknown },
                        string_view::of(c"r"),
                        Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                    );
                }
            } else if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).getters) {
                CodeGen::declare_maybe_guarded(
                    cg,
                    out,
                    member_of(
                        t,
                        id(t, name) as *mut Expression,
                        (*Random::pick::<DiscoveredMember>(r, &raw const (*api).getters)).name,
                    ),
                    JsType::Unknown,
                    string_view::of(c"r"),
                    Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                );
            }
            true
        }
        DiscoveredApiKind::Function => {
            if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics)
                && Random::chance(r, Tunable::call(DISCOVERED_API_FUNCTION_STATIC_CHANCE.p()))
            {
                call_static(Random::pick::<DiscoveredMember>(r, &raw const (*api).statics));
                return true;
            }
            let f = Environment::discovered_signature((*ctx).env, (*api).path, string_view::new(), false);
            {
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                CodeGen::declare_maybe_guarded(
                    cg,
                    out,
                    ast_builder::call(t, path_expression(t, (*api).path), {
                        if !f.is_null() {
                            CodeGen::arguments(t_2.p(), cg, f);
                        } else {
                            CodeGen::arguments_i32(t_2.p(), cg, 0, (*api).arity);
                        }
                        t_2.live()
                    }) as *mut Expression,
                    if !f.is_null() { (*f).result } else { JsType::Unknown },
                    string_view::of(c"r"),
                    Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                );
            }
            true
        }
        DiscoveredApiKind::Namespace => {
            if !vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).statics)
                && (vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).getters)
                    || Random::chance(r, Tunable::call(DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p())))
            {
                call_static(Random::pick::<DiscoveredMember>(r, &raw const (*api).statics));
                return true;
            }
            if vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const (*api).getters) {
                return false;
            }
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                member_of(
                    t,
                    path_expression(t, (*api).path),
                    (*Random::pick::<DiscoveredMember>(r, &raw const (*api).getters)).name,
                ),
                JsType::Unknown,
                string_view::of(c"r"),
                Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
            );
            true
        }
    }
}

pub static PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_object_receiver_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p(),
        string_view::of(c"generators.PrototypeMethodCall.object_receiver_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the foreign receiver is an object-like value rather than any value"),
    );
}

pub static PROTOTYPE_METHOD_CALL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_call_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_CALL_CHANCE.p(),
        string_view::of(c"generators.PrototypeMethodCall.call_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability of invoking the method with .call rather than .apply"),
    );
}

pub static PROTOTYPE_METHOD_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_guard_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_GUARD_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let e = (GEN_PROTOTYPE_METHOD_CALL_ENTRIES.p() as *const GenPrototypeMethodCallEntry)
        .add(Random::index(r, rt::len(GEN_PROTOTYPE_METHOD_CALL_ENTRIES.p())));
    let bt = Environment::for_type((*ctx).env, (*e).type_);
    if bt.is_null() || vector::<BuiltinFunction, allocator<BuiltinFunction>>::empty(&raw const (*bt).methods) {
        return false;
    }
    let m = Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods);
    let method = member(
        t,
        member(t, id(t, string_view::from_s((*e).ctor)) as *mut Expression, string_view::of(c"prototype"))
            as *mut Expression,
        (*m).name,
    ) as *mut Expression;
    let receiver: *mut Expression =
        if Random::chance(r, Tunable::call(PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p())) {
            CodeGen::object_like(cg)
        } else {
            CodeGen::value(cg, JsType::Unknown, 1)
        };
    rt::object!(vector<*mut Expression, allocator<*mut Expression>>, args = CodeGen::arguments(cg, m));
    let call: *mut Expression = if Random::chance(r, Tunable::call(PROTOTYPE_METHOD_CALL_CALL_CHANCE.p())) {
        vector::<*mut Expression, allocator<*mut Expression>>::insert_copy(
            args,
            __wrap_iter::<*const *mut Expression>::from_ptr(
                vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args),
            ),
            &raw const receiver,
        );
        call_method(
            t,
            method,
            string_view::of(c"call"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
        ) as *mut Expression
    } else {
        call_method(
            t,
            method,
            string_view::of(c"apply"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[
                    receiver,
                    array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0)
                        as *mut Expression,
                ]),
            ))
            .0,
        ) as *mut Expression
    };
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        call,
        (*m).result,
        string_view::of(c"r"),
        Tunable::call(PROTOTYPE_METHOD_CALL_GUARD_CHANCE.p()),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenPrototypeMethodCallEntry {
    pub ctor: *const i8,
    pub type_: JsType,
}

pub static GEN_PROTOTYPE_METHOD_CALL_ENTRIES: rt::Const<[GenPrototypeMethodCallEntry; 11]> = rt::Const::new([
    GenPrototypeMethodCallEntry { ctor: c"Array".as_ptr(), type_: JsType::Array },
    GenPrototypeMethodCallEntry { ctor: c"String".as_ptr(), type_: JsType::String },
    GenPrototypeMethodCallEntry { ctor: c"Object".as_ptr(), type_: JsType::Object },
    GenPrototypeMethodCallEntry { ctor: c"Function".as_ptr(), type_: JsType::Function },
    GenPrototypeMethodCallEntry { ctor: c"Map".as_ptr(), type_: JsType::Map },
    GenPrototypeMethodCallEntry { ctor: c"Set".as_ptr(), type_: JsType::Set },
    GenPrototypeMethodCallEntry { ctor: c"Promise".as_ptr(), type_: JsType::Promise },
    GenPrototypeMethodCallEntry { ctor: c"RegExp".as_ptr(), type_: JsType::RegExp },
    GenPrototypeMethodCallEntry { ctor: c"Date".as_ptr(), type_: JsType::Date },
    GenPrototypeMethodCallEntry { ctor: c"Number".as_ptr(), type_: JsType::Number },
    GenPrototypeMethodCallEntry { ctor: c"Uint8Array".as_ptr(), type_: JsType::TypedArray },
]);

pub static UNBOUND_METHOD_CALL_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_max_args() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_MAX_ARGS.p(),
        string_view::of(c"generators.UnboundMethodCall.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments when the method is a generic name rather than a known builtin"),
    );
}

pub static UNBOUND_METHOD_CALL_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_builtin_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p(),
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
    Tunable::construct(
        UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p(),
        string_view::of(c"generators.UnboundMethodCall.method_guard_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the method load is wrapped in a try/catch"),
    );
}

pub static UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_object_receiver_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p(),
        string_view::of(c"generators.UnboundMethodCall.object_receiver_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the new receiver is an object-like value rather than any value"),
    );
}

pub static UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_call_guard_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::variable(cg, JsType::Unknown);
    if object.is_null() {
        return false;
    }
    let mut type_ = JsType::Unknown;
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, (*object).name) {
            type_ = (*v).type_;
            break;
        }
    }
    let bt = Environment::for_type((*ctx).env, type_);
    let mut min_args: i32 = 0;
    let mut max_args = Tunable::as_int(UNBOUND_METHOD_CALL_MAX_ARGS.p());
    let method_name: string_view;
    if !bt.is_null()
        && !vector::<BuiltinFunction, allocator<BuiltinFunction>>::empty(&raw const (*bt).methods)
        && Random::chance(r, Tunable::call(UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p()))
    {
        let m = Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods);
        method_name = (*m).name;
        min_args = (*m).min_args;
        max_args = (*m).max_args;
    } else {
        method_name = string_view::from_s(Random::pick_initializer_list::<*const i8>(
            r,
            initializer_list::<*const i8>::of(&[
                c"toString".as_ptr(),
                c"valueOf".as_ptr(),
                c"call".as_ptr(),
                c"apply".as_ptr(),
                c"bind".as_ptr(),
                c"constructor".as_ptr(),
                c"hasOwnProperty".as_ptr(),
                c"toLocaleString".as_ptr(),
            ]),
        ));
    }
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        member_of(t, id(t, (*object).name) as *mut Expression, method_name),
        JsType::Function,
        string_view::of(c"m"),
        Tunable::call(UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p()),
    );
    let m = last_declared(ctx);
    let receiver: *mut Expression = if Random::chance(r, Tunable::call(UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p()))
    {
        CodeGen::object_like(cg)
    } else {
        CodeGen::value(cg, JsType::Unknown, 1)
    };
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = CodeGen::arguments_i32(cg, min_args, max_args)
    );
    let call: *mut Expression = match Random::index(r, 3) {
        0 => {
            vector::<*mut Expression, allocator<*mut Expression>>::insert_copy(
                args,
                __wrap_iter::<*const *mut Expression>::from_ptr(
                    vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(args),
                ),
                &raw const receiver,
            );
            call_method(
                t,
                id(t, m) as *mut Expression,
                string_view::of(c"call"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
            ) as *mut Expression
        }
        1 => call_method(
            t,
            id(t, m) as *mut Expression,
            string_view::of(c"apply"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[
                    receiver,
                    array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0)
                        as *mut Expression,
                ]),
            ))
            .0,
        ) as *mut Expression,
        _ => ast_builder::call(
            t,
            call_method(
                t,
                id(t, m) as *mut Expression,
                string_view::of(c"bind"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[receiver]),
                ))
                .0,
            ) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
        ) as *mut Expression,
    };
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        call,
        JsType::Unknown,
        string_view::of(c"r"),
        Tunable::call(UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p()),
    );
    true
}

pub static BUILTIN_OVERWRITE_PROTOTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_prototype_chance() {
    Tunable::construct(
        BUILTIN_OVERWRITE_PROTOTYPE_CHANCE.p(),
        string_view::of(c"generators.BuiltinOverwrite.prototype_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of overwriting a prototype method rather than a static method of a namespace"),
    );
}

pub static BUILTIN_OVERWRITE_SYMBOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_symbol_chance() {
    Tunable::construct(
        BUILTIN_OVERWRITE_SYMBOL_CHANCE.p(),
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
    Tunable::construct(
        BUILTIN_OVERWRITE_CALLABLE_CHANCE.p(),
        string_view::of(c"generators.BuiltinOverwrite.callable_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the replacement is an existing callable rather than a fresh function"),
    );
}

pub static BUILTIN_OVERWRITE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_element_chance() {
    Tunable::construct(BUILTIN_OVERWRITE_ELEMENT_CHANCE.p(), string_view::of(c"generators.BuiltinOverwrite.element_chance"), 0.15, 0.0, 1.0, string_view::of(c"probability of an element store at a small index of Array.prototype or Object.prototype instead, which the holes of arrays then read"));
}

pub static BUILTIN_OVERWRITE_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_max_index() {
    Tunable::construct(
        BUILTIN_OVERWRITE_MAX_INDEX.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_ELEMENT_CHANCE.p())) {
        // A hole of an array, or a missing element of an object, now finds this
        // value on the prototype chain.
        let proto = member(
            t,
            id(t, if Random::coin(r) { string_view::of(c"Array") } else { string_view::of(c"Object") })
                as *mut Expression,
            string_view::of(c"prototype"),
        ) as *mut Expression;
        let index = num(t, Random::range(r, 0, Tunable::as_int(BUILTIN_OVERWRITE_MAX_INDEX.p()) as isize) as f64)
            as *mut Expression;
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    ast_builder::index(t, proto, index) as *mut Expression,
                    CodeGen::value(cg, JsType::Unknown, 1),
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
        return true;
    }
    let target: *mut Expression = if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_PROTOTYPE_CHANCE.p())) {
        let e = (GEN_BUILTIN_OVERWRITE_ENTRIES.p() as *const GenBuiltinOverwriteEntry)
            .add(Random::index(r, rt::len(GEN_BUILTIN_OVERWRITE_ENTRIES.p())));
        let bt = Environment::for_type((*ctx).env, (*e).type_);
        if bt.is_null() || vector::<BuiltinFunction, allocator<BuiltinFunction>>::empty(&raw const (*bt).methods) {
            return false;
        }
        let proto = member(t, id(t, string_view::from_s((*e).ctor)) as *mut Expression, string_view::of(c"prototype"))
            as *mut Expression;
        if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_SYMBOL_CHANCE.p())) {
            ast_builder::index(
                t,
                proto,
                member(
                    t,
                    id(t, string_view::of(c"Symbol")) as *mut Expression,
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"iterator".as_ptr(),
                            c"toPrimitive".as_ptr(),
                            c"hasInstance".as_ptr(),
                            c"species".as_ptr(),
                            c"toStringTag".as_ptr(),
                            c"isConcatSpreadable".as_ptr(),
                            c"match".as_ptr(),
                            c"replace".as_ptr(),
                            c"split".as_ptr(),
                        ]),
                    )),
                ) as *mut Expression,
            ) as *mut Expression
        } else {
            member(t, proto, (*Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name) as *mut Expression
        }
    } else {
        rt::scoped!(
            vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
            namespaces = vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::new()
        );
        let range = Environment::globals((*ctx).env);
        for g in rt::each(
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::begin(range).__i,
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::end(range).__i,
        ) {
            if !vector::<BuiltinFunction, allocator<BuiltinFunction>>::empty(&raw const (*g).static_methods) {
                vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::push_back_move(&raw mut namespaces, g);
            }
        }
        if vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::empty(&raw const namespaces) {
            return false;
        }
        let g = *Random::pick_mut::<*const BuiltinGlobal>(r, &raw mut namespaces);
        member(
            t,
            CodeGen::global_path(cg, (*g).name),
            (*Random::pick::<BuiltinFunction>(r, &raw const (*g).static_methods)).name,
        ) as *mut Expression
    };
    let replacement: *mut Expression = if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_CALLABLE_CHANCE.p())) {
        CodeGen::callable(cg)
    } else {
        CodeGen::function_value(
            cg,
            (*ctx).depth.wrapping_add(1),
            std::ptr::null_mut::<vector<JsType, allocator<JsType>>>(),
        )
    };
    push(out, CodeGen::stmt(cg, assign(t, target, replacement, AssignOp::Assign) as *mut Expression));
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenBuiltinOverwriteEntry {
    pub ctor: *const i8,
    pub type_: JsType,
}

pub static GEN_BUILTIN_OVERWRITE_ENTRIES: rt::Const<[GenBuiltinOverwriteEntry; 8]> = rt::Const::new([
    GenBuiltinOverwriteEntry { ctor: c"Array".as_ptr(), type_: JsType::Array },
    GenBuiltinOverwriteEntry { ctor: c"String".as_ptr(), type_: JsType::String },
    GenBuiltinOverwriteEntry { ctor: c"Object".as_ptr(), type_: JsType::Object },
    GenBuiltinOverwriteEntry { ctor: c"Function".as_ptr(), type_: JsType::Function },
    GenBuiltinOverwriteEntry { ctor: c"Number".as_ptr(), type_: JsType::Number },
    GenBuiltinOverwriteEntry { ctor: c"RegExp".as_ptr(), type_: JsType::RegExp },
    GenBuiltinOverwriteEntry { ctor: c"Promise".as_ptr(), type_: JsType::Promise },
    GenBuiltinOverwriteEntry { ctor: c"Map".as_ptr(), type_: JsType::Map },
]);

pub static CONSTRUCTOR_FUNCTION_MIN_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_min_params() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_MIN_PARAMS.p(),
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
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_MAX_PARAMS.p(),
        string_view::of(c"generators.ConstructorFunction.max_params"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most parameters of the constructor function"),
    );
}

pub static CONSTRUCTOR_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_max_fields() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_MAX_FIELDS.p(),
        string_view::of(c"generators.ConstructorFunction.max_fields"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most this.x = ... initializations in the constructor body"),
    );
}

pub static CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_param_field_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p(),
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
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_LENGTH_CHANCE.p(),
        string_view::of(c"generators.ConstructorFunction.length_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of an extra this.length = <integer> initialization"),
    );
}

pub static CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_prototype_method_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    let np = Random::range(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MIN_PARAMS.p()) as isize,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MAX_PARAMS.p()) as isize,
    ) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(vector<JsType, allocator<JsType>>, types = vector::<JsType, allocator<JsType>>::new());
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        param_nodes = CodeGen::parameters(cg, nested, np, string_view::of(c"a"), &raw mut params, &raw mut types)
    );
    let mut inner = CodeGen::new(nested);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    // if (!new.target) { throw ... } / return new C(...)
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        if_(
            t,
            unary(t, UnaryOp::Not, new_target(t) as *mut Expression) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[return_(
                        t,
                        make(
                            t,
                            id(t, name) as *mut Expression,
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(
                                        t,
                                        *vector::<string_view, allocator<string_view>>::index_mut(&raw mut params, 0),
                                    ) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    ) as *mut Statement]),
                ))
                .0,
            ) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement,
    );
    let fields: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MAX_FIELDS.p()).wrapping_sub(1),
        0.5,
    ));
    for i in 0..fields {
        let value: *mut Expression =
            if i < np && Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p())) {
                id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut params, i as usize))
                    as *mut Expression
            } else {
                CodeGen::value(&raw mut inner, JsType::Unknown, 1)
            };
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            expr_stmt(
                t,
                assign(
                    t,
                    member(
                        t,
                        this_(t) as *mut Expression,
                        *vector::<string_view, allocator<string_view>>::index(
                            Environment::property_names((*ctx).env),
                            Random::index(r, 12),
                        ),
                    ) as *mut Expression,
                    value,
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    if Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_LENGTH_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            expr_stmt(
                t,
                assign(
                    t,
                    member(t, this_(t) as *mut Expression, string_view::of(c"length")) as *mut Expression,
                    CodeGen::integer(&raw mut inner),
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    let decl = function_decl(
        t,
        name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
        false,
        false,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*decl).base_function_data.params,
        param_nodes,
    );
    push(out, decl as *mut Statement);
    GenContext::declare(ctx, name, JsType::Class, false);
    vector::<JsType, allocator<JsType>>::assign_x_vector(
        &raw mut (*Builder::record_info((*ctx).builder, name)).parameters,
        &raw const types,
    );
    if Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p())) {
        // A prototype method that uses this.
        rt::object!(method_ctx = GenContext::nested(ctx, true, false, false, false));
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            mbody = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut mbody,
            return_(
                t,
                member(
                    t,
                    this_(t) as *mut Expression,
                    *vector::<string_view, allocator<string_view>>::index(
                        Environment::property_names((*ctx).env),
                        Random::index(r, 12),
                    ),
                ) as *mut Expression,
            ) as *mut Statement,
        );
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    member(
                        t,
                        member(t, id(t, name) as *mut Expression, string_view::of(c"prototype")) as *mut Expression,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[
                                c"get".as_ptr(),
                                c"valueOf".as_ptr(),
                                c"toString".as_ptr(),
                                c"m".as_ptr(),
                                c"f".as_ptr(),
                            ]),
                        )),
                    ) as *mut Expression,
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut mbody))
                            .0,
                        false,
                        false,
                    ) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    // Arguments of the parameter types (Fuzzilli's ObjectConstructorGenerator
    // and ConstructorCallGenerator, CodeGenerators.swift:666 and :2341).
    {
        rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
        push(
            out,
            CodeGen::declare(
                cg,
                make(t, id(t, name) as *mut Expression, {
                    CodeGen::arguments_for(t_2.p(), cg, &raw const types);
                    t_2.live()
                }) as *mut Expression,
                JsType::Object,
                string_view::of(c"o"),
            ),
        );
    }
    true
}

// --- async / generators
// ---------------------------------------------------------

pub unsafe fn gen_await(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let value: *mut Expression = match Random::index(r, 4) {
        0 => CodeGen::value(cg, JsType::Promise, 1),
        1 => call_method(
            t,
            id(t, string_view::of(c"Promise")) as *mut Expression,
            if Random::coin(r) { string_view::of(c"resolve") } else { string_view::of(c"reject") },
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
            ))
            .0,
        ) as *mut Expression,
        _ => CodeGen::value(cg, JsType::Unknown, 1),
    };
    let a = await_(t, value) as *mut Expression;
    if Random::coin(r) {
        push(out, CodeGen::declare(cg, a, JsType::Unknown, string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, a));
    }
    true
}

pub static YIELD_DELEGATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_delegate_chance() {
    Tunable::construct(
        YIELD_DELEGATE_CHANCE.p(),
        string_view::of(c"generators.Yield.delegate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability of yield* over an array"),
    );
}

pub static YIELD_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_value_chance() {
    Tunable::construct(
        YIELD_VALUE_CHANCE.p(),
        string_view::of(c"generators.Yield.value_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a plain yield has a value"),
    );
}

pub unsafe fn gen_yield(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let y: *mut Expression = if Random::chance(r, Tunable::call(YIELD_DELEGATE_CHANCE.p())) {
        // Any iterable kind, as in Fuzzilli's YieldEachGenerator
        // (CodeGenerators.swift:2443).
        yield_(t, any_iterable(cg), /* delegate= */ true) as *mut Expression
    } else {
        yield_(
            t,
            if Random::chance(r, Tunable::call(YIELD_VALUE_CHANCE.p())) {
                CodeGen::value(cg, JsType::Unknown, 1)
            } else {
                std::ptr::null_mut::<Expression>()
            },
            false,
        ) as *mut Expression
    };
    if Random::coin(r) {
        push(out, CodeGen::declare(cg, y, JsType::Unknown, string_view::of(c"v")));
    } else {
        push(out, CodeGen::stmt(cg, y));
    }
    true
}

pub static ASYNC_IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_async_iife_max_statements() {
    Tunable::construct(
        ASYNC_IIFE_MAX_STATEMENTS.p(),
        string_view::of(c"generators.AsyncIife.max_statements"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the async IIFE body"),
    );
}

pub unsafe fn gen_async_iife(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, true, true, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(ASYNC_IIFE_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    // Make sure there is an await in there.
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        await_stmt = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    gen_await(nested, &raw mut inner, &raw mut await_stmt);
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body)
                .add(Random::index(r, vector::<*mut Statement, allocator<*mut Statement>>::size(body).wrapping_add(1))
                    as isize),
        ),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut await_stmt),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut await_stmt),
    );
    let fn_ = arrow(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        /* is_async= */ true,
    ) as *mut Expression;
    let call =
        ast_builder::call(t, fn_, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0)
            as *mut Expression;
    if Random::coin(r) {
        push(out, CodeGen::declare(cg, call, JsType::Promise, string_view::of(c"p")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static GENERATOR_ITERATE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_statements() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_STATEMENTS.p(),
        string_view::of(c"generators.GeneratorIterate.max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the generator body besides the yields"),
    );
}

pub static GENERATOR_ITERATE_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_yields() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_YIELDS.p(),
        string_view::of(c"generators.GeneratorIterate.max_yields"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most yields in the generator body"),
    );
}

pub static GENERATOR_ITERATE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_loop_max_statements() {
    Tunable::construct(
        GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.GeneratorIterate.loop_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the for-of body that consumes the generator"),
    );
}

pub static GENERATOR_ITERATE_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_steps() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_STEPS.p(),
        string_view::of(c"generators.GeneratorIterate.max_steps"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most manual next(), return() and throw() steps when the generator is not consumed by a loop"),
    );
}

pub static GENERATOR_ITERATE_NEXT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_next_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_NEXT_CHANCE.p(),
        string_view::of(c"generators.GeneratorIterate.next_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that a manual step is it.next() rather than it.return()"),
    );
}

pub static GENERATOR_ITERATE_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_throw_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_THROW_CHANCE.p(),
        string_view::of(c"generators.GeneratorIterate.throw_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a manual step is it.throw(v) in a try statement"),
    );
}

pub static GENERATOR_ITERATE_MIN_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_min_params() {
    Tunable::construct(
        GENERATOR_ITERATE_MIN_PARAMS.p(),
        string_view::of(c"generators.GeneratorIterate.min_params"),
        1.0,
        0.0,
        16.0,
        string_view::of(c"fewest parameters of the generator function"),
    );
}

pub static GENERATOR_ITERATE_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_params() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_PARAMS.p(),
        string_view::of(c"generators.GeneratorIterate.max_params"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of the generator function"),
    );
}

pub static GENERATOR_ITERATE_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_optimize_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_OPTIMIZE_CHANCE.p(),
        string_view::of(c"generators.GeneratorIterate.optimize_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the generator function runs in a warm-up loop, is optimized and runs again"),
    );
}

pub static GENERATOR_ITERATE_MAX_WARMUPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_warmups() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_WARMUPS.p(),
        string_view::of(c"generators.GeneratorIterate.max_warmups"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most iterations of the warm-up loop"),
    );
}

pub static GENERATOR_ITERATE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_turbofan_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_TURBOFAN_CHANCE.p(),
        string_view::of(c"generators.GeneratorIterate.turbofan_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall"),
    );
}

pub unsafe fn gen_generator_iterate(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // A generator function with parameters and yields, then runs of it.
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"gen"));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, true));
    let np = Random::range(
        r,
        Tunable::as_int(GENERATOR_ITERATE_MIN_PARAMS.p()) as isize,
        Tunable::as_int(GENERATOR_ITERATE_MAX_PARAMS.p()) as isize,
    ) as i32;
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = CodeGen::parameters(
            cg,
            nested,
            np,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
        )
    );
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(GENERATOR_ITERATE_MAX_STATEMENTS.p()), 0.5)
        )
    );
    let yields: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(GENERATOR_ITERATE_MAX_YIELDS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..yields {
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            y = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        gen_yield(nested, &raw mut inner, &raw mut y);
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).add(Random::index(
                    r,
                    vector::<*mut Statement, allocator<*mut Statement>>::size(body).wrapping_add(1),
                ) as isize),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut y),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut y),
        );
    }
    let fn_ = function_decl(
        t,
        name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        true,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*fn_).base_function_data.params,
        params,
    );
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    // One run of the generator at `at`: a for-of loop over g(...), or manual
    // steps of it = g(...).
    let loop_ = Random::coin(r);
    let run = move |at: *mut GenContext, into: *mut vector<*mut Statement, allocator<*mut Statement>>| {
        let mut acg = CodeGen::new(at);
        let call = CodeGen::call_with_arguments(&raw mut acg, id(t, name) as *mut Expression, np.wrapping_add(1))
            as *mut Expression;
        if loop_ {
            let e = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
            rt::object!(loop_ctx = GenContext::inner(at, true, false));
            GenContext::declare(loop_ctx, e, JsType::Unknown, false);
            let mut lcg = CodeGen::new(loop_ctx);
            rt::object!(
                vector<*mut Statement, allocator<*mut Statement>>,
                lbody = CodeGen::body(
                    &raw mut lcg,
                    loop_ctx,
                    1i32.wrapping_add(Random::small_count(
                        r,
                        Tunable::as_int(GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                        0.5
                    ))
                )
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                into,
                for_of(
                    t,
                    VariableKind::Const,
                    e,
                    call,
                    block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(lbody)).0)
                        as *mut Statement,
                    false,
                ) as *mut Statement,
            );
            return;
        }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            into,
            CodeGen::declare(&raw mut acg, call, JsType::Object, string_view::of(c"it")),
        );
        let it_name = last_declared(at);
        let steps: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(GENERATOR_ITERATE_MAX_STEPS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..steps {
            if Random::chance(r, Tunable::call(GENERATOR_ITERATE_THROW_CHANCE.p())) {
                // The generator gets the exception at its yield, and it can catch
                // it there. Otherwise the try statement here catches it.
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    into,
                    try_(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[CodeGen::stmt(
                                &raw mut acg,
                                call_method(
                                    t,
                                    id(t, it_name) as *mut Expression,
                                    string_view::of(c"throw"),
                                    &mut rt::scoped(
                                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                            initializer_list::of(&[CodeGen::value(&raw mut acg, JsType::Unknown, 1)]),
                                        ),
                                    )
                                    .0,
                                ) as *mut Expression,
                            )]),
                        ))
                        .0,
                        Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                    ) as *mut Statement,
                );
                continue;
            }
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            if Random::coin(r) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    CodeGen::value(&raw mut acg, JsType::Unknown, 1),
                );
            }
            let step: *const i8 = if Random::chance(r, Tunable::call(GENERATOR_ITERATE_NEXT_CHANCE.p())) {
                c"next".as_ptr()
            } else {
                c"return".as_ptr()
            };
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                into,
                CodeGen::declare(
                    &raw mut acg,
                    call_method(
                        t,
                        id(t, it_name) as *mut Expression,
                        string_view::from_s(step),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args))
                            .0,
                    ) as *mut Expression,
                    JsType::Object,
                    string_view::of(c"v"),
                ),
            );
        }
    };
    if !Random::chance(r, Tunable::call(GENERATOR_ITERATE_OPTIMIZE_CHANCE.p())) {
        run(ctx, out);
        return true;
    }
    // Warm-up runs, then a run of the optimized code. The optimized code of a
    // generator function runs when next() resumes the generator.
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    rt::object!(warmup = GenContext::inner(ctx, true, false));
    GenContext::declare(warmup, counter, JsType::Number, false);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        warmup_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    run(warmup, &raw mut warmup_body);
    let warmups: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(GENERATOR_ITERATE_MAX_WARMUPS.p()).wrapping_sub(1),
        0.5,
    ));
    push(
        out,
        counted_loop(
            t,
            counter,
            num(t, warmups as f64) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut warmup_body)).0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                if Random::chance(r, Tunable::call(GENERATOR_ITERATE_TURBOFAN_CHANCE.p())) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, name) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    run(ctx, out);
    true
}

pub static PROMISE_THEN_RESOLVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_resolve_chance() {
    Tunable::construct(
        PROMISE_THEN_RESOLVE_CHANCE.p(),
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
    Tunable::construct(
        PROMISE_THEN_MAX_STATEMENTS.p(),
        string_view::of(c"generators.PromiseThen.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the fulfillment callback before its return"),
    );
}

pub static PROMISE_THEN_THEN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_then_chance() {
    Tunable::construct(
        PROMISE_THEN_THEN_CHANCE.p(),
        string_view::of(c"generators.PromiseThen.then_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of .then rather than .finally"),
    );
}

pub unsafe fn gen_promise_then(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let p = CodeGen::variable(cg, JsType::Promise);
    let promise: *mut Expression = if !p.is_null() {
        p as *mut Expression
    } else {
        call_method(
            t,
            id(t, string_view::of(c"Promise")) as *mut Expression,
            if Random::chance(r, Tunable::call(PROMISE_THEN_RESOLVE_CHANCE.p())) {
                string_view::of(c"resolve")
            } else {
                string_view::of(c"reject")
            },
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
            ))
            .0,
        ) as *mut Expression
    };
    let p = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    GenContext::declare(nested, p, JsType::Unknown, false);
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(PROMISE_THEN_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::of(&[
            arrow(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::of(&[p])
                ))
                .0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                false
            ) as *mut Expression
        ]))
    );
    if Random::coin(r) {
        let e = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
            &raw mut args,
            arrow_expr(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::of(&[e]),
                ))
                .0,
                id(t, e) as *mut Expression,
                false,
            ) as *mut Expression,
        );
    }
    let call = call_method(
        t,
        promise,
        if Random::chance(r, Tunable::call(PROMISE_THEN_THEN_CHANCE.p())) {
            string_view::of(c"then")
        } else {
            string_view::of(c"finally")
        },
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression;
    if Random::coin(r) {
        push(out, CodeGen::declare(cg, call, JsType::Promise, string_view::of(c"p")));
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub unsafe fn gen_string_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let s = CodeGen::value(cg, JsType::String, 1);
    let v: *mut Expression = match Random::index(r, 6) {
        0 => binary(t, BinaryOp::Add, s, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
        1 => call_method(
            t,
            s,
            string_view::of(c"repeat"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::integer(cg)]),
            ))
            .0,
        ) as *mut Expression,
        2 => index(t, s, CodeGen::integer(cg)) as *mut Expression,
        3 => native(
            t,
            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[c"InternalizeString".as_ptr(), c"FlattenString".as_ptr()]),
            )),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[s]),
            ))
            .0,
        ) as *mut Expression,
        4 => call_method(
            t,
            s,
            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"charCodeAt".as_ptr(),
                    c"codePointAt".as_ptr(),
                    c"at".as_ptr(),
                    c"slice".as_ptr(),
                    c"indexOf".as_ptr(),
                    c"split".as_ptr(),
                ]),
            )),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
            ))
            .0,
        ) as *mut Expression,
        _ => {
            let target_str: *mut Expression =
                if Random::coin(r) { s } else { str_(t, string_view::of(c"áḅc̄")) as *mut Expression };
            call_method(
                t,
                target_str,
                string_view::of(c"normalize"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[str_(
                        t,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[
                                c"NFC".as_ptr(),
                                c"NFD".as_ptr(),
                                c"NFKC".as_ptr(),
                                c"NFKD".as_ptr(),
                            ]),
                        )),
                    ) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        }
    };
    push(out, CodeGen::declare(cg, v, JsType::Unknown, string_view::of(c"s")));
    true
}

pub static INTL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_max_calls() {
    Tunable::construct(
        INTL_OPS_MAX_CALLS.p(),
        string_view::of(c"generators.IntlOps.max_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most method calls on the Intl object after its construction"),
    );
}

pub static INTL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_guard_chance() {
    Tunable::construct(
        INTL_OPS_GUARD_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let str_ = move |s: string_view| ast_builder::str_(t, s) as *mut Expression;
    let locale = move || -> *mut Expression {
        let pick = move || {
            str_(string_view::from_s(
                *(GEN_INTL_OPS_LOCALES.p() as *const *const i8)
                    .add(Random::index(r, rt::len(GEN_INTL_OPS_LOCALES.p()))),
            ))
        };
        match Random::index(r, 5) {
            0 => undefined(t) as *mut Expression,
            1 => array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::<*mut Expression>::of(&[pick(), pick()]),
                ))
                .0,
            ) as *mut Expression,
            _ => pick(),
        }
    };
    let option = move |props: *mut vector<*mut Node, allocator<*mut Node>>,
                       key: string_view,
                       values: initializer_list<*const i8>| {
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            props,
            prop(t, key, str_(string_view::from_s(*values.begin().add(Random::index(r, values.size()))))) as *mut Node,
        );
    };
    let number = move || if Random::coin(r) { CodeGen::value(cg, JsType::Number, 1) } else { CodeGen::number(cg) };
    let string = move || if Random::coin(r) { CodeGen::value(cg, JsType::String, 1) } else { CodeGen::string(cg) };
    let date = move || {
        make(
            t,
            id(t, string_view::of(c"Date")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::<*mut Expression>::of(&[if Random::coin(r) {
                    number()
                } else {
                    num(t, 1.7e12 + Random::range(r, 0, 1000000) as f64) as *mut Expression
                }]),
            ))
            .0,
        ) as *mut Expression
    };
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, props = vector::<*mut Node, allocator<*mut Node>>::new());
    rt::scoped!(VectorStringViewI32, methods = VectorStringViewI32::new()); // name, kind of argument
    let ctor: string_view;
    match Random::index(r, 10) {
        0 => {
            ctor = string_view::of(c"NumberFormat");
            let style = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"decimal".as_ptr(),
                    c"percent".as_ptr(),
                    c"currency".as_ptr(),
                    c"unit".as_ptr(),
                ]),
            );
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut props,
                prop(t, string_view::of(c"style"), str_(string_view::from_s(style))) as *mut Node,
            );
            if eq(string_view::from_s(style), string_view::of(c"currency")) {
                option(
                    &raw mut props,
                    string_view::of(c"currency"),
                    initializer_list::<*const i8>::of(&[
                        c"EUR".as_ptr(),
                        c"JPY".as_ptr(),
                        c"USD".as_ptr(),
                        c"BHD".as_ptr(),
                        c"CHF".as_ptr(),
                    ]),
                );
                option(
                    &raw mut props,
                    string_view::of(c"currencyDisplay"),
                    initializer_list::<*const i8>::of(&[
                        c"symbol".as_ptr(),
                        c"code".as_ptr(),
                        c"name".as_ptr(),
                        c"narrowSymbol".as_ptr(),
                    ]),
                );
            }
            if eq(string_view::from_s(style), string_view::of(c"unit")) {
                option(
                    &raw mut props,
                    string_view::of(c"unit"),
                    initializer_list::<*const i8>::of(&[
                        c"kilometer-per-hour".as_ptr(),
                        c"liter".as_ptr(),
                        c"byte".as_ptr(),
                        c"percent".as_ptr(),
                        c"celsius".as_ptr(),
                    ]),
                );
                option(
                    &raw mut props,
                    string_view::of(c"unitDisplay"),
                    initializer_list::<*const i8>::of(&[c"short".as_ptr(), c"long".as_ptr(), c"narrow".as_ptr()]),
                );
            }
            if Random::coin(r) {
                option(
                    &raw mut props,
                    string_view::of(c"notation"),
                    initializer_list::<*const i8>::of(&[
                        c"standard".as_ptr(),
                        c"scientific".as_ptr(),
                        c"engineering".as_ptr(),
                        c"compact".as_ptr(),
                    ]),
                );
            }
            if Random::coin(r) {
                option(
                    &raw mut props,
                    string_view::of(c"signDisplay"),
                    initializer_list::<*const i8>::of(&[
                        c"auto".as_ptr(),
                        c"always".as_ptr(),
                        c"exceptZero".as_ptr(),
                        c"negative".as_ptr(),
                        c"never".as_ptr(),
                    ]),
                );
            }
            if Random::coin(r) {
                option(
                    &raw mut props,
                    string_view::of(c"roundingMode"),
                    initializer_list::<*const i8>::of(&[
                        c"ceil".as_ptr(),
                        c"floor".as_ptr(),
                        c"halfEven".as_ptr(),
                        c"halfExpand".as_ptr(),
                        c"trunc".as_ptr(),
                    ]),
                );
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut props,
                    prop(
                        t,
                        string_view::of(c"maximumFractionDigits"),
                        num(t, Random::index(r, 6) as f64) as *mut Expression,
                    ) as *mut Node,
                );
            }
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(
                        rt::literal(b"format\0"),
                        NUMBER_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<14>(
                        rt::literal(b"formatToParts\0"),
                        NUMBER_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<12>(
                        rt::literal(b"formatRange\0"),
                        TWO_NUMBERS,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        1 => {
            ctor = string_view::of(c"DateTimeFormat");
            if Random::coin(r) {
                option(
                    &raw mut props,
                    string_view::of(c"dateStyle"),
                    initializer_list::<*const i8>::of(&[
                        c"full".as_ptr(),
                        c"long".as_ptr(),
                        c"medium".as_ptr(),
                        c"short".as_ptr(),
                    ]),
                );
                option(
                    &raw mut props,
                    string_view::of(c"timeStyle"),
                    initializer_list::<*const i8>::of(&[
                        c"full".as_ptr(),
                        c"long".as_ptr(),
                        c"medium".as_ptr(),
                        c"short".as_ptr(),
                    ]),
                );
            } else {
                option(
                    &raw mut props,
                    string_view::of(c"weekday"),
                    initializer_list::<*const i8>::of(&[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()]),
                );
                option(
                    &raw mut props,
                    string_view::of(c"hour"),
                    initializer_list::<*const i8>::of(&[c"numeric".as_ptr(), c"2-digit".as_ptr()]),
                );
                option(
                    &raw mut props,
                    string_view::of(c"era"),
                    initializer_list::<*const i8>::of(&[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()]),
                );
                if Random::coin(r) {
                    vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                        &raw mut props,
                        prop(
                            t,
                            string_view::of(c"fractionalSecondDigits"),
                            num(t, 1usize.wrapping_add(Random::index(r, 3)) as f64) as *mut Expression,
                        ) as *mut Node,
                    );
                }
            }
            option(
                &raw mut props,
                string_view::of(c"timeZone"),
                initializer_list::<*const i8>::of(&[
                    c"UTC".as_ptr(),
                    c"Asia/Kolkata".as_ptr(),
                    c"America/New_York".as_ptr(),
                    c"Europe/Berlin".as_ptr(),
                    c"Pacific/Chatham".as_ptr(),
                ]),
            );
            if Random::coin(r) {
                option(
                    &raw mut props,
                    string_view::of(c"calendar"),
                    initializer_list::<*const i8>::of(&[
                        c"gregory".as_ptr(),
                        c"islamic".as_ptr(),
                        c"hebrew".as_ptr(),
                        c"japanese".as_ptr(),
                        c"chinese".as_ptr(),
                        c"ethiopic".as_ptr(),
                    ]),
                );
            }
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(
                        rt::literal(b"format\0"),
                        DATE_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<14>(
                        rt::literal(b"formatToParts\0"),
                        DATE_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<12>(
                        rt::literal(b"formatRange\0"),
                        TWO_DATES,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<19>(
                        rt::literal(b"formatRangeToParts\0"),
                        TWO_DATES,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        2 => {
            ctor = string_view::of(c"Collator");
            option(
                &raw mut props,
                string_view::of(c"sensitivity"),
                initializer_list::<*const i8>::of(&[
                    c"base".as_ptr(),
                    c"accent".as_ptr(),
                    c"case".as_ptr(),
                    c"variant".as_ptr(),
                ]),
            );
            if Random::coin(r) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut props,
                    prop(t, string_view::of(c"numeric"), bool_(t, Random::coin(r)) as *mut Expression) as *mut Node,
                );
                option(
                    &raw mut props,
                    string_view::of(c"caseFirst"),
                    initializer_list::<*const i8>::of(&[c"upper".as_ptr(), c"lower".as_ptr(), c"false".as_ptr()]),
                );
            }
            option(
                &raw mut props,
                string_view::of(c"usage"),
                initializer_list::<*const i8>::of(&[c"sort".as_ptr(), c"search".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<8>(
                        rt::literal(b"compare\0"),
                        TWO_STRINGS,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        3 => {
            ctor = string_view::of(c"PluralRules");
            option(
                &raw mut props,
                string_view::of(c"type"),
                initializer_list::<*const i8>::of(&[c"cardinal".as_ptr(), c"ordinal".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(
                        rt::literal(b"select\0"),
                        NUMBER_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<12>(
                        rt::literal(b"selectRange\0"),
                        TWO_NUMBERS,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        4 => {
            ctor = string_view::of(c"RelativeTimeFormat");
            option(
                &raw mut props,
                string_view::of(c"numeric"),
                initializer_list::<*const i8>::of(&[c"always".as_ptr(), c"auto".as_ptr()]),
            );
            option(
                &raw mut props,
                string_view::of(c"style"),
                initializer_list::<*const i8>::of(&[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(rt::literal(b"format\0"), UNIT),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<14>(
                        rt::literal(b"formatToParts\0"),
                        UNIT,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        5 => {
            ctor = string_view::of(c"ListFormat");
            option(
                &raw mut props,
                string_view::of(c"type"),
                initializer_list::<*const i8>::of(&[
                    c"conjunction".as_ptr(),
                    c"disjunction".as_ptr(),
                    c"unit".as_ptr(),
                ]),
            );
            option(
                &raw mut props,
                string_view::of(c"style"),
                initializer_list::<*const i8>::of(&[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(
                        rt::literal(b"format\0"),
                        STRING_LIST,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<14>(
                        rt::literal(b"formatToParts\0"),
                        STRING_LIST,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        6 => {
            ctor = string_view::of(c"DisplayNames");
            option(
                &raw mut props,
                string_view::of(c"type"),
                initializer_list::<*const i8>::of(&[
                    c"region".as_ptr(),
                    c"language".as_ptr(),
                    c"script".as_ptr(),
                    c"currency".as_ptr(),
                    c"calendar".as_ptr(),
                    c"dateTimeField".as_ptr(),
                ]),
            );
            option(
                &raw mut props,
                string_view::of(c"fallback"),
                initializer_list::<*const i8>::of(&[c"code".as_ptr(), c"none".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<3>(rt::literal(b"of\0"), STRING_ARG),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        7 => {
            ctor = string_view::of(c"Segmenter");
            option(
                &raw mut props,
                string_view::of(c"granularity"),
                initializer_list::<*const i8>::of(&[c"grapheme".as_ptr(), c"word".as_ptr(), c"sentence".as_ptr()]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<8>(
                        rt::literal(b"segment\0"),
                        STRING_ARG,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        8 => {
            ctor = string_view::of(c"DurationFormat");
            option(
                &raw mut props,
                string_view::of(c"style"),
                initializer_list::<*const i8>::of(&[
                    c"long".as_ptr(),
                    c"short".as_ptr(),
                    c"narrow".as_ptr(),
                    c"digital".as_ptr(),
                ]),
            );
            VectorStringViewI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::of(&[
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<7>(rt::literal(b"format\0"), NONE),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<14>(
                        rt::literal(b"formatToParts\0"),
                        NONE,
                    ),
                    pair::<string_view, i32>::with_u1_i8_array_gen_intl_ops_enum::<16>(
                        rt::literal(b"resolvedOptions\0"),
                        NONE,
                    ),
                ]),
            );
        }
        _ => {
            // Primitive methods that take locales and options.
            let v: *mut Expression = match Random::index(r, 4) {
                0 => call_method(
                    t,
                    number(),
                    string_view::of(c"toLocaleString"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&[locale()]),
                    ))
                    .0,
                ) as *mut Expression,
                1 => call_method(
                    t,
                    date(),
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"toLocaleDateString".as_ptr(),
                            c"toLocaleTimeString".as_ptr(),
                        ]),
                    )),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&[locale()]),
                    ))
                    .0,
                ) as *mut Expression,
                2 => call_method(
                    t,
                    string(),
                    string_view::of(c"localeCompare"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&[string(), locale()]),
                    ))
                    .0,
                ) as *mut Expression,
                _ => call_method(
                    t,
                    string(),
                    string_view::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"toLocaleUpperCase".as_ptr(),
                            c"toLocaleLowerCase".as_ptr(),
                        ]),
                    )),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::<*mut Expression>::of(&[locale()]),
                    ))
                    .0,
                ) as *mut Expression,
            };
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                v,
                JsType::Unknown,
                string_view::of(c"loc"),
                Tunable::call(INTL_OPS_GUARD_CHANCE.p()),
            );
            return true;
        }
    }
    // const f = new Intl.X(locales, {...});
    let construct = make(
        t,
        member(t, id(t, string_view::of(c"Intl")) as *mut Expression, ctor) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[
                locale(),
                object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut props)).0)
                    as *mut Expression,
            ]),
        ))
        .0,
    ) as *mut Expression;
    let decl = CodeGen::declare(cg, construct, JsType::Object, string_view::of(c"intl"));
    push(out, decl);
    let name = (*Node::cast_mut::<Identifier>(
        (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
            &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    let calls: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(INTL_OPS_MAX_CALLS.p()) as usize) as i32);
    for _ in 0..calls {
        let method = VectorStringViewI32::index_mut(
            &raw mut methods,
            Random::index(r, VectorStringViewI32::size(&raw const methods)),
        ) as *const pair<string_view, i32>;
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        match (*method).second as GenIntlOpsEnum {
            NUMBER_ARG => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[if Random::chance(r, 0.2) {
                        CodeGen::bigint(cg)
                    } else {
                        number()
                    }]),
                );
            }
            STRING_ARG => {
                let mut t_2 = rt::room!([*const i8; 7]);
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[if Random::chance(r, 0.5) {
                        t_2 = [
                            c"US".as_ptr(),
                            c"de".as_ptr(),
                            c"Latn".as_ptr(),
                            c"EUR".as_ptr(),
                            c"gregory".as_ptr(),
                            c"era".as_ptr(),
                            c"áb😀c d.".as_ptr(),
                        ];
                        str_(string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&raw const t_2),
                        )))
                    } else {
                        string()
                    }]),
                );
            }
            DATE_ARG => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[date()]),
                );
            }
            TWO_NUMBERS => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[number(), number()]),
                );
            }
            TWO_DATES => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[date(), date()]),
                );
            }
            TWO_STRINGS => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[string(), string()]),
                );
            }
            STRING_LIST => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[array(
                        t,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::<*mut Expression>::of(&[string(), string(), str_(string_view::of(c"x"))]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            }
            UNIT => {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression>::of(&[
                        number(),
                        str_(string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[
                                c"second".as_ptr(),
                                c"minutes".as_ptr(),
                                c"day".as_ptr(),
                                c"quarter".as_ptr(),
                                c"years".as_ptr(),
                            ]),
                        ))),
                    ]),
                );
            }
            _ => {
                if eq(ctor, string_view::of(c"DurationFormat"))
                    && !eq((*method).first, string_view::of(c"resolvedOptions"))
                {
                    vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                        &raw mut args,
                        initializer_list::of(&[object(
                            t,
                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                initializer_list::of(&[
                                    prop(
                                        t,
                                        string_view::of(c"hours"),
                                        num(t, Random::index(r, 30) as f64) as *mut Expression,
                                    ) as *mut Node,
                                    prop(t, string_view::of(c"minutes"), number()) as *mut Node,
                                ]),
                            ))
                            .0,
                        ) as *mut Expression]),
                    );
                }
            }
        }
        let mut call = call_method(
            t,
            id(t, name) as *mut Expression,
            (*method).first,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression;
        if eq((*method).first, string_view::of(c"segment")) && Random::coin(r) {
            call = array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[spread(t, call) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression; // iterate the segments
        }
        CodeGen::declare_maybe_guarded(
            cg,
            out,
            call,
            JsType::Unknown,
            string_view::of(c"r"),
            Tunable::call(INTL_OPS_GUARD_CHANCE.p()),
        );
    }
    true
}

pub static GEN_INTL_OPS_LOCALES: rt::Const<[*const i8; 22]> = rt::Const::new([
    c"en".as_ptr(),
    c"en-US".as_ptr(),
    c"de-DE".as_ptr(),
    c"fr-CA".as_ptr(),
    c"ja-JP".as_ptr(),
    c"zh-Hant-TW".as_ptr(),
    c"ar-EG".as_ptr(),
    c"he-IL".as_ptr(),
    c"th-TH-u-nu-thai".as_ptr(),
    c"hi-IN".as_ptr(),
    c"ru".as_ptr(),
    c"tr".as_ptr(),
    c"und".as_ptr(),
    c"en-u-ca-buddhist".as_ptr(),
    c"de-u-co-phonebk".as_ptr(),
    c"es-419".as_ptr(),
    c"sr-Latn-RS".as_ptr(),
    c"pt-BR".as_ptr(),
    c"ko-KR".as_ptr(),
    c"fa-IR-u-nu-arabext".as_ptr(),
    c"ja-JP-u-ca-japanese".as_ptr(),
    c"en-GB-u-hc-h23".as_ptr(),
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
    Tunable::construct(
        TYPED_ARRAY_OPS_MAX_ARGS.p(),
        string_view::of(c"generators.TypedArrayOps.max_args"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to a typed array method"),
    );
}

pub unsafe fn gen_typed_array_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut ta = CodeGen::variable(cg, JsType::TypedArray);
    if ta.is_null() {
        let ctor = CodeGen::construct(cg, JsType::TypedArray);
        if ctor.is_null() {
            return false;
        }
        let decl = CodeGen::declare(cg, ctor, JsType::TypedArray, string_view::of(c"ta"));
        push(out, decl);
        ta = id(
            t,
            (*Node::cast_mut::<Identifier>(
                (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                    &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let a = id(t, (*ta).name);
    rt::scoped!(
        vector<*const i8, allocator<*const i8>>,
        all_kinds =
            vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
                c"Uint8Array".as_ptr(),
                c"Uint8ClampedArray".as_ptr(),
                c"Int8Array".as_ptr(),
                c"Uint16Array".as_ptr(),
                c"Int16Array".as_ptr(),
                c"Uint32Array".as_ptr(),
                c"Int32Array".as_ptr(),
                c"Float32Array".as_ptr(),
                c"Float64Array".as_ptr(),
                c"BigInt64Array".as_ptr(),
                c"BigUint64Array".as_ptr()
            ]))
    );
    if !Environment::global(CodeGen::env(cg), string_view::of(c"Float16Array")).is_null() {
        vector::<*const i8, allocator<*const i8>>::push_back_move(&raw mut all_kinds, c"Float16Array".as_ptr());
    }
    let random_kind = *Random::pick_mut::<*const i8>(r, &raw mut all_kinds);
    match Random::index(r, 8) {
        0 => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        index(t, a as *mut Expression, CodeGen::integer(cg)) as *mut Expression,
                        CodeGen::value(cg, JsType::Number, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        1 => {
            push(
                out,
                CodeGen::declare(
                    cg,
                    index(t, a as *mut Expression, CodeGen::integer(cg)) as *mut Expression,
                    JsType::Number,
                    string_view::of(c"v"),
                ),
            );
        }
        2 => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        string_view::of(c"ArrayBufferDetach"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[
                                member(t, a as *mut Expression, string_view::of(c"buffer")) as *mut Expression
                            ]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
        3 => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[c"fill".as_ptr(), c"map".as_ptr(), c"sort".as_ptr()]),
                        )),
                        {
                            CodeGen::arguments_i32(t_2.p(), cg, 0, Tunable::as_int(TYPED_ARRAY_OPS_MAX_ARGS.p()));
                            t_2.live()
                        },
                    ) as *mut Expression,
                    JsType::Unknown,
                    string_view::of(c"v"),
                ),
            );
        }
        4 => {
            // original new from buffer, modified to use all kinds
            push(
                out,
                CodeGen::declare(
                    cg,
                    make(
                        t,
                        id(t, string_view::from_s(random_kind)) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[
                                member(t, a as *mut Expression, string_view::of(c"buffer")) as *mut Expression
                            ]),
                        ))
                        .0,
                    ) as *mut Expression,
                    JsType::TypedArray,
                    string_view::of(c"ta"),
                ),
            );
        }
        5 => {
            // set with another typed array or plain array
            let source: *mut Expression = if Random::coin(r) {
                CodeGen::value(cg, JsType::Array, 1)
            } else {
                CodeGen::value(cg, JsType::TypedArray, 1)
            };
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        string_view::of(c"set"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[source]),
                        ))
                        .0,
                    ) as *mut Expression,
                ),
            );
        }
        6 => {
            // constructors from another typed array, from, of, subarray, slice across
            // element kinds
            let op = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"from".as_ptr(),
                    c"of".as_ptr(),
                    c"subarray".as_ptr(),
                    c"slice".as_ptr(),
                    c"constructor".as_ptr(),
                ]),
            );
            if eq(string_view::from_s(op), string_view::of(c"constructor")) {
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        make(
                            t,
                            id(t, string_view::from_s(random_kind)) as *mut Expression,
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[a as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                        JsType::TypedArray,
                        string_view::of(c"ta"),
                    ),
                );
            } else if eq(string_view::from_s(op), string_view::of(c"from"))
                || eq(string_view::from_s(op), string_view::of(c"of"))
            {
                let arg: *mut Expression = if eq(string_view::from_s(op), string_view::of(c"from")) {
                    a as *mut Expression
                } else {
                    spread(t, a as *mut Expression) as *mut Expression
                };
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        call_method(
                            t,
                            id(t, string_view::from_s(random_kind)) as *mut Expression,
                            string_view::from_s(op),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[arg]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                        JsType::TypedArray,
                        string_view::of(c"ta"),
                    ),
                );
            } else {
                // subarray, slice
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            string_view::from_s(op),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[CodeGen::integer(cg), CodeGen::integer(cg)]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                        JsType::Unknown,
                        string_view::of(c"v"),
                    ),
                );
            }
        }
        _ => {
            push(
                out,
                CodeGen::declare(
                    cg,
                    member(
                        t,
                        a as *mut Expression,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[
                                c"length".as_ptr(),
                                c"byteLength".as_ptr(),
                                c"byteOffset".as_ptr(),
                                c"buffer".as_ptr(),
                            ]),
                        )),
                    ) as *mut Expression,
                    JsType::Unknown,
                    string_view::of(c"v"),
                ),
            );
        }
    }
    true
}

pub static FROZEN_ARRAY_OPS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_frozen_array_ops_max_args() {
    Tunable::construct(
        FROZEN_ARRAY_OPS_MAX_ARGS.p(),
        string_view::of(c"generators.FrozenArrayOps.max_args"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most arguments passed to a frozen array method"),
    );
}

pub unsafe fn gen_frozen_array_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let arr = CodeGen::array_literal(cg, 1);
    let sealed_or_frozen = call_method(
        t,
        id(t, string_view::of(c"Object")) as *mut Expression,
        if Random::coin(r) { string_view::of(c"freeze") } else { string_view::of(c"seal") },
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[arr]),
        ))
        .0,
    ) as *mut Expression;
    let decl = CodeGen::declare(cg, sealed_or_frozen, JsType::Array, string_view::of(c"farr"));
    push(out, decl);
    let a = id(
        t,
        (*Node::cast_mut::<Identifier>(
            (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    match Random::index(r, 3) {
        0 => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[c"includes".as_ptr(), c"indexOf".as_ptr()]),
                        )),
                        {
                            CodeGen::arguments_i32(t_2.p(), cg, 1, 2);
                            t_2.live()
                        },
                    ) as *mut Expression,
                    JsType::Unknown,
                    string_view::of(c"v"),
                ),
            );
        }
        1 => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(t, a as *mut Expression, string_view::of(c"concat"), {
                        CodeGen::arguments_i32(t_2.p(), cg, 1, Tunable::as_int(FROZEN_ARRAY_OPS_MAX_ARGS.p()));
                        t_2.live()
                    }) as *mut Expression,
                    JsType::Unknown,
                    string_view::of(c"v"),
                ),
            );
        }
        _ => {
            let obj = object(
                t,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                    initializer_list::of(&[
                        prop_expression(
                            t,
                            member(
                                t,
                                id(t, string_view::of(c"Symbol")) as *mut Expression,
                                string_view::of(c"isConcatSpreadable"),
                            ) as *mut Expression,
                            bool_(t, Random::coin(r)) as *mut Expression,
                            true,
                        ) as *mut Node,
                        prop(t, string_view::of(c"length"), CodeGen::integer(cg)) as *mut Node,
                        prop(t, string_view::of(c"0"), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node,
                    ]),
                ))
                .0,
            ) as *mut Expression;
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        string_view::of(c"concat"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[obj]),
                        ))
                        .0,
                    ) as *mut Expression,
                    JsType::Unknown,
                    string_view::of(c"v"),
                ),
            );
        }
    }
    true
}

pub static TEMPORAL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_max_calls() {
    Tunable::construct(
        TEMPORAL_OPS_MAX_CALLS.p(),
        string_view::of(c"generators.TemporalOps.max_calls"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most method calls on the Temporal object after its construction"),
    );
}

pub static TEMPORAL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_guard_chance() {
    Tunable::construct(
        TEMPORAL_OPS_GUARD_CHANCE.p(),
        string_view::of(c"generators.TemporalOps.guard_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that a call is wrapped in try/catch (values from the program can make it throw)"),
    );
}

pub unsafe fn gen_temporal_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let create_temporal = move |ctor: *const i8| -> *mut Expression {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        if eq(string_view::from_s(ctor), string_view::of(c"PlainDate")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[
                    num(t, 2023.0) as *mut Expression,
                    num(t, Random::range(r, 1, 13) as f64) as *mut Expression,
                    num(t, Random::range(r, 1, 29) as f64) as *mut Expression,
                ]),
            );
        } else if eq(string_view::from_s(ctor), string_view::of(c"PlainTime")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[
                    num(t, Random::range(r, 0, 24) as f64) as *mut Expression,
                    num(t, Random::range(r, 0, 60) as f64) as *mut Expression,
                    num(t, Random::range(r, 0, 60) as f64) as *mut Expression,
                ]),
            );
        } else if eq(string_view::from_s(ctor), string_view::of(c"PlainDateTime")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[
                    num(t, 2023.0) as *mut Expression,
                    num(t, Random::range(r, 1, 13) as f64) as *mut Expression,
                    num(t, Random::range(r, 1, 29) as f64) as *mut Expression,
                    num(t, Random::range(r, 0, 24) as f64) as *mut Expression,
                ]),
            );
        } else if eq(string_view::from_s(ctor), string_view::of(c"ZonedDateTime")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[
                    bigint(t, string_view::of(c"123456789")) as *mut Expression,
                    str_(t, string_view::of(c"UTC")) as *mut Expression,
                ]),
            );
        } else if eq(string_view::from_s(ctor), string_view::of(c"Instant")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[bigint(t, string_view::of(c"123456789")) as *mut Expression]),
            );
        } else if eq(string_view::from_s(ctor), string_view::of(c"Duration")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[
                    num(t, Random::range(r, 0, 11) as f64) as *mut Expression,
                    num(t, Random::range(r, 0, 11) as f64) as *mut Expression,
                ]),
            );
        }
        make(
            t,
            member(t, id(t, string_view::of(c"Temporal")) as *mut Expression, string_view::from_s(ctor))
                as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression
    };
    let mut ctors: [*const i8; 6] = [
        c"PlainDate".as_ptr(),
        c"PlainTime".as_ptr(),
        c"PlainDateTime".as_ptr(),
        c"ZonedDateTime".as_ptr(),
        c"Instant".as_ptr(),
        c"Duration".as_ptr(),
    ];
    let ctor = *(&raw mut ctors as *mut *const i8).add(Random::index(r, rt::len(&raw const ctors)));
    let construct: *mut Expression = create_temporal(ctor);
    let decl = CodeGen::declare(cg, construct, JsType::Object, string_view::of(c"temp"));
    push(out, decl);
    let a = id(
        t,
        (*Node::cast_mut::<Identifier>(
            (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    let calls: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(TEMPORAL_OPS_MAX_CALLS.p()) as usize) as i32);
    for _ in 0..calls {
        rt::scoped!(
            vector<*const i8, allocator<*const i8>>,
            all_methods =
                vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
                    c"add".as_ptr(),
                    c"subtract".as_ptr(),
                    c"with".as_ptr(),
                    c"round".as_ptr(),
                    c"compare".as_ptr(),
                    c"toString".as_ptr()
                ]))
        );
        if !eq(string_view::from_s(ctor), string_view::of(c"Duration")) {
            vector::<*const i8, allocator<*const i8>>::push_back_move(&raw mut all_methods, c"since".as_ptr());
            vector::<*const i8, allocator<*const i8>>::push_back_move(&raw mut all_methods, c"until".as_ptr());
        }
        let method = *Random::pick_mut::<*const i8>(r, &raw mut all_methods);
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        if eq(string_view::from_s(method), string_view::of(c"compare")) {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::of(&[a as *mut Expression, create_temporal(ctor)]),
            );
            let call = call_method(
                t,
                member(t, id(t, string_view::of(c"Temporal")) as *mut Expression, string_view::from_s(ctor))
                    as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Number,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(string_view::from_s(method), string_view::of(c"toString")) {
            if Random::coin(r) {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[prop(
                                t,
                                string_view::of(c"fractionalSecondDigits"),
                                str_(t, string_view::of(c"auto")) as *mut Expression,
                            ) as *mut Node]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            }
            let call = call_method(
                t,
                a as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::String,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(string_view::from_s(method), string_view::of(c"with")) {
            if eq(string_view::from_s(ctor), string_view::of(c"PlainDate"))
                || eq(string_view::from_s(ctor), string_view::of(c"PlainDateTime"))
                || eq(string_view::from_s(ctor), string_view::of(c"ZonedDateTime"))
            {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[
                                prop(t, string_view::of(c"year"), num(t, 2024.0) as *mut Expression) as *mut Node,
                            ]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            } else if eq(string_view::from_s(ctor), string_view::of(c"PlainTime")) {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[
                                prop(t, string_view::of(c"hour"), num(t, 12.0) as *mut Expression) as *mut Node
                            ]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            } else if eq(string_view::from_s(ctor), string_view::of(c"Duration")) {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[
                                prop(t, string_view::of(c"hours"), num(t, 5.0) as *mut Expression) as *mut Node
                            ]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            } else {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[a as *mut Expression]),
                );
            }
            let call = call_method(
                t,
                a as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(string_view::from_s(method), string_view::of(c"add"))
            || eq(string_view::from_s(method), string_view::of(c"subtract"))
        {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression>::of(&[create_temporal(c"Duration".as_ptr())]),
            );
            let call = call_method(
                t,
                a as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(string_view::from_s(method), string_view::of(c"since"))
            || eq(string_view::from_s(method), string_view::of(c"until"))
        {
            vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression>::of(&[create_temporal(ctor)]),
            );
            let call = call_method(
                t,
                a as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else {
            // round
            if eq(string_view::from_s(ctor), string_view::of(c"PlainDate")) {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[prop(
                                t,
                                string_view::of(c"smallestUnit"),
                                str_(t, string_view::of(c"day")) as *mut Expression,
                            ) as *mut Node]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            } else {
                vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                    &raw mut args,
                    initializer_list::of(&[object(
                        t,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                            initializer_list::of(&[prop(
                                t,
                                string_view::of(c"smallestUnit"),
                                str_(t, string_view::of(c"second")) as *mut Expression,
                            ) as *mut Node]),
                        ))
                        .0,
                    ) as *mut Expression]),
                );
            }
            let call = call_method(
                t,
                a as *mut Expression,
                string_view::from_s(method),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                string_view::of(c"r"),
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        }
    }
    true
}

pub static MAP_SET_OPS_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_set_ops_max_ops() {
    Tunable::construct(
        MAP_SET_OPS_MAX_OPS.p(),
        string_view::of(c"generators.MapSetOps.max_ops"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most set/get/has/delete operations on the map or set"),
    );
}

pub unsafe fn gen_map_set_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let map = Random::coin(r);
    let mut m = CodeGen::variable(cg, if map { JsType::Map } else { JsType::Set });
    if m.is_null() {
        let decl = CodeGen::declare(
            cg,
            make(
                t,
                id(t, if map { string_view::of(c"Map") } else { string_view::of(c"Set") }) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
            if map { JsType::Map } else { JsType::Set },
            if map { string_view::of(c"map") } else { string_view::of(c"set") },
        );
        push(out, decl);
        m = id(
            t,
            (*Node::cast_mut::<Identifier>(
                (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                    &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(MAP_SET_OPS_MAX_OPS.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = id(t, (*m).name);
        if map {
            match Random::index(r, 4) {
                0 => {
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"set"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[
                                            CodeGen::value(cg, JsType::Unknown, 1),
                                            CodeGen::value(cg, JsType::Unknown, 1),
                                        ]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"get"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                            JsType::Unknown,
                            string_view::of(c"v"),
                        ),
                    );
                }
                2 => {
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"delete"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"has"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                            JsType::Boolean,
                            string_view::of(c"b"),
                        ),
                    );
                }
            }
        } else {
            match Random::index(r, 3) {
                0 => {
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"add"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"delete"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                string_view::of(c"has"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                            JsType::Boolean,
                            string_view::of(c"b"),
                        ),
                    );
                }
            }
        }
    }
    true
}

pub unsafe fn gen_arguments_use(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let v: *mut Expression = match Random::index(r, 3) {
        0 => member(t, id(t, string_view::of(c"arguments")) as *mut Expression, string_view::of(c"length"))
            as *mut Expression,
        1 => index(t, id(t, string_view::of(c"arguments")) as *mut Expression, CodeGen::integer(cg)) as *mut Expression,
        _ => array(
            t,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[
                    spread(t, id(t, string_view::of(c"arguments")) as *mut Expression) as *mut Expression
                ]),
            ))
            .0,
        ) as *mut Expression,
    };
    push(out, CodeGen::declare(cg, v, JsType::Unknown, string_view::of(c"v")));
    true
}

pub unsafe fn gen_this_use(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                CodeGen::property(cg, this_(t) as *mut Expression),
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
    } else {
        let mut name = CodeGen::property_name(cg);
        if eq(name, string_view::of(c"__proto__")) {
            name = string_view::of(c"x");
        }
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    CodeGen::property_with_name(cg, this_(t) as *mut Expression, name),
                    CodeGen::value(cg, JsType::Unknown, 1),
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static EVAL_EXPLICIT_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_eval_explicit_strict_chance() {
    Tunable::construct(
        EVAL_EXPLICIT_STRICT_CHANCE.p(),
        string_view::of(c"generators.Eval.explicit_strict_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"chance to explicitly prepend 'use strict' to the eval snippet"),
    );
}

pub unsafe fn gen_eval(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Indirect and direct eval of small snippets.
    rt::scoped!(
        vector<*const i8, allocator<*const i8>>,
        snippets =
            vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
                c"1+1".as_ptr(),
                c"this".as_ptr(),
                c"typeof x".as_ptr(),
                c"[]".as_ptr(),
                c"({})".as_ptr(),
                c"new Array(3)".as_ptr(),
                c"undefined".as_ptr()
            ]))
    );
    if !(*ctx).syntax.strict {
        vector::<*const i8, allocator<*const i8>>::push_back_move(&raw mut snippets, c"var a=1; a;".as_ptr());
        vector::<*const i8, allocator<*const i8>>::push_back_move(
            &raw mut snippets,
            c"function f(){return 2;} f();".as_ptr(),
        );
    }
    let snippet = *Random::pick_mut::<*const i8>(r, &raw mut snippets);
    let mut callee = id(t, string_view::of(c"eval")) as *mut Expression;
    if Random::coin(r) {
        callee = seq(
            t,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[num(t, 0.0) as *mut Expression, callee]),
            ))
            .0,
        ) as *mut Expression; // indirect
    }
    let mut arg = str_(t, string_view::from_s(snippet)) as *mut Expression;
    let mut use_strict = Random::chance(r, Tunable::call(EVAL_EXPLICIT_STRICT_CHANCE.p()));
    // if we added sloppy mode snippets, make sure we don't accidentally
    // strict-ify them
    if eq(string_view::from_s(snippet), string_view::of(c"var a=1; a;"))
        || eq(string_view::from_s(snippet), string_view::of(c"function f(){return 2;} f();"))
    {
        use_strict = false;
    }
    if use_strict {
        arg = binary(t, BinaryOp::Add, str_(t, string_view::of(c"'use strict'; ")) as *mut Expression, arg)
            as *mut Expression;
    }
    push(
        out,
        CodeGen::declare(
            cg,
            call(
                t,
                callee,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[arg]),
                ))
                .0,
            ) as *mut Expression,
            JsType::Unknown,
            string_view::of(c"v"),
        ),
    );
    true
}

pub static CLOSURE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_statements() {
    Tunable::construct(
        CLOSURE_MAX_STATEMENTS.p(),
        string_view::of(c"generators.Closure.max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in the arrow body before the update of the captured variable"),
    );
}

pub static CLOSURE_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_calls() {
    Tunable::construct(
        CLOSURE_MAX_CALLS.p(),
        string_view::of(c"generators.Closure.max_calls"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most calls of the closure after it is declared"),
    );
}

pub unsafe fn gen_closure(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // let v = 0; const f = () => v++; f(); f();
    let decl = CodeGen::declare(cg, CodeGen::value(cg, JsType::Number, 1), JsType::Number, string_view::of(c"v"));
    push(out, decl);
    let captured = (*Node::cast_mut::<Identifier>(
        (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
            &raw mut (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    (*Node::cast_mut::<VariableDeclaration>(decl as *mut Node)).declaration_kind = VariableKind::Let;
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, captured) {
            (*v).is_constant = false;
        }
    }
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(CLOSURE_MAX_STATEMENTS.p()), 0.5)
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        CodeGen::stmt(
            &raw mut inner,
            assign(
                t,
                id(t, captured) as *mut Expression,
                CodeGen::value(&raw mut inner, JsType::Number, 1),
                CodeGen::random_compound_assign_op(r),
            ) as *mut Expression,
        ),
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, id(t, captured) as *mut Expression) as *mut Statement,
    );
    let fdecl = CodeGen::declare(
        cg,
        arrow(
            t,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            false,
        ) as *mut Expression,
        JsType::Function,
        string_view::of(c"f"),
    );
    push(out, fdecl);
    let f = (*Node::cast_mut::<Identifier>(
        (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
            &raw mut (*Node::cast_mut::<VariableDeclaration>(fdecl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    let calls: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(CLOSURE_MAX_CALLS.p()).wrapping_sub(1), 0.5));
    for _ in 0..calls {
        push(
            out,
            CodeGen::stmt(
                cg,
                call(
                    t,
                    id(t, f) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression,
            ),
        );
    }
    true
}

// --- stress patterns
// ------------------------------------------------------------------
//
// Each generator below builds a situation that V8 regressions keep coming
// back to; all are parameterized over the visible values and random counts,
// none reproduces a particular test.

pub static RECURSION_UNBOUNDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_unbounded_chance() {
    Tunable::construct(
        RECURSION_UNBOUNDED_CHANCE.p(),
        string_view::of(c"generators.Recursion.unbounded_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the recursion has no depth guard and ends in a caught stack overflow"),
    );
}

pub static RECURSION_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_max_depth() {
    Tunable::construct(
        RECURSION_MAX_DEPTH.p(),
        string_view::of(c"generators.Recursion.max_depth"),
        5e03,
        1.0,
        1e05,
        string_view::of(c"largest depth guard of a bounded recursion"),
    );
}

pub static RECURSION_CONSTRUCTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_constructor_chance() {
    Tunable::construct(
        RECURSION_CONSTRUCTOR_CHANCE.p(),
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
    Tunable::construct(
        RECURSION_MAX_STATEMENTS.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"rec"));
    let depth = Builder::fresh_name((*ctx).builder, string_view::of(c"d"));
    let unbounded = Random::chance(r, Tunable::call(RECURSION_UNBOUNDED_CHANCE.p()));
    let as_ctor = Random::chance(r, Tunable::call(RECURSION_CONSTRUCTOR_CHANCE.p()));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    GenContext::declare(nested, depth, JsType::Number, false);
    let mut inner = CodeGen::new(nested);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if as_ctor {
        // if (!new.target) return new rec(d);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            if_(
                t,
                unary(t, UnaryOp::Not, new_target(t) as *mut Expression) as *mut Expression,
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[return_(
                            t,
                            make(
                                t,
                                id(t, name) as *mut Expression,
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[id(t, depth) as *mut Expression]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                        ) as *mut Statement]),
                    ))
                    .0,
                ) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        level_ = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(RECURSION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        &raw mut body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            &raw mut body,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(level_),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(level_),
    );
    // The recursive call: through the name, or through this.constructor for
    // constructors (which also exercises the prototype chain lookup).
    let callee: *mut Expression = if as_ctor && Random::coin(r) {
        member(t, this_(t) as *mut Expression, string_view::of(c"constructor")) as *mut Expression
    } else {
        id(t, name) as *mut Expression
    };
    let next =
        binary(t, BinaryOp::Add, id(t, depth) as *mut Expression, num(t, 1.0) as *mut Expression) as *mut Expression;
    let call: *mut Expression = if as_ctor {
        make(
            t,
            callee,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[next]),
            ))
            .0,
        ) as *mut Expression
    } else {
        ast_builder::call(
            t,
            callee,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[next]),
            ))
            .0,
        ) as *mut Expression
    };
    let guarded = try_(
        t,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
            initializer_list::of(&[expr_stmt(t, call) as *mut Statement]),
        ))
        .0,
        Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
    ) as *mut Statement;
    if unbounded {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut body, guarded);
    } else {
        let limit = Random::range(r, 1, Tunable::as_int(RECURSION_MAX_DEPTH.p()) as isize) as f64;
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            if_(
                t,
                binary(t, BinaryOp::LessThan, id(t, depth) as *mut Expression, num(t, limit) as *mut Expression)
                    as *mut Expression,
                guarded,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    // Statements the body may contain can run after the recursion returns
    // too: a second generated statement after the call keeps the unwinding
    // path busy.
    if Random::coin(r) {
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            after = CodeGen::body(&raw mut inner, nested, 1)
        );
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut body),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(after),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(after),
        );
    }
    push(
        out,
        function_decl(
            t,
            name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[depth]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, name, if as_ctor { JsType::Class } else { JsType::Function }, false);
    // Start it. The top-level call is guarded too: the overflow may happen
    // before the first level installed its handler.
    let start: *mut Expression = if as_ctor {
        make(
            t,
            id(t, name) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[num(t, 0.0) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression
    } else {
        ast_builder::call(
            t,
            id(t, name) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[num(t, 0.0) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression
    };
    push(
        out,
        try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[expr_stmt(t, start) as *mut Statement]),
            ))
            .0,
            Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement,
    );
    true
}

pub static WRAPPER_CHAIN_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_max_length() {
    Tunable::construct(
        WRAPPER_CHAIN_MAX_LENGTH.p(),
        string_view::of(c"generators.WrapperChain.max_length"),
        5e04,
        1.0,
        1e06,
        string_view::of(c"longest chain built (the length is drawn from a heavy-tailed list capped here)"),
    );
}

pub static WRAPPER_CHAIN_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_optimize_chance() {
    Tunable::construct(
        WRAPPER_CHAIN_OPTIMIZE_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let w = Builder::fresh_name((*ctx).builder, string_view::of(c"w"));
    let i = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    let kind = GenWrapperChainKind::from_raw(Random::index(r, 6) as u32);
    let seed: *mut Expression;
    let wrap: *mut Expression;
    match kind {
        GenWrapperChainKind::Bind => {
            seed = CodeGen::callable(cg);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                wrap = call_method(
                    t,
                    id(t, w) as *mut Expression,
                    string_view::of(c"bind"),
                    &mut rt::scoped(if Random::coin(r) {
                        vector::<*mut Expression, allocator<*mut Expression>>::new()
                    } else {
                        t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                        vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::<*mut Expression>::of(&raw const t_2),
                        )
                    })
                    .0,
                ) as *mut Expression;
            }
        }
        GenWrapperChainKind::Proto => {
            seed = CodeGen::object_like(cg);
            wrap = call_method(
                t,
                id(t, string_view::of(c"Object")) as *mut Expression,
                string_view::of(c"create"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, w) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression;
        }
        GenWrapperChainKind::Array => {
            seed = CodeGen::array_literal(cg, 1);
            wrap = array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, w) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression;
        }
        GenWrapperChainKind::Object => {
            let key = CodeGen::property_name(cg);
            seed = CodeGen::object_literal(cg, 1);
            wrap = object(
                t,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                    initializer_list::of(&[if is_identifier_name(key) {
                        prop(t, key, id(t, w) as *mut Expression)
                    } else {
                        prop_expression(
                            t,
                            str_(t, key) as *mut Expression,
                            id(t, w) as *mut Expression,
                            /* computed= */ true,
                        )
                    } as *mut Node]),
                ))
                .0,
            ) as *mut Expression;
        }
        GenWrapperChainKind::Proxy => {
            seed = CodeGen::object_like(cg);
            wrap = make(
                t,
                id(t, string_view::of(c"Proxy")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        id(t, w) as *mut Expression,
                        object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0)
                            as *mut Expression,
                    ]),
                ))
                .0,
            ) as *mut Expression;
        }
        GenWrapperChainKind::String => {
            seed = CodeGen::string(cg);
            wrap = binary(t, BinaryOp::Add, id(t, w) as *mut Expression, CodeGen::string(cg)) as *mut Expression;
        }
    }
    let length = *min::<f64>(
        (GEN_WRAPPER_CHAIN_LENGTHS.p() as *const f64).add(Random::index(r, rt::len(GEN_WRAPPER_CHAIN_LENGTHS.p()))),
        &(Tunable::as_int(WRAPPER_CHAIN_MAX_LENGTH.p()) as f64),
    );
    push(out, let_(t, w, seed) as *mut Statement);
    GenContext::declare(
        ctx,
        w,
        if matches!(kind, GenWrapperChainKind::Bind) {
            JsType::Function
        } else if matches!(kind, GenWrapperChainKind::String) {
            JsType::String
        } else {
            JsType::Object
        },
        false,
    );
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, length) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[expr_stmt(
                        t,
                        assign(t, id(t, w) as *mut Expression, wrap, AssignOp::Assign) as *mut Expression,
                    ) as *mut Statement]),
                ))
                .0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    // A consumer that has to walk the chain.
    let use_: *mut Expression = match kind {
        GenWrapperChainKind::Bind => match Random::index(r, 3) {
            0 => binary(t, BinaryOp::Instanceof, CodeGen::value(cg, JsType::Object, 1), id(t, w) as *mut Expression)
                as *mut Expression,
            1 => call(
                t,
                id(t, w) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
            _ => make(
                t,
                id(t, w) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        },
        GenWrapperChainKind::Proto | GenWrapperChainKind::Proxy => match Random::index(r, 3) {
            0 => CodeGen::property(cg, id(t, w) as *mut Expression),
            1 => binary(
                t,
                BinaryOp::In,
                str_(t, CodeGen::property_name(cg)) as *mut Expression,
                id(t, w) as *mut Expression,
            ) as *mut Expression,
            _ => call_method(
                t,
                id(t, string_view::of(c"JSON")) as *mut Expression,
                string_view::of(c"stringify"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, w) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        },
        GenWrapperChainKind::Array | GenWrapperChainKind::Object => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            if Random::coin(r) {
                call_method(t, id(t, string_view::of(c"JSON")) as *mut Expression, string_view::of(c"stringify"), {
                    *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, w) as *mut Expression]),
                    );
                    t_2.live()
                }) as *mut Expression
            } else {
                call(t, id(t, string_view::of(c"String")) as *mut Expression, {
                    *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, w) as *mut Expression]),
                    );
                    t_3.live()
                }) as *mut Expression
            }
        }
        GenWrapperChainKind::String => {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            if Random::coin(r) {
                call_method(t, id(t, w) as *mut Expression, string_view::of(c"indexOf"), {
                    *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::string(cg)]),
                    );
                    t_2.live()
                }) as *mut Expression
            } else {
                member(t, id(t, w) as *mut Expression, string_view::of(c"length")) as *mut Expression
            }
        }
    };
    let guarded_use = try_(
        t,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
            initializer_list::of(&[expr_stmt(t, use_) as *mut Statement]),
        ))
        .0,
        Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
    ) as *mut Statement;
    if !Random::chance(r, Tunable::call(WRAPPER_CHAIN_OPTIMIZE_CHANCE.p())) {
        push(out, guarded_use);
        return true;
    }
    // The consumer inside a function the optimizing compiler gets to see
    // (the chain is a constant to it).
    let f = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            f,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[guarded_use]),
            ))
            .0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, f, JsType::Function, false);
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, f) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            call(
                t,
                id(t, f) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        ),
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"OptimizeFunctionOnNextCall"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, f) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(
        out,
        CodeGen::stmt(
            cg,
            call(
                t,
                id(t, f) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        ),
    );
    true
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
    Tunable::construct(MANY_PROPERTIES_MAX_COUNT.p(), string_view::of(c"generators.ManyProperties.max_count"), 2e03, 1.0, 1e05, string_view::of(c"most properties added (counts are drawn around V8's limits: 1020 descriptors, 1024 fast properties, the dictionary-mode and large-object thresholds)"));
}

/// A loop that gives an object N distinct property names, with N drawn around
/// the points where V8 changes representation (1020 descriptors, 1024 fast
/// properties, dictionary mode beyond, literal boilerplates with ever new
/// names). The name is built from the loop counter, so every iteration brings
/// a name the object has not seen.
pub unsafe fn gen_many_properties(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let o = Builder::fresh_name((*ctx).builder, string_view::of(c"obj"));
    let i = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    let count = *min::<f64>(
        (GEN_MANY_PROPERTIES_COUNTS.p() as *const f64).add(Random::index(r, rt::len(GEN_MANY_PROPERTIES_COUNTS.p()))),
        &(Tunable::as_int(MANY_PROPERTIES_MAX_COUNT.p()) as f64),
    );
    // "p" + i
    let name =
        binary(t, BinaryOp::Add, str_(t, CodeGen::property_name(cg)) as *mut Expression, id(t, i) as *mut Expression)
            as *mut Expression;
    let value: *mut Expression =
        if Random::coin(r) { id(t, i) as *mut Expression } else { CodeGen::value(cg, JsType::Unknown, 1) };
    let step: *mut Statement = match Random::index(r, 3) {
        0 => {
            // obj["p" + i] = v
            expr_stmt(
                t,
                assign(t, index(t, id(t, o) as *mut Expression, name) as *mut Expression, value, AssignOp::Assign)
                    as *mut Expression,
            ) as *mut Statement
        }
        1 => {
            // Object.defineProperty(obj, "p" + i, {value: v,
            // configurable/enumerable/writable at random})
            expr_stmt(
                t,
                call_method(
                    t,
                    id(t, string_view::of(c"Object")) as *mut Expression,
                    string_view::of(c"defineProperty"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            id(t, o) as *mut Expression,
                            name,
                            object(
                                t,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                    initializer_list::of(&[
                                        prop(t, string_view::of(c"value"), value) as *mut Node,
                                        prop(
                                            t,
                                            string_view::of(c"configurable"),
                                            bool_(t, Random::coin(r)) as *mut Expression,
                                        ) as *mut Node,
                                        prop(
                                            t,
                                            string_view::of(c"enumerable"),
                                            bool_(t, Random::coin(r)) as *mut Expression,
                                        ) as *mut Node,
                                        prop(
                                            t,
                                            string_view::of(c"writable"),
                                            bool_(t, Random::coin(r)) as *mut Expression,
                                        ) as *mut Node,
                                    ]),
                                ))
                                .0,
                            ) as *mut Expression,
                        ]),
                    ))
                    .0,
                ) as *mut Expression,
            ) as *mut Statement
        }
        _ => {
            // eval("({" + ("p" + i) + ": 1})"): a literal with a name the parser has
            // never seen
            let text = binary(
                t,
                BinaryOp::Add,
                binary(t, BinaryOp::Add, str_(t, string_view::of(c"({")) as *mut Expression, name) as *mut Expression,
                str_(t, string_view::of(c": 1})")) as *mut Expression,
            ) as *mut Expression;
            expr_stmt(
                t,
                assign(
                    t,
                    id(t, o) as *mut Expression,
                    call(
                        t,
                        id(t, string_view::of(c"eval")) as *mut Expression,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[text]),
                        ))
                        .0,
                    ) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement
        }
    };
    push(out, let_(t, o, CodeGen::object_like(cg)) as *mut Statement);
    GenContext::declare(ctx, o, JsType::Object, false);
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, count) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[step]),
                ))
                .0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    // Then use the result: a new literal (fresh boilerplate next to the full
    // caches), a property count or a key walk.
    match Random::index(r, 3) {
        0 => {
            push(out, CodeGen::declare(cg, CodeGen::object_literal(cg, 1), JsType::Object, string_view::of(c"obj")));
        }
        1 => {
            push(
                out,
                CodeGen::declare(
                    cg,
                    member(
                        t,
                        call_method(
                            t,
                            id(t, string_view::of(c"Object")) as *mut Expression,
                            string_view::of(c"keys"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[id(t, o) as *mut Expression]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                        string_view::of(c"length"),
                    ) as *mut Expression,
                    JsType::Number,
                    string_view::of(c"v"),
                ),
            );
        }
        _ => {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        CodeGen::property(cg, id(t, o) as *mut Expression),
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
    }
    true
}

pub static GEN_MANY_PROPERTIES_COUNTS: rt::Const<[f64; 13]> =
    rt::Const::new([8.0, 32.0, 127.0, 128.0, 129.0, 1e03, 1019.0, 1.02e03, 1021.0, 1024.0, 1025.0, 1.1e03, 2e03]);

pub static RETURN_OVERRIDE_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_max_members() {
    Tunable::construct(
        RETURN_OVERRIDE_MAX_MEMBERS.p(),
        string_view::of(c"generators.ReturnOverride.max_members"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most fields and methods the derived class installs on the receiver"),
    );
}

pub static RETURN_OVERRIDE_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_private_chance() {
    Tunable::construct(
        RETURN_OVERRIDE_PRIVATE_CHANCE.p(),
        string_view::of(c"generators.ReturnOverride.private_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a member is a private (#name) field or method rather than a public field"),
    );
}

pub static RETURN_OVERRIDE_MAX_RECEIVERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_max_receivers() {
    Tunable::construct(
        RETURN_OVERRIDE_MAX_RECEIVERS.p(),
        string_view::of(c"generators.ReturnOverride.max_receivers"),
        4.0,
        1.0,
        32.0,
        string_view::of(c"most receivers the class is applied to"),
    );
}

pub static RETURN_OVERRIDE_REPEAT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_repeat() {
    Tunable::construct(
        RETURN_OVERRIDE_REPEAT.p(),
        string_view::of(c"generators.ReturnOverride.repeat"),
        2e01,
        1.0,
        1e03,
        string_view::of(c"iterations of the loop that applies the class and its accessors to the receivers"),
    );
}

pub static RETURN_OVERRIDE_DISCOVERED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_discovered_chance() {
    Tunable::construct(RETURN_OVERRIDE_DISCOVERED_CHANCE.p(), string_view::of(c"generators.ReturnOverride.discovered_chance"), 0.35, 0.0, 1.0, string_view::of(c"probability that a receiver is an object produced by the target's own API (DiscoveredValue) rather than one of the generic kinds"));
}

/// A derived class whose base constructor returns its argument, so that the
/// derived class's fields and private members are installed on that argument
/// (a function, an array, a proxy, an API object, ...). Static methods give
/// the program access to the private members afterwards.
pub unsafe fn gen_return_override(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let base = Builder::fresh_name((*ctx).builder, string_view::of(c"B"));
    let cls = Builder::fresh_name((*ctx).builder, string_view::of(c"D"));
    let arg = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        base_body =
            vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
                return_(t, id(t, arg) as *mut Expression) as *mut Statement
            ]))
    );
    let base_ctor = class_method(
        t,
        string_view::of(c"constructor"),
        function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[arg]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut base_body)).0,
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
            std::ptr::null_mut::<Expression>(),
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                base_ctor as *mut Node,
            ])))
            .0,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, base, JsType::Class, false);
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    (*nested).syntax.strict = true;
    (*nested).syntax.in_method = true;
    let mut inner = CodeGen::new(nested);
    // A field initializer has no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let mut field_cg = CodeGen::new(field_ctx);
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, members = vector::<*mut Node, allocator<*mut Node>>::new());
    rt::scoped!(vector<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>, accessors = vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::new());
    let param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
    let vparam = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
    let n: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(RETURN_OVERRIDE_MAX_MEMBERS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..n {
        let pname = Builder::fresh_name((*ctx).builder, string_view::of(c"p"));
        if !Random::chance(r, Tunable::call(RETURN_OVERRIDE_PRIVATE_CHANCE.p())) {
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut members,
                class_field(t, pname, CodeGen::value(&raw mut field_cg, JsType::Unknown, 1), false) as *mut Node,
            );
            continue;
        }
        if Random::chance(r, 0.25) {
            // #m() { return v; }  static call(o) { return o.#m(); }
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                mbody =
                    vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(
                        &[return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement]
                    ))
            );
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut members,
                class_method_expression(
                    t,
                    private_id(t, pname) as *mut Expression,
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut mbody))
                            .0,
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                ) as *mut Node,
            );
            let call = Builder::fresh_name((*ctx).builder, string_view::of(c"call"));
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                cbody = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[return_(
                        t,
                        ast_builder::call(
                            t,
                            private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression,
                            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0
                        ) as *mut Expression
                    ) as *mut Statement])
                )
            );
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut members,
                class_method(
                    t,
                    call,
                    function(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                            initializer_list::of(&[param]),
                        ))
                        .0,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut cbody))
                            .0,
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    true,
                ) as *mut Node,
            );
            vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::push_back_move_4(
                &raw mut accessors,
                &mut GenReturnOverrideAccessor { name: call, arity: 1 },
            );
            continue;
        }
        // #p = v;  static get(o) { return o.#p; }  static set(o, v) { o.#p = v; }
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_field_expression(
                t,
                private_id(t, pname) as *mut Expression,
                CodeGen::value(&raw mut field_cg, JsType::Unknown, 1),
                false,
            ) as *mut Node,
        );
        let get = Builder::fresh_name((*ctx).builder, string_view::of(c"get"));
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            gbody =
                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
                    return_(t, private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression)
                        as *mut Statement
                ]))
        );
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_method(
                t,
                get,
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[param]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut gbody)).0,
                    false,
                    false,
                ),
                MethodKind::Method,
                true,
            ) as *mut Node,
        );
        vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::push_back_move_4(
            &raw mut accessors,
            &mut GenReturnOverrideAccessor { name: get, arity: 1 },
        );
        let set = Builder::fresh_name((*ctx).builder, string_view::of(c"set"));
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            sbody =
                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
                    expr_stmt(
                        t,
                        assign(
                            t,
                            private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression,
                            id(t, vparam) as *mut Expression,
                            AssignOp::Assign
                        ) as *mut Expression
                    ) as *mut Statement
                ]))
        );
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_method(
                t,
                set,
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[param, vparam]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut sbody)).0,
                    false,
                    false,
                ),
                MethodKind::Method,
                true,
            ) as *mut Node,
        );
        vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::push_back_move_4(
            &raw mut accessors,
            &mut GenReturnOverrideAccessor { name: set, arity: 2 },
        );
    }
    push(
        out,
        class_decl(
            t,
            cls,
            id(t, base) as *mut Expression,
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, cls, JsType::Class, false);
    rt::scoped!(vector<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>, receivers = vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::new());
    let nr: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(RETURN_OVERRIDE_MAX_RECEIVERS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..nr {
        let mut source: *const DiscoveredApi = std::ptr::null::<DiscoveredApi>();
        // Objects of the embedder's own kinds first (discovered_value), then
        // the generic kinds; case 5 is discovered_value too, for sessions
        // without introspection it falls through to a plain object.
        let kind: i32 = if Random::chance(r, Tunable::call(RETURN_OVERRIDE_DISCOVERED_CHANCE.p())) {
            5
        } else {
            Random::index(r, 10) as i32
        };
        let mut receiver: *mut Expression;
        match kind {
            0 => {
                receiver = CodeGen::variable(cg, JsType::Unknown) as *mut Expression;
            }
            1 => {
                receiver = CodeGen::callable(cg);
            }
            2 => {
                receiver = make(
                    t,
                    id(t, string_view::of(c"Proxy")) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            CodeGen::object_like(cg),
                            object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0)
                                as *mut Expression,
                        ]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            3 => {
                receiver = CodeGen::construct(cg, JsType::Unknown);
            }
            4 => {
                receiver = id(t, string_view::of(c"globalThis")) as *mut Expression;
            }
            5 => {
                // An object of the embedder's own kinds (see discovered_value).
                receiver = discovered_value(ctx, cg, &raw mut source);
                if receiver.is_null() {
                    receiver = CodeGen::object_like(cg);
                }
            }
            6 => {
                // A function that already carries own properties:
                // Object.assign(f, {p: v}).
                receiver = call_method(
                    t,
                    id(t, string_view::of(c"Object")) as *mut Expression,
                    string_view::of(c"assign"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            CodeGen::callable(cg),
                            object(
                                t,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                                    initializer_list::of(&[prop(
                                        t,
                                        *vector::<string_view, allocator<string_view>>::index(
                                            Environment::property_names((*ctx).env),
                                            Random::index(r, 12),
                                        ),
                                        CodeGen::value(cg, JsType::Unknown, 1),
                                    ) as *mut Node]),
                                ))
                                .0,
                            ) as *mut Expression,
                        ]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            7 => {
                // A function made by the Function constructor, sloppy or strict:
                // new Function("'use strict'") has a map of its own.
                receiver = make(
                    t,
                    id(t, string_view::of(c"Function")) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[str_(
                            t,
                            if Random::coin(r) {
                                string_view::of(c"'use strict'")
                            } else {
                                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
                            },
                        ) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            8 => {
                // The same, constructed with a foreign new.target (a visible
                // class, or a builtin): its prototype is taken from there, so
                // the function gets a map of yet another shape.
                let mut new_target = CodeGen::variable(cg, JsType::Class) as *mut Expression;
                if new_target.is_null() {
                    new_target = id(
                        t,
                        string_view::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8>::of(&[
                                c"Object".as_ptr(),
                                c"Array".as_ptr(),
                                c"Proxy".as_ptr(),
                                c"Map".as_ptr(),
                                c"Error".as_ptr(),
                                c"Promise".as_ptr(),
                            ]),
                        )),
                    ) as *mut Expression;
                }
                receiver = call_method(
                    t,
                    id(t, string_view::of(c"Reflect")) as *mut Expression,
                    string_view::of(c"construct"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            id(t, string_view::of(c"Function")) as *mut Expression,
                            array(
                                t,
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[str_(
                                            t,
                                            if Random::coin(r) {
                                                string_view::of(c"'use strict'")
                                            } else {
                                                string_view {
                                                    __data: rt::EMPTY.as_ptr(),
                                                    __size: 0,
                                                    _of: std::marker::PhantomData,
                                                }
                                            },
                                        )
                                            as *mut Expression]),
                                    ),
                                )
                                .0,
                            ) as *mut Expression,
                            new_target,
                        ]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            _ => {
                receiver = CodeGen::object_like(cg);
            }
        }
        if !receiver.is_null() {
            vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::push_back_move(
                &raw mut receivers,
                GenReturnOverrideReceiver { value: receiver, source },
            );
        }
    }
    // for (let i = 0; i < repeat; i++) { try { new D(r); D.get(r); D.set(r, v); }
    // catch (e) {} ... }
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        loop_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let guarded = move |e: *mut Expression| {
        try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[expr_stmt(t, e) as *mut Statement]),
            ))
            .0,
            Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        )
    };
    let accessors = &raw mut accessors;
    let accessor_calls = move |rv: string_view, steps: *mut vector<*mut Statement, allocator<*mut Statement>>| {
        for a in rt::each(
            vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::begin_mut(accessors).__i,
            vector::<GenReturnOverrideAccessor, allocator<GenReturnOverrideAccessor>>::end_mut(accessors).__i,
        ) {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                args = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, rv) as *mut Expression])
                )
            );
            if (*a).arity > 1 {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut args,
                    CodeGen::value(cg, JsType::Unknown, 1),
                );
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                steps,
                guarded(call_method(
                    t,
                    id(t, cls) as *mut Expression,
                    (*a).name,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                ) as *mut Expression) as *mut Statement,
            );
        }
    };
    for receiver in rt::each(
        vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::begin_mut(&raw mut receivers).__i,
        vector::<GenReturnOverrideReceiver, allocator<GenReturnOverrideReceiver>>::end_mut(&raw mut receivers).__i,
    ) {
        let rv = Builder::fresh_name((*ctx).builder, string_view::of(c"r"));
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut loop_body,
            let_(t, rv, std::ptr::null_mut::<Expression>()) as *mut Statement,
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut loop_body,
            guarded(assign(t, id(t, rv) as *mut Expression, (*receiver).value, AssignOp::Assign) as *mut Expression)
                as *mut Statement,
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut loop_body,
            guarded(make(
                t,
                id(t, cls) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, rv) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression) as *mut Statement,
        );
        accessor_calls(rv, &raw mut loop_body);
        // Hand the object to the embedder in between (an API that changes
        // its state, say) and read the members back afterwards; twice, so
        // that a state can be left and entered again.
        let rounds = Random::index(r, 3) as i32;
        for _ in 0..rounds {
            let embedder = discovered_call_on(ctx, cg, id(t, rv) as *mut Expression, (*receiver).source);
            if embedder.is_null() {
                break;
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut loop_body,
                guarded(embedder) as *mut Statement,
            );
            accessor_calls(rv, &raw mut loop_body);
        }
    }
    let i = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    let repeat = Random::range(r, 1, Tunable::as_int(RETURN_OVERRIDE_REPEAT.p()) as isize) as f64;
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, repeat) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut loop_body)).0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    true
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
    pub value: *mut Expression,
    /// the API it came from, if any
    pub source: *const DiscoveredApi,
}

// --- General Code Patterns
// ------------------------------------------------------

pub static ARROW_STORE_GC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_gc_chance() {
    Tunable::construct(
        ARROW_STORE_GC_CHANCE.p(),
        string_view::of(c"generators.ArrowStore.gc_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to do GC"),
    );
}

pub static ARROW_STORE_ARGUMENTS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_arguments_chance() {
    Tunable::construct(
        ARROW_STORE_ARGUMENTS_CHANCE.p(),
        string_view::of(c"generators.ArrowStore.arguments_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"chance to reference arguments"),
    );
}

pub unsafe fn gen_arrow_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        f_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let num_locals = Random::range(r, 1, 4) as i32;
    vector::<*mut Statement, allocator<*mut Statement>>::reserve(&raw mut f_body, num_locals as usize);
    for _ in 0..num_locals {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut f_body,
            CodeGen::declare(
                &raw mut f_cg,
                CodeGen::value(&raw mut f_cg, JsType::Unknown, 0),
                JsType::Unknown,
                string_view::of(c"v"),
            ),
        );
    }
    let arrow_body = CodeGen::expression(&raw mut f_cg, 2);
    let arrow = ast_builder::arrow(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
            initializer_list::of(&[return_(t, arrow_body) as *mut Statement]),
        ))
        .0,
        false,
    ) as *mut Expression;
    let arrow_name = Builder::fresh_name((*f_ctx).builder, string_view::of(c"arrow"));
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut f_body,
        let_(t, arrow_name, arrow) as *mut Statement,
    );
    let result_name = Builder::fresh_name((*f_ctx).builder, string_view::of(c"res"));
    let mut call_arrow = call(
        t,
        id(t, arrow_name) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
    ) as *mut Expression;
    if Random::chance(r, 0.5) {
        let wrap_name = Builder::fresh_name((*f_ctx).builder, string_view::of(c"wrap"));
        let p = Builder::fresh_name((*f_ctx).builder, string_view::of(c"p"));
        let mut call_stmt = return_(
            t,
            call(
                t,
                id(t, p) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
        ) as *mut Statement;
        if Random::chance(r, 0.5) {
            call_stmt = try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[call_stmt]),
                ))
                .0,
                string_view::of(c"e"),
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement;
        }
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut f_body,
            function_decl(
                t,
                wrap_name,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::of(&[p]),
                ))
                .0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[call_stmt]),
                ))
                .0,
                false,
                false,
            ) as *mut Statement,
        );
        call_arrow = call(
            t,
            id(t, wrap_name) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[id(t, arrow_name) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression;
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut f_body,
        let_(t, result_name, call_arrow) as *mut Statement,
    );
    GenContext::declare(f_ctx, result_name, JsType::Unknown, false);
    let num_ops = Random::range(r, 1, 4) as i32;
    for _ in 0..num_ops {
        if Random::chance(r, 0.3) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut f_body,
                CodeGen::stmt(
                    &raw mut f_cg,
                    binary(
                        t,
                        CodeGen::random_binary_op(r),
                        id(t, result_name) as *mut Expression,
                        CodeGen::value(&raw mut f_cg, JsType::Unknown, 0),
                    ) as *mut Expression,
                ),
            );
        } else if Random::chance(r, 0.5) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut f_body,
                CodeGen::stmt(
                    &raw mut f_cg,
                    assign(t, CodeGen::target(&raw mut f_cg), id(t, result_name) as *mut Expression, AssignOp::Assign)
                        as *mut Expression,
                ),
            );
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut f_body,
                CodeGen::stmt(
                    &raw mut f_cg,
                    CodeGen::call_with_arguments(&raw mut f_cg, id(t, result_name) as *mut Expression, 2)
                        as *mut Expression,
                ),
            );
        }
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut f_body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 0)) as *mut Statement,
    );
    let f_name = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            f_name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut f_body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    let call_f = CodeGen::stmt(
        cg,
        call(
            t,
            id(t, f_name) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ) as *mut Expression,
    );
    if Random::chance(r, 0.5) {
        push(
            out,
            counted_loop(
                t,
                Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
                num(t, loop_count(r)) as *mut Expression,
                call_f,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::of(c"PrepareFunctionForOptimization"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, f_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
        push(out, call_f);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    string_view::of(c"OptimizeFunctionOnNextCall"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, f_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
        push(out, call_f);
    }
    true
}

pub static DYNAMIC_FUNCTION_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_strict_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_STRICT_CHANCE.p(),
        string_view::of(c"generators.DynamicFunctionTransition.strict_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to emit strict mode"),
    );
}

pub static DYNAMIC_FUNCTION_REFLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_reflect_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_REFLECT_CHANCE.p(),
        string_view::of(c"generators.DynamicFunctionTransition.reflect_construct_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Reflect.construct makes the function"),
    );
}

pub static DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_new_target_value_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p(),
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
    Tunable::construct(
        DYNAMIC_FUNCTION_NEW_CHANCE.p(),
        string_view::of(c"generators.DynamicFunctionTransition.new_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of new Function(...) rather than Function(...)"),
    );
}

pub static DYNAMIC_FUNCTION_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_class_chance() {
    Tunable::construct(DYNAMIC_FUNCTION_CLASS_CHANCE.p(), string_view::of(c"generators.DynamicFunctionTransition.class_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability of a derived class whose base constructor returns the function, rather than stores to the function"));
}

pub static DYNAMIC_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_fields() {
    Tunable::construct(
        DYNAMIC_FUNCTION_MAX_FIELDS.p(),
        string_view::of(c"generators.DynamicFunctionTransition.max_fields"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most fields of the derived class"),
    );
}

pub static DYNAMIC_FUNCTION_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_stores() {
    Tunable::construct(
        DYNAMIC_FUNCTION_MAX_STORES.p(),
        string_view::of(c"generators.DynamicFunctionTransition.max_stores"),
        4.0,
        1.0,
        64.0,
        string_view::of(c"most property stores to the function"),
    );
}

pub unsafe fn gen_dynamic_function_transition(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let mut body = CodeGen::string(cg);
    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_STRICT_CHANCE.p())) {
        body = binary(t, BinaryOp::Add, str_(t, string_view::of(c"'use strict'; ")) as *mut Expression, body)
            as *mut Expression;
    }
    let func_ctor: *mut Expression = if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_REFLECT_CHANCE.p())) {
        call_method(
            t,
            id(t, string_view::of(c"Reflect")) as *mut Expression,
            string_view::of(c"construct"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[
                    id(t, string_view::of(c"Function")) as *mut Expression,
                    array(
                        t,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[body]),
                        ))
                        .0,
                    ) as *mut Expression,
                    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p())) {
                        CodeGen::value(cg, JsType::Unknown, 0)
                    } else {
                        id(t, string_view::of(c"Proxy")) as *mut Expression
                    },
                ]),
            ))
            .0,
        ) as *mut Expression
    } else if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_NEW_CHANCE.p())) {
        make(
            t,
            id(t, string_view::of(c"Function")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[body]),
            ))
            .0,
        ) as *mut Expression
    } else {
        call(
            t,
            id(t, string_view::of(c"Function")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[body]),
            ))
            .0,
        ) as *mut Expression
    };
    let fn_name = Builder::fresh_name((*ctx).builder, string_view::of(c"dynFn"));
    push(out, let_(t, fn_name, func_ctor) as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_CLASS_CHANCE.p())) {
        let base_name = Builder::fresh_name((*ctx).builder, string_view::of(c"Base"));
        let o_param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        let base_ctor = function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[o_param]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[return_(t, id(t, fn_name) as *mut Expression) as *mut Statement]),
            ))
            .0,
            false,
            false,
        );
        let base_ctor_method =
            class_method(t, string_view::of(c"constructor"), base_ctor, MethodKind::Constructor, false) as *mut Node;
        push(
            out,
            class_decl(
                t,
                base_name,
                std::ptr::null_mut::<Expression>(),
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                    initializer_list::of(&[base_ctor_method]),
                ))
                .0,
            ) as *mut Statement,
        );
        let def_name = Builder::fresh_name((*ctx).builder, string_view::of(c"Derived"));
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            class_members = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        let num_fields = Random::range(r, 0, Tunable::as_int(DYNAMIC_FUNCTION_MAX_FIELDS.p()) as isize) as i32;
        // A field initializer is strict code without `arguments`.
        rt::object!(GenContext, field_ctx = class_field_context(ctx));
        let mut fcg = CodeGen::new(field_ctx);
        for _ in 0..num_fields {
            // A class field named "constructor" is a syntax_error.
            let mut field = CodeGen::property_name(cg);
            if eq(field, string_view::of(c"constructor")) {
                field = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
            }
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut class_members,
                class_field_expression(
                    t,
                    str_(t, field) as *mut Expression,
                    CodeGen::value(&raw mut fcg, JsType::Unknown, 0),
                    false,
                ) as *mut Node,
            );
        }
        push(
            out,
            class_decl(
                t,
                def_name,
                id(t, base_name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut class_members)).0,
            ) as *mut Statement,
        );
        let create_derived = CodeGen::stmt(
            cg,
            make(
                t,
                id(t, def_name) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 0)]),
                ))
                .0,
            ) as *mut Expression,
        );
        push(
            out,
            counted_loop(
                t,
                Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
                num(t, loop_count(r)) as *mut Expression,
                create_derived,
            ) as *mut Statement,
        );
    } else {
        let num_props = Random::range(r, 1, Tunable::as_int(DYNAMIC_FUNCTION_MAX_STORES.p()) as isize) as i32;
        for _ in 0..num_props {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        CodeGen::property(cg, id(t, fn_name) as *mut Expression),
                        CodeGen::value(cg, JsType::Unknown, 0),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        let call_fn = CodeGen::stmt(
            cg,
            CodeGen::call_with_arguments(cg, id(t, fn_name) as *mut Expression, 2) as *mut Expression,
        );
        push(
            out,
            counted_loop(
                t,
                Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
                num(t, loop_count(r)) as *mut Expression,
                call_fn,
            ) as *mut Statement,
        );
    }
    true
}

pub static CROSS_CONTEXT_PRIVATE_STORE_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_cross_context_private_store_loop_chance() {
    Tunable::construct(
        CROSS_CONTEXT_PRIVATE_STORE_LOOP_CHANCE.p(),
        string_view::of(c"generators.CrossContextPrivateStore.loop_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"chance to wrap in a loop"),
    );
}

pub static CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_cross_context_private_store_access_checked_chance() {
    Tunable::construct(
        CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE.p(),
        string_view::of(c"generators.CrossContextPrivateStore.access_checked_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"chance to use access-checked receiver"),
    );
}

pub unsafe fn gen_cross_context_private_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let cls_name = Builder::fresh_name((*ctx).builder, string_view::of(c"PrivClass"));
    rt::scoped!(vector<*mut Node, allocator<*mut Node>>, members = vector::<*mut Node, allocator<*mut Node>>::new());
    let num_fields = Random::range(r, 1, 4) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, private_names = vector::<string_view, allocator<string_view>>::new());
    // Class bodies are strict, and field initializers have no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let mut fcg = CodeGen::new(field_ctx);
    rt::object!(GenContext, method_ctx = class_method_context(ctx));
    let mut mcg = CodeGen::new(method_ctx);
    for _ in 0..num_fields {
        let p_name = Builder::fresh_name((*ctx).builder, string_view::of(c"p"));
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut private_names, p_name);
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_field_expression(
                t,
                private_id(t, p_name) as *mut Expression,
                CodeGen::value(&raw mut fcg, JsType::Unknown, 0),
                false,
            ) as *mut Node,
        );
    }
    let num_methods = Random::range(r, 1, 3) as i32;
    rt::scoped!(vector<string_view, allocator<string_view>>, method_names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..num_methods {
        let m_name = Builder::fresh_name((*ctx).builder, string_view::of(c"m"));
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut method_names, m_name);
        let obj_param = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        let val_param = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
        let p_name = *Random::pick_mut::<string_view>(r, &raw mut private_names);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let target_obj: *mut Expression =
            if Random::chance(r, 0.5) { id(t, obj_param) as *mut Expression } else { this_(t) as *mut Expression };
        if Random::chance(r, 0.5) {
            let assign = expr_stmt(
                t,
                ast_builder::assign(
                    t,
                    private_member(t, target_obj, p_name) as *mut Expression,
                    id(t, val_param) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement;
            if Random::chance(r, 0.5) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut body,
                    try_(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[assign]),
                        ))
                        .0,
                        string_view::of(c"e"),
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                    ) as *mut Statement,
                );
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut body, assign);
            }
        } else {
            let ret_ = return_(t, private_member(t, target_obj, p_name) as *mut Expression) as *mut Statement;
            if Random::chance(r, 0.5) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut body,
                    try_(
                        t,
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[ret_]),
                        ))
                        .0,
                        string_view::of(c"e"),
                        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[
                                return_(t, CodeGen::value(&raw mut mcg, JsType::Unknown, 0)) as *mut Statement
                            ]),
                        ))
                        .0,
                        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                    ) as *mut Statement,
                );
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut body, ret_);
            }
        }
        vector::<*mut Node, allocator<*mut Node>>::push_back_move(
            &raw mut members,
            class_method(
                t,
                m_name,
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[obj_param, val_param]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                    false,
                    false,
                ),
                MethodKind::Method,
                Random::chance(r, 0.5),
            ) as *mut Node,
        );
    }
    let mut base_expr: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, 0.5) {
        let base_name = Builder::fresh_name((*ctx).builder, string_view::of(c"Base"));
        let base_o = Builder::fresh_name((*ctx).builder, string_view::of(c"o"));
        let base_ctor = function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                initializer_list::of(&[base_o]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[if Random::chance(r, 0.5) {
                    return_(t, id(t, base_o) as *mut Expression)
                } else {
                    return_(t, CodeGen::object_literal(&raw mut mcg, 0))
                } as *mut Statement]),
            ))
            .0,
            false,
            false,
        );
        let base_ctor_method =
            class_method(t, string_view::of(c"constructor"), base_ctor, MethodKind::Constructor, false) as *mut Node;
        push(
            out,
            class_decl(
                t,
                base_name,
                std::ptr::null_mut::<Expression>(),
                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(
                    initializer_list::of(&[base_ctor_method]),
                ))
                .0,
            ) as *mut Statement,
        );
        base_expr = id(t, base_name) as *mut Expression;
    }
    push(
        out,
        class_decl(
            t,
            cls_name,
            base_expr,
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut members)).0,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, cls_name, JsType::Class, false);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        loop_body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let rec_name = Builder::fresh_name((*ctx).builder, string_view::of(c"rec"));
    let rec_type = Random::range(r, 0, 8) as i32;
    let mut receiver: *mut Expression;
    if rec_type == 0 {
        receiver = call_method(
            t,
            member(t, id(t, string_view::of(c"d8")) as *mut Expression, string_view::of(c"test")) as *mut Expression,
            string_view::of(c"createAccessCheckedObject"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[bool_(t, Random::chance(r, 0.5)) as *mut Expression]),
            ))
            .0,
        ) as *mut Expression;
    } else if rec_type == 1 {
        receiver = make(
            t,
            id(t, string_view::of(c"Proxy")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::object_literal(cg, 0), CodeGen::object_literal(cg, 0)]),
            ))
            .0,
        ) as *mut Expression;
    } else if rec_type == 2 {
        receiver = CodeGen::object_like(cg);
        if receiver.is_null() {
            receiver = CodeGen::object_literal(cg, 0);
        }
    } else if rec_type == 3 {
        receiver = make(
            t,
            id(t, cls_name) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 0)]),
            ))
            .0,
        ) as *mut Expression;
    } else if rec_type == 4 {
        receiver = CodeGen::array_literal(cg, 0);
    } else if rec_type == 5 {
        receiver = CodeGen::string(cg);
    } else if rec_type == 6 {
        receiver = CodeGen::number(cg);
    } else {
        receiver = CodeGen::value(cg, JsType::Unknown, 0);
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut loop_body,
        let_(t, rec_name, receiver) as *mut Statement,
    );
    if Random::chance(r, 0.5) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut loop_body,
            CodeGen::stmt(
                cg,
                make(
                    t,
                    id(t, cls_name) as *mut Expression,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[id(t, rec_name) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
    }
    let num_calls = Random::range(r, 1, 4) as i32;
    for _ in 0..num_calls {
        let m = *Random::pick_mut::<string_view>(r, &raw mut method_names);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut loop_body,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, cls_name) as *mut Expression,
                    m,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[
                            id(t, rec_name) as *mut Expression,
                            CodeGen::value(cg, JsType::Unknown, 0),
                        ]),
                    ))
                    .0,
                ) as *mut Expression,
            ),
        );
    }
    push(
        out,
        counted_loop(
            t,
            Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
            num(t, loop_count(r)) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut loop_body)).0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

/// `{ using x = <disposable, null or undefined>; ... }`: see
/// generators/values_generators.cc.
pub unsafe fn gen_using_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ false)
}

pub unsafe fn gen_await_using_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ true)
}

pub static RAW_THROW_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_condition_chance() {
    Tunable::construct(
        RAW_THROW_CONDITION_CHANCE.p(),
        string_view::of(c"generators.RawThrow.condition_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to wrap throw in an if statement"),
    );
}

pub static RAW_THROW_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_runtime_condition_chance() {
    Tunable::construct(
        RAW_THROW_RUNTIME_CONDITION_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let th = throw(t, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Statement;
    if Random::chance(r, Tunable::call(RAW_THROW_CONDITION_CHANCE.p())) {
        let mut condition: *mut Expression;
        if Random::chance(r, Tunable::call(RAW_THROW_RUNTIME_CONDITION_CHANCE.p())) {
            condition = CodeGen::variable(cg, JsType::Boolean) as *mut Expression;
            if condition.is_null() {
                condition = CodeGen::condition(cg, 1);
            }
            if Random::coin(r) {
                condition = unary(t, UnaryOp::Not, condition) as *mut Expression;
            }
        } else {
            condition = CodeGen::boolean(cg);
        }
        push(out, if_(t, condition, th, std::ptr::null_mut::<Statement>()) as *mut Statement);
    } else {
        push(out, th);
    }
    true
}

pub unsafe fn gen_new_target_expr(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    push(
        out,
        let_(t, Builder::fresh_name((*ctx).builder, string_view::of(c"nt")), new_target(t) as *mut Expression)
            as *mut Statement,
    );
    true
}

pub static WORKER_TERMINATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_worker_terminate_chance() {
    Tunable::construct(
        WORKER_TERMINATE_CHANCE.p(),
        string_view::of(c"generators.WorkerSpawn.terminate_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"chance to terminate the worker immediately"),
    );
}

pub unsafe fn gen_worker_spawn(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let w_name = Builder::fresh_name((*ctx).builder, string_view::of(c"w"));
    let worker_src = str_(t, string_view::of(c"onmessage = function(e) { postMessage(e.data); }")) as *mut Expression;
    let worker_opts = object(
        t,
        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
            prop(t, string_view::of(c"type"), str_(t, string_view::of(c"string")) as *mut Expression) as *mut Node,
        ])))
        .0,
    ) as *mut Expression;
    push(
        out,
        let_(
            t,
            w_name,
            make(
                t,
                id(t, string_view::of(c"Worker")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[worker_src, worker_opts]),
                ))
                .0,
            ) as *mut Expression,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, w_name, JsType::Unknown, false);
    push(
        out,
        CodeGen::stmt(
            cg,
            call_method(
                t,
                id(t, w_name) as *mut Expression,
                string_view::of(c"postMessage"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::value(cg, JsType::Unknown, 1)]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    if Random::chance(r, Tunable::call(WORKER_TERMINATE_CHANCE.p())) {
        push(
            out,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, w_name) as *mut Expression,
                    string_view::of(c"terminate"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression,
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

        if Random::coin(r) {
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call_method(
                        t,
                        id(t, w_name) as *mut Expression,
                        string_view::of(c"getMessage"),
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        push(
            out,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, w_name) as *mut Expression,
                    string_view::of(c"terminate"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ) as *mut Expression,
            ),
        );
    }
    true
}

impl GeneratorSet {
    // --- GeneratorSet
    // -----------------------------------------------------------------

    /// All built-in generators with default weights.
    pub unsafe fn create_default() -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, set = make_unique::<Self, unique_ptr<Self, default_delete<Self>>>(Self::new()));
        let add = CreateDefaultClosure { set: &raw mut set };
        // Values.
        CreateDefaultClosure::call(
            &raw const add,
            c"IntegerDecl".as_ptr(),
            c"let v = <integer>".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_integer_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"FloatDecl".as_ptr(),
            c"let v = <number>".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_float_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"StringDecl".as_ptr(),
            c"let s = <string>".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"BooleanDecl".as_ptr(),
            c"let b = <boolean>".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_boolean_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"BigIntDecl".as_ptr(),
            c"let n = <bigint>".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_bigint_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"RegExpDecl".as_ptr(),
            c"let re = /.../".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_regexp_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"NullishDecl".as_ptr(),
            c"let v = null | undefined".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_nullish_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"UninitializedDecl".as_ptr(),
            c"let v; with a number type guess, maybe if (c) v = n".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_uninitialized_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"SymbolDecl".as_ptr(),
            c"let sym = Symbol(...)".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_symbol_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ArrayDecl".as_ptr(),
            c"let arr = [...]".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_array_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ObjectDecl".as_ptr(),
            c"let obj = {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_object_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ConstructDecl".as_ptr(),
            c"let o = new Builtin(...)".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TypedArrayDecl".as_ptr(),
            c"let ta = new XArray(...)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ComputedDecl".as_ptr(),
            c"let v = <expression>".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_computed_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TemplateDecl".as_ptr(),
            c"let s = `...${}...`".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_template_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Destructuring".as_ptr(),
            c"let {a, b} = obj / let [x, y] = arr".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_destructuring),
        );
        // Functions and classes.
        CreateDefaultClosure::call(
            &raw const add,
            c"FunctionDecl".as_ptr(),
            c"function f(a, b) {...} f();".as_ptr(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_function_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ArrowDecl".as_ptr(),
            c"const f = (a) => {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_arrow_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ClassDecl".as_ptr(),
            c"class C extends ... {...}; new C()".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_class_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PrivateAccess".as_ptr(),
            c"o.#x / o.#x = v / o.#x op= v / o.#m() / #x in o".as_ptr(),
            8.0,
            GenRequirement::NeedsPrivate as u32,
            Some(gen_private_access),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"SuperAccess".as_ptr(),
            c"super.p / super[k] / super.p = v / super.p op= v / super.m(...)".as_ptr(),
            4.0,
            GenRequirement::NeedsMethod as u32,
            Some(gen_super_access),
        );
        // Member slots only: the CodeGen mutator inserts their output into an
        // existing class body or object literal.
        CreateDefaultClosure::call(
            &raw const add,
            c"ClassMember".as_ptr(),
            c"a field, method or accessor for an existing class".as_ptr(),
            1.0,
            GenRequirement::ClassSlot as u32,
            Some(gen_class_member),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"LiteralMember".as_ptr(),
            c"a property, method, accessor, spread or __proto__ for an existing object literal".as_ptr(),
            1.0,
            GenRequirement::LiteralSlot as u32,
            Some(gen_literal_member),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Iife".as_ptr(),
            c"(function() {...})()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_iife),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Closure".as_ptr(),
            c"captured variable mutated by an arrow, called repeatedly".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_closure),
        );
        // Operations.
        CreateDefaultClosure::call(
            &raw const add,
            c"BinaryOp".as_ptr(),
            c"let v = a <op> b".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_binary_op),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Compare".as_ptr(),
            c"let b = a <cmp> b".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_compare),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"UnaryOp".as_ptr(),
            c"let v = <op> a / a++ / delete o.p".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unary_op),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Update".as_ptr(),
            c"x++ / --o.p".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_update),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Assignment".as_ptr(),
            c"target (op)= value".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_assignment),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PropertyLoad".as_ptr(),
            c"let v = obj.p".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_load),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PropertyStore".as_ptr(),
            c"obj.p = v".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_store),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ElementLoad".as_ptr(),
            c"let v = arr[i]".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_load),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ElementStore".as_ptr(),
            c"arr[i] = v".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_store),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PropertyDelete".as_ptr(),
            c"delete obj.p".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_delete),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"MethodCall".as_ptr(),
            c"let v = obj.method(args)".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_method_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"FunctionCall".as_ptr(),
            c"let v = f(args) / f.call / f.apply".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_function_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"BuiltinCall".as_ptr(),
            c"let v = Math.max(...) / JSON.stringify(...) ...".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_builtin_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Construct".as_ptr(),
            c"let o = new C(args)".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TypeCheck".as_ptr(),
            c"typeof / instanceof / in".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_type_check),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"SpreadCall".as_ptr(),
            c"f(...arr) / o.m(...arr)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_spread_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"StringOps".as_ptr(),
            c"string concatenation, indexing, cons/flat strings".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_ops),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TypedArrayOps".as_ptr(),
            c"typed array element access, detach, views".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_ops),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"MapSetOps".as_ptr(),
            c"Map/Set set/get/has/delete".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_map_set_ops),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"IntlOps".as_ptr(),
            c"Intl services with valid locales and options, locale-aware primitive methods".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_intl_ops),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"FrozenArrayOps".as_ptr(),
            c"sealed and frozen arrays with includes/indexOf/concat".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_frozen_array_ops),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TemporalOps".as_ptr(),
            c"Temporal with valid arguments and options".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_temporal_ops),
        );
        // Weight 0: the A/B experiment compares JavaScript-only runs (Fuzzilli runs
        // without --wasm). The `wasm` preset enables it.
        CreateDefaultClosure::call(
            &raw const add,
            c"WasmModule".as_ptr(),
            c"WebAssembly module from building blocks, instantiated and called".as_ptr(),
            0.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wasm_module),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Iteration".as_ptr(),
            c"Array.from / [...x] / Object.keys".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_iteration),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"DiscoveredApi".as_ptr(),
            c"new X()/X.m()/ns.f() for builtins the target reported".as_ptr(),
            6.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_discovered_api),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PrototypeMethodCall".as_ptr(),
            c"Builtin.prototype.m.call(otherReceiver, ...)".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_method_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"UnboundMethodCall".as_ptr(),
            c"const m = obj.method; m.call/apply/bind(other, ...)".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unbound_method_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"BuiltinOverwrite".as_ptr(),
            c"Builtin.prototype.m = function...; Math.max = ...; Array.prototype[i] = v".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_builtin_overwrite),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ConstructorFunction".as_ptr(),
            c"function C(a, b) { if (!new.target) ...; this.x = a; }; new C()".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_constructor_function),
        );
        // Control flow.
        CreateDefaultClosure::call(
            &raw const add,
            c"CountedLoop".as_ptr(),
            c"for (let i = 0; i < N; i++) {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_counted_loop),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"WhileLoop".as_ptr(),
            c"bounded while / do-while".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_while_loop),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ForOf".as_ptr(),
            c"for (const e of iterable) {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_of),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ForIn".as_ptr(),
            c"for (let k in obj) {...}".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_in),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"IfElse".as_ptr(),
            c"if (cond) {...} else {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_if_else),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Switch".as_ptr(),
            c"switch (v) { case ...: }".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_switch),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"TryCatch".as_ptr(),
            c"try {...} catch (e) {...} finally {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_try_catch),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Throw".as_ptr(),
            c"try { throw ... } catch {}".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_throw),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"LabeledBlock".as_ptr(),
            c"L: { ... break L; }".as_ptr(),
            0.5,
            GenRequirement::Recursive as u32,
            Some(gen_labeled_block),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Return".as_ptr(),
            c"if (cond) return v;".as_ptr(),
            1.0,
            GenRequirement::NeedsFunction as u32,
            Some(gen_return),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"BreakContinue".as_ptr(),
            c"if (cond) break/continue;".as_ptr(),
            0.5,
            GenRequirement::NeedsBreak as u32,
            Some(gen_break_continue),
        );
        // JIT.
        CreateDefaultClosure::call(
            &raw const add,
            c"JitOptimize".as_ptr(),
            c"%PrepareFunctionForOptimization(f); f(); %OptimizeFunctionOnNextCall(f); f();".as_ptr(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_optimize),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"JitBaseline".as_ptr(),
            c"%CompileBaseline(f); f();".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_jit_baseline),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Deopt".as_ptr(),
            c"%DeoptimizeNow() / %DeoptimizeFunction(f)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_deopt),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"OsrLoop".as_ptr(),
            c"loop with %OptimizeOsr()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_osr_loop),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"JitTricky".as_ptr(),
            c"function f(i, ...) { if (i === k) {...} } called in a loop of i, optimized, sometimes twice".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_tricky),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"LazyDeopt".as_ptr(),
            c"active optimized frame deoptimized by a callback, a coercion hook or a bounded recursion".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_lazy_deopt),
        );
        // Typed functions, destructuring and scopes (typing_generators.cc).
        {
            rt::temp!(t, crate::experimental::redline::copies::lib::functional::function);
            crate::experimental::redline::copies::lib::functional::function::construct(t.p(), add);
            register_typing_generators(t.live());
        }
        CreateDefaultClosure::call(
            &raw const add,
            c"NativeCall".as_ptr(),
            c"%Native(...) from the environment table".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_native_call),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Gc".as_ptr(),
            c"gc() / %SimulateNewspaceFull()".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_gc),
        );
        // Object model.
        CreateDefaultClosure::call(
            &raw const add,
            c"PrototypeSet".as_ptr(),
            c"Object.setPrototypeOf / __proto__ =".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_set),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"DefineProperty".as_ptr(),
            c"Object.defineProperty(obj, k, {get/value...})".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_define_property),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ValueOfOverride".as_ptr(),
            c"obj.valueOf / toString / Symbol.toPrimitive = () => ...".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_value_of_override),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ElementsKind".as_ptr(),
            c"array elements kind transitions".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_elements_kind),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"FreezeSeal".as_ptr(),
            c"Object.freeze/seal/preventExtensions".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_freeze_seal),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ProxyDecl".as_ptr(),
            c"let p = new Proxy(target, {traps})".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_proxy_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"With".as_ptr(),
            c"with (obj) {...}".as_ptr(),
            0.3,
            GenRequirement::NeedsSloppy as u32 | GenRequirement::Recursive as u32,
            Some(gen_with),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ShapeChange".as_ptr(),
            c"add/delete properties on an object".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_shape_change),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Eval".as_ptr(),
            c"eval / indirect eval of a snippet".as_ptr(),
            0.3,
            GenRequirement::NoRequirement as u32,
            Some(gen_eval),
        );
        // Stress patterns.
        CreateDefaultClosure::call(
            &raw const add,
            c"Recursion".as_ptr(),
            c"f calls itself under try/catch, bounded or until a caught stack overflow".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_recursion),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"WrapperChain".as_ptr(),
            c"w = wrap(w) N times (bind, Object.create, [w], proxy, string), then consumed".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wrapper_chain),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ManyProperties".as_ptr(),
            c"N distinct property names via stores, defineProperty or eval'd literals".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_many_properties),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ReturnOverride".as_ptr(),
            c"class B { constructor(o) { return o; } } class D extends B { #p; static get(o) {...} }; new D(x)"
                .as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_return_override),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ArgumentsUse".as_ptr(),
            c"arguments.length / arguments[i] / [...arguments]".as_ptr(),
            0.5,
            GenRequirement::NeedsArguments as u32,
            Some(gen_arguments_use),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ThisUse".as_ptr(),
            c"this.p load/store".as_ptr(),
            1.0,
            GenRequirement::NeedsThis as u32,
            Some(gen_this_use),
        );
        // Async and generators.
        CreateDefaultClosure::call(
            &raw const add,
            c"Await".as_ptr(),
            c"let v = await ...".as_ptr(),
            2.0,
            GenRequirement::NeedsAsync as u32,
            Some(gen_await),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"Yield".as_ptr(),
            c"let v = yield ...".as_ptr(),
            2.0,
            GenRequirement::NeedsGenerator as u32,
            Some(gen_yield),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"AsyncIife".as_ptr(),
            c"(async () => { ... await ... })()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_async_iife),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"GeneratorIterate".as_ptr(),
            c"function* g(a) {...}; for (const x of g(v)) / it.next(), sometimes optimized".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_generator_iterate),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"PromiseThen".as_ptr(),
            c"promise.then(v => ..., e => ...)".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_promise_then),
        );
        // Typed builtin APIs that need several calls (api_generators.h).
        {
            rt::object!(vector<ApiGenerator, allocator<ApiGenerator>>, range = api_generators());
            for g in rt::each(
                vector::<ApiGenerator, allocator<ApiGenerator>>::begin_mut(range).__i,
                vector::<ApiGenerator, allocator<ApiGenerator>>::end_mut(range).__i,
            ) {
                CreateDefaultClosure::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        CreateDefaultClosure::call(
            &raw const add,
            c"WorkerSpawn".as_ptr(),
            c"spawn a WebWorker".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_worker_spawn),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"ArrowStore".as_ptr(),
            c"store an object or smi to an arrow function".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_arrow_store),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"DynamicFunctionTransition".as_ptr(),
            c"dynamic function with map transition".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_dynamic_function_transition),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"CrossContextPrivateStore".as_ptr(),
            c"cross-context private field store".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_cross_context_private_store),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"UsingDecl".as_ptr(),
            c"{ using x = <disposable>; ... }".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_using_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"AwaitUsingDecl".as_ptr(),
            c"{ await using x = <disposable>; ... }".as_ptr(),
            1.0,
            GenRequirement::NeedsAsync as u32 | GenRequirement::Recursive as u32,
            Some(gen_await_using_decl),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"RawThrow".as_ptr(),
            c"throw ...".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_raw_throw),
        );
        CreateDefaultClosure::call(
            &raw const add,
            c"NewTargetExpr".as_ptr(),
            c"let nt = new.target".as_ptr(),
            1.0,
            GenRequirement::NeedsArguments as u32,
            Some(gen_new_target_expr),
        );
        // generators/values_generators.cc: builtin instances, constructor
        // functions, iterables, disposables, resizable buffers, special values.
        {
            rt::temp!(t, crate::experimental::redline::copies::lib::functional::function);
            crate::experimental::redline::copies::lib::functional::function::construct(t.p(), add);
            add_value_generators(t.live());
        }
        // Program shapes and templates from Fuzzilli (shapes_generators.h).
        {
            rt::object!(vector<ShapesGenerator, allocator<ShapesGenerator>>, range = shapes_generators());
            for g in rt::each(
                vector::<ShapesGenerator, allocator<ShapesGenerator>>::begin_mut(range).__i,
                vector::<ShapesGenerator, allocator<ShapesGenerator>>::end_mut(range).__i,
            ) {
                CreateDefaultClosure::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        {
            rt::object!(vector<ShapesGenerator, allocator<ShapesGenerator>>, range = template_generators());
            for g in rt::each(
                vector::<ShapesGenerator, allocator<ShapesGenerator>>::begin_mut(range).__i,
                vector::<ShapesGenerator, allocator<ShapesGenerator>>::end_mut(range).__i,
            ) {
                CreateDefaultClosure::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        rt::scoped!(string, error = string::new());
        if !Self::set_selector(
            set.arrow(),
            UniquePtrGeneratorSelector::from_unique_ptr::<
                UniquePtrGeneratorWeightedSelector,
                WeightedSelector<Generator>,
            >(
                &mut rt::scoped(make_unique_with_args_string_pair::<10, Generator>(
                    rt::literal(b"generator\0"),
                    &mut rt::scoped(VectorStringPairF64::new()).0,
                ))
                .0,
            ),
            &raw mut error,
        ) {
            redline_error!(
                c"generators".as_ptr(),
                c"default generator strategy: %s".as_ptr(),
                string::c_str(&raw const error)
            );
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::new_move(&raw mut set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateDefaultClosure {
    pub set: *mut unique_ptr<GeneratorSet, default_delete<GeneratorSet>>,
}

impl CreateDefaultClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: *const i8,
        mut description: *const i8,
        mut weight: f64,
        mut requirements: u32,
        mut fn_: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
        >,
    ) {
        VectorGenerator::push_back(
            &raw mut (*(*(*this).set).arrow()).generators,
            &mut rt::scoped(unique_ptr::<Generator, default_delete<Generator>>::from_unique_ptr::<
                unique_ptr<FnGenerator, default_delete<FnGenerator>>,
                FnGenerator,
            >(
                &mut rt::scoped(make_unique_u32(
                    name,
                    &raw mut description,
                    &raw mut weight,
                    &raw mut requirements,
                    &raw mut fn_,
                ))
                .0,
            ))
            .0,
        );
        vector::<*mut Generator, allocator<*mut Generator>>::push_back_move(
            &raw mut (*(*(*this).set).arrow()).candidates,
            (*VectorGenerator::back_mut(&raw mut (*(*(*this).set).arrow()).generators)).get(),
        );
    }
}

impl GeneratorSet {
    /// Installs a selection strategy and initializes it with the generators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(this: *mut Self, mut selector: UniquePtrGeneratorSelector, error: *mut string) -> bool {
        let _selector = rt::guard(&raw mut selector);
        if !Selector::<Generator>::dyn_initialize(selector.arrow(), &raw const (*this).candidates, error) {
            return false;
        }
        UniquePtrGeneratorSelector::assign_move::<*mut Generator, (), ()>(&raw mut (*this).selector, &raw mut selector);
        true
    }

    pub unsafe fn find(this: *const Self, name: string_view) -> *mut Generator {
        for g in rt::each(
            VectorGenerator::begin(&raw const (*this).generators).__i,
            VectorGenerator::end(&raw const (*this).generators).__i,
        ) {
            if eq(name, string::to_string_view(Component::name((*g).arrow() as *const Component))) {
                return (*g).get();
            }
        }
        std::ptr::null_mut::<Generator>()
    }

    pub unsafe fn names(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        vector::<string, allocator<string>>::reserve(ret, VectorGenerator::size(&raw const (*this).generators));
        for g in rt::each(
            VectorGenerator::begin(&raw const (*this).generators).__i,
            VectorGenerator::end(&raw const (*this).generators).__i,
        ) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                ret,
                Component::name((*g).arrow() as *const Component),
            );
        }
        core::mem::forget(_names);
    }

    /// Picks an applicable generator with the strategy, or nullptr.
    pub unsafe fn pick(this: *const Self, ctx: *const GenContext) -> *mut Generator {
        let index: usize = {
            rt::temp!(t, function_3<*const Generator>);
            Selector::<Generator>::pick::<*mut Generator>(
                (*this).selector.arrow(),
                &raw const (*this).candidates,
                Builder::rng((*ctx).builder),
                {
                    <function_3<*const Generator>>::construct_2::<GeneratorSetPickClosure>(
                        t.p(),
                        GeneratorSetPickClosure { ctx },
                    );
                    t.live()
                },
            )
        };
        if index == NO_CHOICE {
            std::ptr::null_mut::<Generator>()
        } else {
            *vector::<*mut Generator, allocator<*mut Generator>>::index(&raw const (*this).candidates, index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorSetPickClosure {
    pub ctx: *const GenContext,
}

impl GeneratorSetPickClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *const Generator) -> bool { Generator::applicable(g, (*this).ctx) }
}

rt::forward!(GeneratorSetPickClosure as CallWithSeed<*const Generator, bool, 0, 0>: call(this: *const Self, g: *const Generator) -> bool = Self::call);

// --- selection strategies for generators -----------------------------------
//
// To add one: derive from Selector<Generator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: *mut SelectorRegistry<Generator>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        let v = t.p();
        (*v).name = string::with_t(*ADAPTIVE_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
        (*v).doc = string::with_s(
            c"weighted draw whose weights follow each generator's recent yield".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelector::<Generator>::specs(&raw mut (*v).params);
        (*v).factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrGeneratorSelector {
            rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
            if !read_weight_overrides(params, &raw mut overrides, error) {
                return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            let mut p = AdaptiveSelector::<Generator>::read_params(params);
            if !AdaptiveSelector::<Generator>::validate(&raw const p, error) {
                return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            UniquePtrGeneratorSelector::from_unique_ptr::<UniquePtrGeneratorAdaptiveSelector, AdaptiveSelector<Generator>>(
                &mut rt::scoped(make_unique_with_args_i8::<10, Generator>(
                    rt::literal(b"generator\0"),
                    &raw mut overrides,
                    &raw mut p,
                ))
                .0,
            )
        });
        SelectorRegistry::<Generator>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        let v = t.p();
        (*v).name = string::with_t(*WEIGHTED_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
        (*v).doc = string::with_s(
            c"one weighted random draw among the applicable generators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelector::<Generator>::specs(&raw mut (*v).params);
        (*v).factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrGeneratorSelector {
            rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
            if !read_weight_overrides(params, &raw mut overrides, error) {
                return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            // Names are checked against the generators in
            // Initialize().
            UniquePtrGeneratorSelector::from_unique_ptr::<UniquePtrGeneratorWeightedSelector, WeightedSelector<Generator>>(
                &mut rt::scoped(make_unique_with_args_string_pair::<10, Generator>(
                    rt::literal(b"generator\0"),
                    &raw mut overrides,
                ))
                .0,
            )
        });
        SelectorRegistry::<Generator>::register(registry, t.live());
    }
    SelectorRegistry::<Generator>::set_default(registry, *WEIGHTED_SELECTOR_NAME.p());
}

impl GeneratorSet {
    /// Generates roughly `count` statements at ctx.slot, appending them to
    /// `out`. Returns the number of generator invocations that produced code.
    pub unsafe fn generate(
        this: *const Self,
        ctx: *mut GenContext,
        count: i32,
        out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) -> i32 {
        let mut produced: i32 = 0;
        let saved_out = (*ctx).out;
        for _ in 0..count {
            let g = Self::pick(this, ctx);
            if g.is_null() {
                break;
            }
            AtomicBaseTrue::<usize>::post_inc(
                &raw mut (*Component::stats_mut(g as *mut Component)).invocations.base,
                0,
            );
            let before = vector::<*mut Statement, allocator<*mut Statement>>::size(out);
            (*ctx).out = out;
            if FnGenerator::generate(g as *mut FnGenerator, ctx, out)
                && vector::<*mut Statement, allocator<*mut Statement>>::size(out) > before
            {
                AtomicBaseTrue::<usize>::post_inc(
                    &raw mut (*Component::stats_mut(g as *mut Component)).produced.base,
                    0,
                );
                produced = produced.wrapping_add(1);
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::resize(out, before);
            }
        }
        (*ctx).out = saved_out;
        produced
    }

    pub unsafe fn components(ret: *mut vector<*const Component, allocator<*const Component>>, this: *const Self) {
        *ret = vector::<*const Component, allocator<*const Component>>::new();
        let _components = rt::guard(ret);
        vector::<*const Component, allocator<*const Component>>::reserve(
            ret,
            VectorGenerator::size(&raw const (*this).generators),
        );
        for g in rt::each(
            VectorGenerator::begin(&raw const (*this).generators).__i,
            VectorGenerator::end(&raw const (*this).generators).__i,
        ) {
            vector::<*const Component, allocator<*const Component>>::push_back_move(
                ret,
                (*g).get() as *const Component,
            );
        }
        core::mem::forget(_components);
    }
}

/// A generation context for inserting statements at `slot`: syntactic
/// context and visible variables are computed from the builder.
pub unsafe fn make_gen_context(
    ret: *mut GenContext,
    builder: *mut Builder,
    slot: *const BuilderSlot,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    GenContext::construct(ret, builder, generators, env);
    let _ctx = rt::guard(ret);
    (*ret).slot = *slot;
    {
        rt::temp!(t, BuilderContext);
        Builder::context_at_slot(t.p(), builder, slot);
        BuilderContext::assign_move(&raw mut (*ret).syntax, t.live());
    }
    {
        rt::temp!(t, vector<Variable, allocator<Variable>>);
        Builder::visible_at_slot(t.p(), builder, slot);
        vector::<Variable, allocator<Variable>>::assign_move(&raw mut (*ret).visible, t.live());
    }
    core::mem::forget(_ctx);
}

/// One list for each thread. The list is never deleted, so that the thread has
/// no destructor to run when it exits.
pub unsafe fn used_generators() -> *mut vector<*mut Generator, allocator<*mut Generator>> {
    if !*USED_GENERATORS_USED_GUARD.p() {
        *USED_GENERATORS_USED.p() = rt::new_at(
            rt::operator_new(size_of::<vector<*mut Generator, allocator<*mut Generator>>>())
                as *mut vector<*mut Generator, allocator<*mut Generator>>,
            vector::<*mut Generator, allocator<*mut Generator>>::new(),
        );
        *USED_GENERATORS_USED_GUARD.p() = true;
    }
    *USED_GENERATORS_USED.p()
}

rt::thread_local! { pub static USED_GENERATORS_USED: *mut vector<*mut Generator, allocator<*mut Generator>>; }

rt::thread_local! { pub static USED_GENERATORS_USED_GUARD: bool; }

/// The generators that produced output on this thread since the last
/// begin_generator_usage() (deduplicated). The engine credits them with the
/// execution of the mutation result and with its coverage, which feeds the
/// "adaptive" generator strategy.
pub unsafe fn begin_generator_usage() { vector::<*mut Generator, allocator<*mut Generator>>::clear(used_generators()); }

pub unsafe fn note_generator_used(g: *mut Generator) {
    let used = used_generators();
    if eq_wrap_iter::<*mut Generator>(
        find_wrap_iter::<*mut *mut Generator, *mut Generator>(
            vector::<*mut Generator, allocator<*mut Generator>>::begin_mut(used),
            vector::<*mut Generator, allocator<*mut Generator>>::end_mut(used),
            &raw const g,
        ),
        vector::<*mut Generator, allocator<*mut Generator>>::end_mut(used),
    ) {
        vector::<*mut Generator, allocator<*mut Generator>>::push_back_copy(used, g);
    }
}

pub unsafe fn generators_used(ret: *mut vector<*mut Generator, allocator<*mut Generator>>) {
    *ret = vector::<*mut Generator, allocator<*mut Generator>>::new_copy(used_generators());
}
