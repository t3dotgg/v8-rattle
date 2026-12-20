// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/generators.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::redline_error;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::commands::selftest_command::Call;
use crate::experimental::redline::copies::lib::memory::make_unique_u32;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelectorVtable};
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, await_, bigint, binary, block, bool_, break_, call, call_method, case, chain,
    class, class_decl, class_field, class_field_expression, class_method, class_method_expression, const_, continue_,
    counted_loop, do_while, expr_stmt, for_in, for_of, function, function_decl, id, if_, index, labeled, let_, logical,
    make, member, method, native, new_target, null, num, object, private_id, private_member, prop, prop_expression,
    return_, seq, spread, str_, switch, template, this_, throw, try_, unary, undefined, update, while_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, BuilderContext, BuilderSlot, JsType, KnownKey, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, DiscoveredApi, DiscoveredApiKind, DiscoveredMember, Environment, NativeFunction,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, SelectorRegistry, SelectorRegistryEntry, Selector_2, read_weight_overrides,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WEIGHTED_SELECTOR_NAME, WeightedSelectorVtable};
use crate::experimental::redline::corpus::corpus::RegisterBuiltinSelectors;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, AssignOp, AssignmentPattern, BinaryOp, CallExpression, ClassBody, Expression,
    FunctionDeclaration, FunctionExpression, Identifier, LogicalOp, MemberExpression, MethodDefinition, MethodKind,
    Node, NumericLiteral, ObjectExpression, ObjectPattern, RestElement, SpreadElement, Statement, StaticBlock,
    StringLiteral, Super, SwitchCase, TaggedTemplateExpression, TryStatement, UnaryExpression, UnaryOp,
    UpdateExpression, UpdateOp, VariableDeclaration, VariableKind, WithStatement,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::api_generators::api_generators;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement, Generator, GeneratorSet};
use crate::experimental::redline::generators::members::{
    ClassMemberPlan, ClassMemberSettings, ScopedPrivateNames, build_class_members, gen_class_member,
    gen_literal_member, gen_private_access, gen_super_access, known_key_of, plan_class_members, record_class_keys,
    record_store,
};
use crate::experimental::redline::generators::shapes_generators::{any_iterable, shapes_generators};
use crate::experimental::redline::generators::template_generators::template_generators;
use crate::experimental::redline::generators::typing_generators::{
    ArgumentLists, iterable_source, register_typing_generators,
};
use crate::experimental::redline::generators::values_generators::{
    add_value_generators, gen_using_block, maybe_insert_gc_native, native_arguments_for,
};
use crate::experimental::redline::generators::wasm_module::{WasmModule, random_wasm_module, wasm_type};
use crate::lib::functional;
use crate::lib::algorithm::{find_ptr___wrap_iter, find_ptr___wrap_iter_2, min};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrFnGenerator, UniquePtrGenerator, UniquePtrGeneratorAdaptiveSelector, UniquePtrGeneratorSelector,
    UniquePtrGeneratorSet, UniquePtrGeneratorWeightedSelector, allocator, make_unique, make_unique_with_args_i8,
    make_unique_with_args_string_pair_vector_move,
};
use crate::lib::optional::{OptionalStorageBaseKnownKey, optional};
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str_move, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::{PairStringViewBasicStringViewConstI32, PairStringViewBasicStringViewExpression};
use crate::lib::vector::{
    VectorApiGenerator, VectorBuiltinFunction, VectorBuiltinGlobalAllocator, VectorBuiltinGlobalPtrAllocator,
    VectorComponent, VectorDiscoveredApi, VectorDiscoveredMember, VectorExpressionPtrAllocator,
    VectorGenReturnOverrideAccessor, VectorGenReturnOverrideReceiver, VectorGeneratorPtrAllocator,
    VectorGeneratorUniquePtrAllocator, VectorJsType, VectorNodePtrAllocator, VectorPrivateNameAllocator,
    VectorShapesGenerator, VectorStatementPtrAllocator, VectorStrAllocator, VectorStringAllocator,
    VectorStringPairAllocatorF64, VectorStringViewAllocator, VectorStringViewPairAllocatorExpression,
    VectorStringViewPairAllocatorI32, VectorSwitchCase, VectorVariableAllocator, VectorVariableDeclarator,
    VectorVariablePtrAllocator, VectorWasmSignature, VectorWasmType,
};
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
            && VectorPrivateNameAllocator::empty(&raw const (*s).private_names)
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
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
}

impl FnGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Generator::destroy(this as *mut Generator); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, CharTraitsI8>,
        weight: f64,
        requirements: u32,
        fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            Generator::construct(this as *mut Generator, t.live(), description, weight, requirements);
        }
        (*this).base.base.vptr = &raw const FN_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).fn_ = fn_;
    }

    #[inline]
    pub unsafe fn generate(this: *mut Self, ctx: *mut GenContext, out: *mut VectorStatementPtrAllocator) -> bool {
        let mut cg = CodeGen::new(ctx);
        rt::known((*this).fn_)(ctx, &raw mut cg, out)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FnGeneratorVtable {
    pub destroy: unsafe fn(*mut FnGenerator),
    pub delete: unsafe fn(*mut FnGenerator),
    pub description: unsafe fn(*const FnGenerator) -> basic_string_view<i8, CharTraitsI8>,
    pub generate: unsafe fn(*mut FnGenerator, *mut GenContext, *mut VectorStatementPtrAllocator) -> bool,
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

pub unsafe fn push(out: *mut VectorStatementPtrAllocator, s: *mut Statement) -> *mut Statement {
    VectorStatementPtrAllocator::push_back(out, s);
    s
}

/// The name declared by the last cg.Declare() (it registers the variable at
/// the front of the visible list).
pub unsafe fn last_declared(ctx: *mut GenContext) -> basic_string_view<i8, CharTraitsI8> {
    (*VectorVariableAllocator::front(&raw mut (*ctx).visible)).name
}

/// A loop counter bound that is small most of the time.
pub unsafe fn loop_count(r: *mut Random) -> f64 {
    // Mostly small: a handful of iterations is enough to warm up feedback,
    // and %OptimizeOsr()/%optimize_function_on_next_call() replace long warm-up
    // loops (which only cost time and timeouts).
    *(LOOP_COUNT_COUNTS.p() as *const f64).add(Random::index(r, size_of::<[f64; 15]>() / size_of::<f64>()))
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.InnerBody.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in a nested if/try body unless the generator asks for another bound".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

/// A nested body for a loop/if/try at this position.
pub unsafe fn inner_body(
    ret: *mut VectorStatementPtrAllocator,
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

pub unsafe fn gen_wasm_module(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    rt::object!(WasmModule, m = random_wasm_module(GenContext::rng(ctx)));
    // Create Uint8Array with the bytes
    rt::scoped!(VectorExpressionPtrAllocator, byte_exprs = VectorExpressionPtrAllocator::new());
    VectorExpressionPtrAllocator::reserve(&raw mut byte_exprs, VectorWasmType::size(&raw const (*m).bytes));
    for b in rt::values(VectorWasmType::begin(&raw mut (*m).bytes).__i, VectorWasmType::end(&raw mut (*m).bytes).__i) {
        VectorExpressionPtrAllocator::push_back_move_move(
            &raw mut byte_exprs,
            num(self::t(ctx), b as f64) as *mut Expression,
        );
    }
    let arr: *mut Expression = {
        rt::temp!(t, VectorExpressionPtrAllocator);
        array(self::t(ctx), {
            VectorExpressionPtrAllocator::construct_copy(t.p(), &raw const byte_exprs);
            t.live()
        }) as *mut Expression
    };
    let typed_arr: *mut Expression = {
        let mut t = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        make(
            self::t(ctx),
            id(
                self::t(ctx),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint8Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t = [arr];
                            &raw const t
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_2.live()
            },
        ) as *mut Expression
    };
    let bytes_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"bytes".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    let bytes_decl = const_(self::t(ctx), bytes_name, typed_arr) as *mut Statement;
    push(out, bytes_decl);
    GenContext::declare(ctx, bytes_name, JsType::Object, true);
    // Create import object {m: {f0: ..., f1: ...}}
    rt::scoped!(VectorNodePtrAllocator, m_props = VectorNodePtrAllocator::new());
    let mut i: usize = 0;
    while i < VectorWasmSignature::size(&raw const (*m).imports) {
        {
            let mut func_expr = CodeGen::callable(cg);
            if func_expr.is_null() {
                func_expr = arrow_expr(
                    self::t(ctx),
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    num(self::t(ctx), 0.0) as *mut Expression,
                    false,
                ) as *mut Expression;
            }
            let mut fname = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut fname, c"f".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _fname = rt::guard(&raw mut fname);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut m_props,
                prop(self::t(ctx), <basic_string<i8>>::to_string_view(&raw const fname), func_expr) as *mut Node,
            );
        }
        i += 1;
    }
    let m_obj: *mut Expression = {
        rt::temp!(t, VectorNodePtrAllocator);
        object(self::t(ctx), {
            VectorNodePtrAllocator::construct_copy(t.p(), &raw const m_props);
            t.live()
        }) as *mut Expression
    };
    let import_obj: *mut Expression = {
        let mut t = rt::room!([*mut Node; 1]);
        rt::temp!(t_2, VectorNodePtrAllocator);
        object(self::t(ctx), {
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t = [prop(
                            self::t(ctx),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"m".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                            m_obj,
                        ) as *mut Node];
                        &raw const t
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            t_2.live()
        }) as *mut Expression
    };
    // new WebAssembly.Module(bytes)
    let module_expr: *mut Expression = {
        let mut t = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        make(
            self::t(ctx),
            member(
                self::t(ctx),
                id(
                    self::t(ctx),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WebAssembly".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Module".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t = [id(self::t(ctx), bytes_name) as *mut Expression];
                            &raw const t
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_2.live()
            },
        ) as *mut Expression
    };
    let module_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"module".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    let module_decl = const_(self::t(ctx), module_name, module_expr) as *mut Statement;
    push(out, module_decl);
    GenContext::declare(ctx, module_name, JsType::Object, true);
    // new WebAssembly.Instance(module, import_obj)
    let instance_expr: *mut Expression = {
        let mut t = rt::room!([*mut Expression; 2]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        make(
            self::t(ctx),
            member(
                self::t(ctx),
                id(
                    self::t(ctx),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WebAssembly".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Instance".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t = [id(self::t(ctx), module_name) as *mut Expression, import_obj];
                            &raw const t
                        } as *const *mut Expression,
                        __size: 2,
                    },
                );
                t_2.live()
            },
        ) as *mut Expression
    };
    let instance_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"instance".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    );
    let instance_decl = const_(self::t(ctx), instance_name, instance_expr) as *mut Statement;
    push(out, instance_decl);
    GenContext::declare(ctx, instance_name, JsType::Object, true);
    // exports = instance.exports
    let exports_expr = member(
        self::t(ctx),
        id(self::t(ctx), instance_name) as *mut Expression,
        basic_string_view::<i8, CharTraitsI8> { __data: c"exports".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) as *mut Expression;
    let exports_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"exports".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    );
    let exports_decl = const_(self::t(ctx), exports_name, exports_expr) as *mut Statement;
    push(out, exports_decl);
    GenContext::declare(ctx, exports_name, JsType::Object, true);
    // exported functions
    let mut i: usize = 0;
    while i < VectorWasmSignature::size(&raw const (*m).functions) {
        {
            let mut ename = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut ename, c"e".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _ename = rt::guard(&raw mut ename);
            let func_load = member(
                self::t(ctx),
                id(self::t(ctx), exports_name) as *mut Expression,
                <basic_string<i8>>::to_string_view(&raw const ename),
            ) as *mut Expression;
            let func_name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"f".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let func_decl = const_(self::t(ctx), func_name, func_load) as *mut Statement;
            push(out, func_decl);
            GenContext::declare(ctx, func_name, JsType::Function, true);
            // Call it 1-3 times
            let calls: i32 = 1i32.wrapping_add(Random::index(GenContext::rng(ctx), 3) as i32);
            for _ in 0..calls {
                rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
                let range = &raw mut (*VectorWasmSignature::index(&raw mut (*m).functions, i)).params;
                for t in rt::values(VectorWasmType::begin(range).__i, VectorWasmType::end(range).__i) {
                    if t == wasm_type::I64 {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            VectorExpressionPtrAllocator::push_back_move_move(
                                &raw mut args,
                                bigint(
                                    self::t(ctx),
                                    <basic_string<i8>>::to_string_view({
                                        to_string_isize(t_2.p(), Random::range(GenContext::rng(ctx), 0, 100));
                                        t_2.live()
                                    }),
                                ) as *mut Expression,
                            );
                        }
                    } else {
                        VectorExpressionPtrAllocator::push_back_move_move(
                            &raw mut args,
                            num(self::t(ctx), Random::double(GenContext::rng(ctx)) * 1e02) as *mut Expression,
                        );
                    }
                }
                let call_expr: *mut Expression = {
                    rt::temp!(t, VectorExpressionPtrAllocator);
                    call(self::t(ctx), id(self::t(ctx), func_name) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_copy(t.p(), &raw const args);
                        t.live()
                    }) as *mut Expression
                };
                push(out, CodeGen::stmt(cg, call_expr));
            }
        }
        i += 1;
    }
    if (*m).memory {
        let mem_load = member(
            self::t(ctx),
            id(self::t(ctx), exports_name) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> { __data: c"mem".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) as *mut Expression;
        let mem_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"mem".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        let mem_decl = const_(self::t(ctx), mem_name, mem_load) as *mut Statement;
        push(out, mem_decl);
        GenContext::declare(ctx, mem_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let buf_load = member(
                self::t(ctx),
                id(self::t(ctx), mem_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"buffer".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            let view_expr: *mut Expression = {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(
                    self::t(ctx),
                    id(
                        self::t(ctx),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Uint8Array".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [buf_load];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            };
            let view_name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"view".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            let view_decl = const_(self::t(ctx), view_name, view_expr) as *mut Statement;
            push(out, view_decl);
            GenContext::declare(ctx, view_name, JsType::TypedArray, true);
        } else {
            let grow_call: *mut Expression = {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                call_method(
                    self::t(ctx),
                    id(self::t(ctx), mem_name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"grow".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [num(self::t(ctx), 1.0) as *mut Expression];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            };
            push(out, CodeGen::stmt(cg, grow_call));
        }
    }
    if (*m).table {
        let tab_load = member(
            self::t(ctx),
            id(self::t(ctx), exports_name) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> { __data: c"tab".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) as *mut Expression;
        let tab_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"tab".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        let tab_decl = const_(self::t(ctx), tab_name, tab_load) as *mut Statement;
        push(out, tab_decl);
        GenContext::declare(ctx, tab_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let get_call: *mut Expression = {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                call_method(
                    self::t(ctx),
                    id(self::t(ctx), tab_name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [num(self::t(ctx), 0.0) as *mut Expression];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            };
            push(out, CodeGen::stmt(cg, get_call));
        } else {
            let len_load = member(
                self::t(ctx),
                id(self::t(ctx), tab_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            push(out, CodeGen::stmt(cg, len_load));
        }
    }
    let mut g_idx: i32 = 0;
    for t in
        rt::values(VectorWasmType::begin(&raw mut (*m).globals).__i, VectorWasmType::end(&raw mut (*m).globals).__i)
    {
        let mut gname = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(&raw mut gname, c"g".as_ptr(), {
                to_string(t_2.p(), g_idx);
                t_2.live()
            });
        }
        let _gname = rt::guard(&raw mut gname);
        g_idx = g_idx.wrapping_add(1);
        let glob_load = member(
            self::t(ctx),
            id(self::t(ctx), exports_name) as *mut Expression,
            <basic_string<i8>>::to_string_view(&raw const gname),
        ) as *mut Expression;
        let glob_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let glob_decl = const_(self::t(ctx), glob_name, glob_load) as *mut Statement;
        push(out, glob_decl);
        GenContext::declare(ctx, glob_name, JsType::Object, true);
        if Random::coin(GenContext::rng(ctx)) {
            let val_load = member(
                self::t(ctx),
                id(self::t(ctx), glob_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"value".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            push(out, CodeGen::stmt(cg, val_load));
        } else {
            let val_store = assign(
                self::t(ctx),
                member(
                    self::t(ctx),
                    id(self::t(ctx), glob_name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"value".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if t == wasm_type::I64 {
                    bigint(
                        self::t(ctx),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"42".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression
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

pub unsafe fn gen_integer_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::integer(cg),
            JsType::Number,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static FLOAT_DECL_INTERESTING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_float_decl_interesting_chance() {
    Tunable::construct(FLOAT_DECL_INTERESTING_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.FloatDecl.interesting_chance".as_ptr(), __size: 39, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the number is one of the environment's interesting values rather than a fresh literal".as_ptr(), __size: 102, _of: std::marker::PhantomData });
}

pub unsafe fn gen_float_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::chance(r, Tunable::call(FLOAT_DECL_INTERESTING_CHANCE.p())) {
        num(t(ctx), *Random::pick::<f64>(r, Environment::numbers((*ctx).env))) as *mut Expression
    } else {
        CodeGen::number(cg)
    };
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::Number,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_string_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::string(cg),
            JsType::String,
            basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_boolean_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::boolean(cg),
            JsType::Boolean,
            basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_bigint_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::bigint(cg),
            JsType::BigInt,
            basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_regexp_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::regexp(cg),
            JsType::RegExp,
            basic_string_view::<i8, CharTraitsI8> { __data: c"re".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_nullish_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::nullish(cg),
            JsType::Nullish,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static UNINITIALIZED_DECL_BRANCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_uninitialized_decl_branch_chance() {
    Tunable::construct(
        UNINITIALIZED_DECL_BRANCH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UninitializedDecl.branch_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an if statement right after the declaration assigns a number to the variable"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

/// `let v;`: the variable is undefined until code assigns to it. Its type
/// guess is a number, so later generators assign numbers to it and compute
/// with it. Thus it is undefined on some paths and a number on others.
pub unsafe fn gen_uninitialized_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    push(out, let_(t, name, std::ptr::null_mut::<Expression>()) as *mut Statement);
    GenContext::declare(ctx, name, JsType::Number, false);
    if Random::chance(GenContext::rng(ctx), Tunable::call(UNINITIALIZED_DECL_BRANCH_CHANCE.p())) {
        let test = CodeGen::condition(cg, 0);
        let value = CodeGen::value(cg, JsType::Number, 0);
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [CodeGen::stmt(
                            cg,
                            assign(t, id(t, name) as *mut Expression, value, AssignOp::Assign) as *mut Expression,
                        )];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            push(
                out,
                if_(t, test, block(t, t_3.live()) as *mut Statement, std::ptr::null_mut::<Statement>())
                    as *mut Statement,
            );
        }
    }
    true
}

pub unsafe fn gen_symbol_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::coin(r) {
        {
            let mut t = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            call(
                self::t(ctx),
                id(
                    self::t(ctx),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [CodeGen::string(cg)];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            ) as *mut Expression
        }
    } else {
        member(
            self::t(ctx),
            id(
                self::t(ctx),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[
                        c"iterator".as_ptr(),
                        c"toPrimitive".as_ptr(),
                        c"hasInstance".as_ptr(),
                        c"species".as_ptr(),
                        c"toStringTag".as_ptr(),
                        c"asyncIterator".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size: 6,
                },
            )),
        ) as *mut Expression
    };
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::Symbol,
            basic_string_view::<i8, CharTraitsI8> { __data: c"sym".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_array_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::array_literal(cg, 0),
            JsType::Array,
            basic_string_view::<i8, CharTraitsI8> { __data: c"arr".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_object_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::object_literal(cg, 0),
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"obj".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_construct_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(VectorBuiltinGlobalPtrAllocator, ctors = VectorBuiltinGlobalPtrAllocator::new());
    let range = Environment::globals((*ctx).env);
    for g in rt::each(
        VectorBuiltinGlobalAllocator::begin_const(range).__i,
        VectorBuiltinGlobalAllocator::end_const(range).__i,
    ) {
        if (*g).constructible {
            VectorBuiltinGlobalPtrAllocator::push_back_move_move(&raw mut ctors, g);
        }
    }
    if VectorBuiltinGlobalPtrAllocator::empty(&raw const ctors) {
        return false;
    }
    let g = *Random::pick_ref::<*const BuiltinGlobal>(r, &raw mut ctors);
    let v = CodeGen::construct(cg, (*g).instance_type);
    if v.is_null() {
        return false;
    }
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            (*g).instance_type,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static TYPED_ARRAY_DECL_SAFE_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_typed_array_decl_safe_max_length() {
    Tunable::construct(
        TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TypedArrayDecl.safe_max_length".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest length of a typed array in code that must not throw (Fuzzilli: randomSize(upTo: 0x1000))"
                .as_ptr(),
            __size: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_typed_array_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    if (*ctx).cannot_throw {
        // A negative or huge length, a misaligned buffer or a BigInt element
        // throws: `new X(n)` with a valid length only.
        rt::object!(
            VectorBuiltinGlobalPtrAllocator,
            kinds = Environment::constructors_of((*ctx).env, JsType::TypedArray)
        );
        if VectorBuiltinGlobalPtrAllocator::empty(kinds) {
            return false;
        }
        let length = num(
            self::t(ctx),
            Random::range(GenContext::rng(ctx), 0, Tunable::as_int(TYPED_ARRAY_DECL_SAFE_MAX_LENGTH.p()) as isize)
                as f64,
        ) as *mut Expression;
        {
            let mut t = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    make(
                        self::t(ctx),
                        id(self::t(ctx), (**Random::pick_ref::<*const BuiltinGlobal>(GenContext::rng(ctx), kinds)).name)
                            as *mut Expression,
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t = [length];
                                        &raw const t
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ) as *mut Expression,
                    JsType::TypedArray,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ta".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        return true;
    }
    let v = CodeGen::construct(cg, JsType::TypedArray);
    if v.is_null() {
        return false;
    }
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::TypedArray,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ta".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_computed_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let v = CodeGen::expression(cg, 0);
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            Builder::guess_type(v),
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static TEMPLATE_DECL_MIN_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_min_substitutions() {
    Tunable::construct(
        TEMPLATE_DECL_MIN_SUBSTITUTIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TemplateDecl.min_substitutions".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest ${...} substitutions in the template literal".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TEMPLATE_DECL_MAX_SUBSTITUTIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_max_substitutions() {
    Tunable::construct(
        TEMPLATE_DECL_MAX_SUBSTITUTIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TemplateDecl.max_substitutions".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most ${...} substitutions in the template literal".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TEMPLATE_DECL_TAGGED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_template_decl_tagged_chance() {
    Tunable::construct(
        TEMPLATE_DECL_TAGGED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TemplateDecl.tagged_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the template is tagged (tag`...`) with a function variable or String.raw"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_template_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(VectorStringViewAllocator, strings = VectorStringViewAllocator::new());
    rt::scoped!(VectorExpressionPtrAllocator, expressions = VectorExpressionPtrAllocator::new());
    let n = Random::range(
        r,
        Tunable::as_int(TEMPLATE_DECL_MIN_SUBSTITUTIONS.p()) as isize,
        Tunable::as_int(TEMPLATE_DECL_MAX_SUBSTITUTIONS.p()) as isize,
    ) as i32;
    for _ in 0..n {
        VectorStringViewAllocator::emplace_back_13::<*const i8>(
            &raw mut strings,
            *(GEN_TEMPLATE_DECL_PARTS.p() as *const *const i8)
                .add(Random::index(r, size_of::<[*const i8; 8]>() / size_of::<*const i8>())),
        );
        if (*ctx).cannot_throw {
            // The conversion of a symbol, or of an object with a generated
            // toString, can throw: only primitives.
            let type_ = Random::pick_initializer_list::<JsType>(
                r,
                initializer_list::<JsType> {
                    __begin: &[JsType::Number, JsType::String, JsType::Boolean, JsType::BigInt, JsType::Nullish]
                        as *const [JsType; 5] as *const JsType,
                    __size: 5,
                },
            );
            let mut value =
                if Random::coin(r) { CodeGen::variable(cg, type_) } else { std::ptr::null_mut::<Identifier>() }
                    as *mut Expression;
            if {
                rt::temp!(t, VectorVariableAllocator);
                !value.is_null()
                    && VectorVariableAllocator::empty({
                        Builder::of_type(t.p(), &raw const (*ctx).visible, type_);
                        t.live()
                    })
            } {
                value = std::ptr::null_mut::<Expression>(); // a fallback to a variable of unknown type
            }
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut expressions,
                if !value.is_null() { value } else { CodeGen::literal(cg, type_) },
            );
            continue;
        }
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut expressions, CodeGen::value(cg, JsType::Unknown, 1));
    }
    VectorStringViewAllocator::emplace_back_13::<*const i8>(
        &raw mut strings,
        *(GEN_TEMPLATE_DECL_PARTS.p() as *const *const i8)
            .add(Random::index(r, size_of::<[*const i8; 8]>() / size_of::<*const i8>())),
    );
    let literal = template(
        self::t(ctx),
        &mut rt::scoped(VectorStringViewAllocator::new_move(&raw mut strings)).0,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut expressions)).0,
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
                id(
                    self::t(ctx),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"String".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"raw".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
        }
        let tagged = Tree::make::<TaggedTemplateExpression>(self::t(ctx), -1, -1);
        (*tagged).tag = tag;
        (*tagged).quasi = literal;
        push(
            out,
            CodeGen::declare(
                cg,
                tagged as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"s".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        return true;
    }
    push(
        out,
        CodeGen::declare(
            cg,
            literal as *mut Expression,
            JsType::String,
            basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.min_properties".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest properties in an object destructuring pattern".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_properties() {
    Tunable::construct(
        DESTRUCTURING_MAX_PROPERTIES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.max_properties".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties in an object destructuring pattern".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_MIN_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_min_elements() {
    Tunable::construct(
        DESTRUCTURING_MIN_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.min_elements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest elements in an array destructuring pattern".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_max_elements() {
    Tunable::construct(
        DESTRUCTURING_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.max_elements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements in an array destructuring pattern".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_default_chance() {
    Tunable::construct(
        DESTRUCTURING_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.default_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a destructured binding gets a default value".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_REST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_rest_chance() {
    Tunable::construct(
        DESTRUCTURING_REST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.rest_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the pattern ends with a ...rest element".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_HOLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_hole_chance() {
    Tunable::construct(
        DESTRUCTURING_HOLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Destructuring.hole_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an array pattern element is a hole".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DESTRUCTURING_ITERABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_destructuring_iterable_chance() {
    Tunable::construct(DESTRUCTURING_ITERABLE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.Destructuring.iterable_chance".as_ptr(), __size: 40, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an array pattern destructures an iterable of any kind (Map, Set, generator, custom iterable) rather than an array or a string".as_ptr(), __size: 142, _of: std::marker::PhantomData });
}

pub unsafe fn gen_destructuring(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
                key = basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                };
            }
            let name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let p = prop(t, key, ast_builder::id(t, name) as *mut Expression);
            if Random::chance(r, Tunable::call(DESTRUCTURING_DEFAULT_CHANCE.p())) {
                let ap = Tree::make::<AssignmentPattern>(t, -1, -1);
                (*ap).left = ast_builder::id(t, name) as *mut Expression;
                (*ap).right = CodeGen::value(cg, JsType::Unknown, 1);
                (*p).value = ap as *mut Expression;
            }
            VectorNodePtrAllocator::push_back_move_move(&raw mut (*pattern).properties, p as *mut Node);
            GenContext::declare(ctx, name, JsType::Unknown, false);
        }
        if Random::chance(r, Tunable::call(DESTRUCTURING_REST_CHANCE.p())) {
            let rest = Tree::make::<RestElement>(t, -1, -1);
            let name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rest".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            (*rest).argument = ast_builder::id(t, name) as *mut Expression;
            VectorNodePtrAllocator::push_back_move_move(&raw mut (*pattern).properties, &raw mut (*rest).base.base);
            GenContext::declare(ctx, name, JsType::Object, false);
        }
        let decl = let_(
            t,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            source,
        );
        (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).target = pattern as *mut Expression;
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
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*pattern).elements,
                    std::ptr::null_mut::<Expression>(),
                );
                continue;
            }
            let name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            if Random::chance(r, Tunable::call(DESTRUCTURING_DEFAULT_CHANCE.p())) {
                let ap = Tree::make::<AssignmentPattern>(t, -1, -1);
                (*ap).left = ast_builder::id(t, name) as *mut Expression;
                (*ap).right = CodeGen::value(cg, JsType::Unknown, 1);
                VectorExpressionPtrAllocator::push_back_move_move(&raw mut (*pattern).elements, ap as *mut Expression);
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*pattern).elements,
                    ast_builder::id(t, name) as *mut Expression,
                );
            }
            GenContext::declare(ctx, name, JsType::Unknown, false);
        }
        if Random::chance(r, Tunable::call(DESTRUCTURING_REST_CHANCE.p())) {
            let rest = Tree::make::<RestElement>(t, -1, -1);
            let name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rest".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            (*rest).argument = ast_builder::id(t, name) as *mut Expression;
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut (*pattern).elements, rest as *mut Expression);
            GenContext::declare(ctx, name, JsType::Array, false);
        }
        let decl = let_(
            t,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            source,
        );
        (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).target = pattern as *mut Expression;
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.max_params".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the function".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_async_chance() {
    Tunable::construct(
        FUNCTION_DECL_ASYNC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.async_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the function is async".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_generator_chance() {
    Tunable::construct(
        FUNCTION_DECL_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.generator_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.08,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the function is a generator".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_statements() {
    Tunable::construct(
        FUNCTION_DECL_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.max_statements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the function body before the optional return".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_RETURN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_return_chance() {
    Tunable::construct(
        FUNCTION_DECL_RETURN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.return_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the body ends with a return of a value".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_call_chance() {
    Tunable::construct(
        FUNCTION_DECL_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.call_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the function is called right after its declaration".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_max_calls() {
    Tunable::construct(
        FUNCTION_DECL_MAX_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.max_calls".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most calls emitted right after the declaration".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_DECL_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_decl_strict_chance() {
    Tunable::construct(
        FUNCTION_DECL_STRICT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionDecl.strict_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a function with simple parameters starts with a 'use strict' directive".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_function_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let n = Random::range(r, 0, Tunable::as_int(FUNCTION_DECL_MAX_PARAMS.p()) as isize) as i32;
    let is_async = Random::chance(r, Tunable::call(FUNCTION_DECL_ASYNC_CHANCE.p()));
    let is_generator = Random::chance(r, Tunable::call(FUNCTION_DECL_GENERATOR_CHANCE.p()));
    rt::object!(nested = GenContext::nested(ctx, true, false, is_async, is_generator));
    // The function may call itself.
    GenContext::declare(nested, name, JsType::Function, false);
    // Typed parameters (Fuzzilli's randomParameters()): the body uses them as
    // values of their types, and the calls pass values of these types.
    rt::scoped!(VectorJsType, types = VectorJsType::new());
    rt::object!(
        VectorExpressionPtrAllocator,
        params = CodeGen::parameters(
            cg,
            nested,
            n,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            &raw mut types
        )
    );
    VectorJsType::assign_x_vector_3(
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
        VectorStatementPtrAllocator,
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
        VectorStatementPtrAllocator::push_back_move_move(
            body,
            return_(t(ctx), CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
        );
    }
    if strict {
        VectorStatementPtrAllocator::insert_move(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body)),
            &mut CodeGen::use_strict(cg),
        );
    }
    let fn_ = function_decl(
        t(ctx),
        name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        is_async,
        is_generator,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"next".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression;
            }
            push(out, CodeGen::stmt(cg, call));
        }
    }
    true
}

pub unsafe fn gen_arrow_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    rt::scoped!(VectorJsType, types = VectorJsType::new());
    let fn_ = CodeGen::function_value(cg, (*ctx).depth, &raw mut types);
    push(
        out,
        CodeGen::declare(
            cg,
            fn_,
            JsType::Function,
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    VectorJsType::assign_x_vector_3(
        &raw mut (*Builder::record_info((*ctx).builder, last_declared(ctx))).parameters,
        &raw const types,
    );
    true
}

pub static CLASS_DECL_SUPER_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_class_chance() {
    Tunable::construct(
        CLASS_DECL_SUPER_CLASS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.super_class_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the class extends a visible class or a builtin".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_params() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.constructor_max_params".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the constructor".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_fields() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_FIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.constructor_max_fields".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most this.x = ... initializations in the constructor".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_constructor_max_statements() {
    Tunable::construct(
        CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.constructor_max_statements".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most extra statements in the constructor after the field initializations".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_MANY_MEMBERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_chance() {
    Tunable::construct(
        CLASS_DECL_MANY_MEMBERS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.many_members_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a class has many members".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_MANY_MEMBERS_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_many_members_count() {
    Tunable::construct(
        CLASS_DECL_MANY_MEMBERS_COUNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.many_members_count".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        5e01,
        1e01,
        2e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most members when the class has many".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_max_members() {
    Tunable::construct(
        CLASS_DECL_MAX_MEMBERS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.max_members".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most methods, accessors and fields besides the constructor".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_chance() {
    Tunable::construct(
        CLASS_DECL_STATIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.static_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a member is static".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_METHOD_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_async_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_ASYNC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_async_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a method is async".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_generator_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_generator_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a method is a generator".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_params() {
    Tunable::construct(
        CLASS_DECL_METHOD_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_max_params".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of a method".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_max_statements() {
    Tunable::construct(
        CLASS_DECL_METHOD_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_max_statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in a method body before its return".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_METHOD_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_method_this_store_chance() {
    Tunable::construct(
        CLASS_DECL_METHOD_THIS_STORE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_this_store_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a method stores to this.x".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_super_call_chance() {
    Tunable::construct(
        CLASS_DECL_SUPER_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.super_call_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a method of a derived class calls a super method".as_ptr(),
            __size: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_INSTANTIATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_chance() {
    Tunable::construct(
        CLASS_DECL_INSTANTIATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.instantiate_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the class is instantiated right after its declaration".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_INSTANTIATE_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_instantiate_max_args() {
    Tunable::construct(
        CLASS_DECL_INSTANTIATE_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.instantiate_max_args".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments passed to new C(...)".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_expression_chance() {
    Tunable::construct(
        CLASS_DECL_EXPRESSION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.expression_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the class is a class expression bound to a const (const C = class {...})"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_STATIC_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_chance() {
    Tunable::construct(
        CLASS_DECL_STATIC_BLOCK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.static_block_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the class gets a static { ... } block".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_decl_static_block_max_statements() {
    Tunable::construct(
        CLASS_DECL_STATIC_BLOCK_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.static_block_max_statements".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the static block".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_class_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"C".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, Tunable::call(CLASS_DECL_SUPER_CLASS_CHANCE.p())) {
        let id = CodeGen::variable(cg, JsType::Class);
        if !id.is_null() {
            super_class = id as *mut Expression;
        } else if Random::coin(r) {
            super_class = ast_builder::id(
                t,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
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
                        ] as *const [*const i8; 10] as *const *const i8,
                        __size: 10,
                    },
                )),
            ) as *mut Expression;
        }
    }
    rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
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
    rt::scoped!(VectorJsType, constructor_types = VectorJsType::new());
    {
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        (*nested).syntax.strict = true;
        (*nested).syntax.in_method = true;
        (*nested).syntax.in_constructor = true;
        (*nested).syntax.has_super_class = !super_class.is_null();
        (*nested).syntax.class_this = true;
        let n = Random::range(r, 0, Tunable::as_int(CLASS_DECL_CONSTRUCTOR_MAX_PARAMS.p()) as isize) as i32;
        rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
        rt::object!(
            VectorExpressionPtrAllocator,
            params = CodeGen::parameters(
                cg,
                nested,
                n,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData
                },
                &raw mut names,
                &raw mut constructor_types
            )
        );
        let mut inner = CodeGen::new(nested);
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
        if !super_class.is_null() {
            // Forward the parameters, a rest parameter as a spread.
            rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
            VectorExpressionPtrAllocator::reserve(&raw mut args, VectorStringViewAllocator::size(&raw const names));
            let mut i: usize = 0;
            while i < VectorStringViewAllocator::size(&raw const names) {
                let mut arg =
                    ast_builder::id(t, *VectorStringViewAllocator::index(&raw mut names, i)) as *mut Expression;
                if (**VectorExpressionPtrAllocator::index(params, i)).base.is::<{ RestElement::KIND as u8 }>() {
                    arg = spread(t, arg) as *mut Expression;
                }
                VectorExpressionPtrAllocator::push_back(&raw mut args, arg);
                i += 1;
            }
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut inner,
                    call(
                        t,
                        Tree::make::<Super>(t, -1, -1) as *mut Expression,
                        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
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
            VectorStatementPtrAllocator::push_back_move_move(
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
            VectorStatementPtrAllocator,
            more = CodeGen::body(
                &raw mut inner,
                nested,
                Random::small_count(r, Tunable::as_int(CLASS_DECL_CONSTRUCTOR_MAX_STATEMENTS.p()), 0.5)
            )
        );
        VectorStatementPtrAllocator::insert_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(&raw mut body)),
            VectorStatementPtrAllocator::begin(more),
            VectorStatementPtrAllocator::end(more),
        );
        let constructor = function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
            false,
            false,
        );
        VectorExpressionPtrAllocator::assign_move(&raw mut (*constructor).base_function_data.params, params);
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut members,
            class_method(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                constructor,
                MethodKind::Constructor,
                false,
            ) as *mut Node,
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
        VectorStringViewAllocator::clear(&raw mut (*nested).syntax.labels);
        VectorStringViewAllocator::clear(&raw mut (*nested).syntax.loop_labels);
        let mut inner = CodeGen::new(nested);
        let block = Tree::make_2::<StaticBlock>(t, -1, -1);
        {
            rt::temp!(t_2, VectorStatementPtrAllocator);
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
            VectorStatementPtrAllocator::assign_move(&raw mut (*block).body, t_2.live());
        }
        VectorNodePtrAllocator::push_back_move_move(&raw mut members, block as *mut Node);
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    super_class,
                    &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            class_decl(t, name, super_class, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0)
                as *mut Statement,
        );
    }
    GenContext::declare(ctx, name, JsType::Class, true);
    VectorJsType::assign_x_vector_3(
        &raw mut (*Builder::record_info((*ctx).builder, name)).parameters,
        &raw const constructor_types,
    );
    record_class_keys(ctx, name, *VectorStatementPtrAllocator::back(out));
    // Instantiate it, with arguments of the constructor's parameter types.
    if Random::chance(r, Tunable::call(CLASS_DECL_INSTANTIATE_CHANCE.p())) {
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    make(t, ast_builder::id(t, name) as *mut Expression, {
                        if VectorJsType::empty(&raw const constructor_types) {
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"o".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Iife.async_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the IIFE is async".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iife_max_statements() {
    Tunable::construct(
        IIFE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Iife.max_statements".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the IIFE body".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_iife(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let is_async = Random::chance(r, Tunable::call(IIFE_ASYNC_CHANCE.p()));
    let is_arrow = Random::coin(r);
    rt::object!(nested = GenContext::nested(ctx, true, is_arrow, is_async, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(IIFE_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
        )
    );
    let fn_: *mut Expression = if is_arrow {
        arrow(
            t(ctx),
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            is_async,
        ) as *mut Expression
    } else {
        function(
            t(ctx),
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            is_async,
            false,
        ) as *mut Expression
    };
    push(
        out,
        CodeGen::stmt(cg, call(t(ctx), fn_, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression),
    );
    true
}

// --- operations
// -----------------------------------------------------------------

pub unsafe fn gen_binary_op(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let v = CodeGen::binary_operation(cg, 0);
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            Builder::guess_type(v),
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_compare(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(
        out,
        CodeGen::declare(
            cg,
            CodeGen::comparison(cg, 0),
            JsType::Boolean,
            basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_unary_op(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let v = CodeGen::unary_operation(cg, 0);
    if (*v).base.is::<{ UpdateExpression::KIND as u8 }>()
        || ((*v).base.is::<{ UnaryExpression::KIND as u8 }>()
            && matches!((*Node::cast::<UnaryExpression>(v as *mut Node)).op, UnaryOp::Delete))
    {
        push(out, CodeGen::stmt(cg, v));
        return true;
    }
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            Builder::guess_type(v),
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_update(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut target = CodeGen::mutable_variable(cg, JsType::Number) as *mut Expression;
    if target.is_null() {
        target = CodeGen::target(cg);
    }
    if (*target).base.is::<{ Identifier::KIND as u8 }>()
        && eq(
            (*Node::cast::<Identifier>(target as *mut Node)).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"arguments".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        )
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Assignment.plain_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a plain = rather than a compound assignment operator".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ASSIGNMENT_NUMBER_HINT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_assignment_number_hint_chance() {
    Tunable::construct(
        ASSIGNMENT_NUMBER_HINT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Assignment.number_hint_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the right-hand side of a compound assignment is generated as a number".as_ptr(),
            __size: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_assignment(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
            VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
        ) {
            if eq((*v).name, (*Node::cast::<Identifier>(target as *mut Node)).name) {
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
    (*Node::cast::<MemberExpression>(load as *mut Node)).optional = true;
    chain(t, load) as *mut Expression
}

pub static PROPERTY_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_load_optional_chance() {
    Tunable::construct(
        PROPERTY_LOAD_OPTIONAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PropertyLoad.optional_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the load is an optional chain (o?.p)".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_property_load(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let mut v = CodeGen::property(cg, CodeGen::object_like(cg));
    if Random::chance(GenContext::rng(ctx), Tunable::call(PROPERTY_LOAD_OPTIONAL_CHANCE.p())) {
        v = optional_chain(t(ctx), v);
    }
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static PROPERTY_STORE_WRITABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_writable_chance() {
    Tunable::construct(PROPERTY_STORE_WRITABLE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.PropertyStore.writable_chance".as_ptr(), __size: 40, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a store to a value of known type uses a property that a store changes, for example lastIndex of a regexp or length of an array".as_ptr(), __size: 143, _of: std::marker::PhantomData });
}

pub static PROPERTY_STORE_KEEP_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_property_store_keep_type_chance() {
    Tunable::construct(
        PROPERTY_STORE_KEEP_TYPE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PropertyStore.keep_type_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a store to a known key stores a value of the type that the key had".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_property_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut object = CodeGen::object_like(cg);
    if (*object).base.is::<{ ObjectExpression::KIND as u8 }>() || (*object).base.is::<{ ArrayExpression::KIND as u8 }>()
    {
        // Bind literals first so that the store is observable.
        let decl = CodeGen::declare(
            cg,
            object,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"obj".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        push(out, decl);
        object = ast_builder::id(
            t(ctx),
            (*Node::cast::<Identifier>(
                (**VectorVariableDeclarator::index(
                    &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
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
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(object as *mut Node);
        if !id.is_null() {
            for v in rt::each(
                VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
                VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
            ) {
                if eq((*v).name, (*id).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::for_type((*ctx).env, type_);
        if !bt.is_null() && !VectorStringViewAllocator::empty(&raw const (*bt).writable) {
            target = CodeGen::property_with_name(
                cg,
                object,
                *Random::pick::<basic_string_view<i8, CharTraitsI8>>(r, &raw const (*bt).writable),
            );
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
    if OptionalStorageBaseKnownKey::has_value_3(&raw const key.base.base.base.base.base)
        && Random::chance(r, Tunable::call(PROPERTY_STORE_KEEP_TYPE_CHANCE.p()))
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ElementLoad.variable_key_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the index is a visible number variable rather than a generated key".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ELEMENT_LOAD_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_load_optional_chance() {
    Tunable::construct(
        ELEMENT_LOAD_OPTIONAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ElementLoad.optional_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the load is an optional chain (a?.[i])".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_element_load(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
    push(
        out,
        CodeGen::declare(
            cg,
            load,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static ELEMENT_STORE_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_element_store_variable_key_chance() {
    Tunable::construct(
        ELEMENT_STORE_VARIABLE_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ElementStore.variable_key_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the index is a visible number variable rather than a generated key".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_element_store(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
    out: *mut VectorStatementPtrAllocator,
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MethodCall.declare_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub static METHOD_CALL_KEY_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_key_variable_chance() {
    Tunable::construct(METHOD_CALL_KEY_VARIABLE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.MethodCall.key_variable_chance".as_ptr(), __size: 41, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the method name goes to a const first and the call reads the method with it (o[k](...))".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static METHOD_CALL_TYPED_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_method_call_typed_receiver_chance() {
    Tunable::construct(METHOD_CALL_TYPED_RECEIVER_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.MethodCall.typed_receiver_chance".as_ptr(), __size: 43, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the receiver is a visible variable of a builtin type with its own methods, if there is one (Fuzzilli's MethodCallGenerator calls the methods of the receiver's type)".as_ptr(), __size: 181, _of: std::marker::PhantomData });
}

/// The result type of `object.name(...)` in the model, or Unknown.
pub unsafe fn method_result_type(
    ctx: *mut GenContext,
    object: *mut Expression,
    name: basic_string_view<i8, CharTraitsI8>,
) -> JsType {
    let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(object as *mut Node);
    if id.is_null() {
        return JsType::Unknown;
    }
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if !eq((*v).name, (*id).name) {
            continue;
        }
        let bt = Environment::for_type((*ctx).env, (*v).type_);
        if !bt.is_null() {
            for m in rt::each(
                VectorBuiltinFunction::begin_const(&raw const (*bt).methods).__i,
                VectorBuiltinFunction::end_const(&raw const (*bt).methods).__i,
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
pub unsafe fn gen_method_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
    let callee = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>(
        (*Node::cast::<CallExpression>(call as *mut Node)).callee as *mut Node,
    );
    let mut result = JsType::Unknown;
    if !callee.is_null() && !(*callee).computed {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*callee).property as *mut Node);
        if !id.is_null() {
            result = method_result_type(ctx, object, (*id).name);
        }
    }
    if !callee.is_null() && Random::chance(r, Tunable::call(METHOD_CALL_KEY_VARIABLE_CHANCE.p())) {
        // The name goes to a const k, and the call reads the method with o[k].
        let mut name = basic_string_view::<i8, CharTraitsI8>::new();
        if !(*callee).computed {
            let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*callee).property as *mut Node);
            if !id.is_null() {
                name = (*id).name;
            }
        } else {
            let key = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>((*callee).property as *mut Node);
            if !key.is_null() {
                name = Tree::intern(t, <basic_string<i8>>::to_string_view(&raw const (*key).value));
            }
        }
        if !name.empty() {
            push(
                out,
                CodeGen::declare(
                    cg,
                    str_(t, name) as *mut Expression,
                    JsType::String,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"k".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            (*callee).property = ast_builder::id(t, last_declared(ctx)) as *mut Expression;
            (*callee).computed = true;
        }
    }
    if Random::chance(r, Tunable::call(METHOD_CALL_DECLARE_CHANCE.p())) {
        // The result type lets later calls use the result (an iterator of
        // m.keys(), the Temporal.Duration of d.until(x)).
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                result,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static FUNCTION_CALL_UNTYPED_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_untyped_callee_chance() {
    Tunable::construct(
        FUNCTION_CALL_UNTYPED_CALLEE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionCall.untyped_callee_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of calling an untyped variable when no function variable is visible".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_CALL_CALL_APPLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_call_apply_chance() {
    Tunable::construct(
        FUNCTION_CALL_CALL_APPLY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionCall.call_apply_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of f.call(thisArg, ...)/f.apply(thisArg, [...]) rather than a direct call".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FUNCTION_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_function_call_declare_chance() {
    Tunable::construct(
        FUNCTION_CALL_DECLARE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FunctionCall.declare_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_function_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
        rt::scoped!(VectorExpressionPtrAllocator, typed = VectorExpressionPtrAllocator::new());
        if !info.is_null() && !VectorJsType::empty(&raw const (*info).parameters) {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
                CodeGen::arguments_for(t.p(), cg, &raw const (*info).parameters);
                VectorExpressionPtrAllocator::assign_move(&raw mut typed, t.live());
            }
        }
        if Random::coin(r) {
            rt::object!(
                args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<
                    *mut Expression,
                > {
                    __begin: &[CodeGen::object_like(cg)] as *const [*mut Expression; 1] as *const *mut Expression,
                    __size: 1
                })
            );
            if VectorExpressionPtrAllocator::empty(&raw const typed) {
                VectorExpressionPtrAllocator::push_back_move_move(args, CodeGen::value(cg, JsType::Unknown, 1));
            }
            VectorExpressionPtrAllocator::insert_with_last(
                args,
                __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::end(args)),
                VectorExpressionPtrAllocator::begin(&raw mut typed),
                VectorExpressionPtrAllocator::end(&raw mut typed),
            );
            call = call_method(
                self::t(ctx),
                callee as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"call".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
            ) as *mut Expression;
        } else {
            let list: *mut Expression = {
                rt::temp!(t, VectorExpressionPtrAllocator);
                if VectorExpressionPtrAllocator::empty(&raw const typed) {
                    CodeGen::array_literal(cg, 1)
                } else {
                    array(self::t(ctx), {
                        VectorExpressionPtrAllocator::construct_copy(t.p(), &raw const typed);
                        t.live()
                    }) as *mut Expression
                }
            };
            {
                let mut t = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                call = call_method(
                    self::t(ctx),
                    callee as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"apply".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [CodeGen::object_like(cg), list];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression;
            }
        }
    }
    if Random::chance(r, Tunable::call(FUNCTION_CALL_DECLARE_CHANCE.p())) {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static BUILTIN_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_call_declare_chance() {
    Tunable::construct(
        BUILTIN_CALL_DECLARE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinCall.declare_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_builtin_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let call = CodeGen::builtin_call(cg);
    if Random::chance(r, Tunable::call(BUILTIN_CALL_DECLARE_CHANCE.p())) {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                Builder::guess_type(call),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static CONSTRUCT_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_construct_max_args() {
    Tunable::construct(
        CONSTRUCT_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Construct.max_args".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments passed to new on a visible class or function".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_construct(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut v: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::coin(r) {
        let id = CodeGen::variable(cg, JsType::Class);
        if !id.is_null() {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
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
                rt::temp!(t, VectorExpressionPtrAllocator);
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
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            Builder::guess_type(v),
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_type_check(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = match Random::index(r, 4) {
        0 => unary(t(ctx), UnaryOp::Typeof, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
        1 => {
            let mut ctor = CodeGen::variable(cg, JsType::Class) as *mut Expression;
            if ctor.is_null() {
                ctor = id(
                    t(ctx),
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"Object".as_ptr(),
                                c"Array".as_ptr(),
                                c"Function".as_ptr(),
                                c"Error".as_ptr(),
                                c"Map".as_ptr(),
                                c"Set".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size: 6,
                        },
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
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"undefined".as_ptr(),
                            c"object".as_ptr(),
                            c"boolean".as_ptr(),
                            c"number".as_ptr(),
                            c"bigint".as_ptr(),
                            c"string".as_ptr(),
                            c"symbol".as_ptr(),
                            c"function".as_ptr(),
                        ] as *const [*const i8; 8] as *const *const i8,
                        __size: 8,
                    },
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
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            Builder::guess_type(v),
            basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static SPREAD_CALL_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_method_chance() {
    Tunable::construct(SPREAD_CALL_METHOD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.SpreadCall.method_chance".as_ptr(), __size: 35, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the spread goes to a method call on an object (o.m(...arr), o[\"m\"](...arr)) rather than to a function call".as_ptr(), __size: 123, _of: std::marker::PhantomData });
}

pub static SPREAD_CALL_CONSTRUCT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_construct_chance() {
    Tunable::construct(
        SPREAD_CALL_CONSTRUCT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpreadCall.construct_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a function call spread is a new C(...it) of a visible class instead".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPREAD_CALL_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_max_args() {
    Tunable::construct(
        SPREAD_CALL_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpreadCall.max_args".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments of a function call with spreads".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPREAD_CALL_SPREAD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_spread_call_spread_chance() {
    Tunable::construct(
        SPREAD_CALL_SPREAD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpreadCall.spread_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that each further argument is a spread too".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

/// Spreads take any iterable kind: strings, Maps, Sets, typed arrays,
/// iterators and generator objects (any_iterable), several times in one call,
/// as in Fuzzilli's *CallWithSpreadGenerator (CodeGenerators.swift:2283-2373).
pub unsafe fn gen_spread_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    if Random::chance(r, Tunable::call(SPREAD_CALL_METHOD_CHANCE.p())) {
        let object = CodeGen::object_like(cg);
        let call =
            Node::cast::<CallExpression>(CodeGen::method_call(cg, object, Builder::guess_type(object)) as *mut Node);
        if VectorExpressionPtrAllocator::empty(&raw const (*call).arguments)
            || !(**VectorExpressionPtrAllocator::back(&raw mut (*call).arguments))
                .base
                .is::<{ SpreadElement::KIND as u8 }>()
        {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut (*call).arguments,
                spread(t(ctx), any_iterable(cg)) as *mut Expression,
            );
        }
        push(
            out,
            CodeGen::declare(
                cg,
                call as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        return true;
    }
    // The first spread is at a random position, the other arguments are
    // spreads or values.
    let n: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(SPREAD_CALL_MAX_ARGS.p()) as usize) as i32);
    let first = Random::index(r, n as usize);
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    for i in 0..n {
        if i as usize == first || Random::chance(r, Tunable::call(SPREAD_CALL_SPREAD_CHANCE.p())) {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut args,
                spread(t(ctx), any_iterable(cg)) as *mut Expression,
            );
        } else {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::value(cg, JsType::Unknown, 1));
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
                    &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
                ) as *mut Expression,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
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
            ast_builder::call(t(ctx), callee, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0)
                as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.CountedLoop.max_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the loop body".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COUNTED_LOOP_LITERAL_COUNT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_literal_count_chance() {
    Tunable::construct(
        COUNTED_LOOP_LITERAL_COUNT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.CountedLoop.literal_count_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop bound is a literal count rather than a computed number".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COUNTED_LOOP_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_length_chance() {
    Tunable::construct(COUNTED_LOOP_LENGTH_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.CountedLoop.length_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the loop bound is the length of a visible variable (no iteration if the value has no length)".as_ptr(), __size: 109, _of: std::marker::PhantomData });
}

pub static COUNTED_LOOP_ZERO_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_counted_loop_zero_chance() {
    Tunable::construct(
        COUNTED_LOOP_ZERO_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.CountedLoop.zero_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop bound is 0, so that the body never runs and its feedback stays empty"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

/// `v.length` for a visible variable that is not null or undefined, or
/// nullptr. An untyped variable gets `v?.length`, because it can be
/// undefined, for example a parameter without an argument.
pub unsafe fn length_of_variable(ctx: *mut GenContext) -> *mut Expression {
    rt::scoped!(VectorVariablePtrAllocator, candidates = VectorVariablePtrAllocator::new());
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if matches!((*v).type_, JsType::Nullish)
            || (eq(
                (*v).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !(*ctx).syntax.has_arguments)
        {
            continue;
        }
        VectorVariablePtrAllocator::push_back_move_move(&raw mut candidates, v);
    }
    if VectorVariablePtrAllocator::empty(&raw const candidates) {
        return std::ptr::null_mut::<Expression>();
    }
    let v = *Random::pick_ref::<*const Variable>(GenContext::rng(ctx), &raw mut candidates);
    let length = member(
        t(ctx),
        id(t(ctx), (*v).name) as *mut Expression,
        basic_string_view::<i8, CharTraitsI8> { __data: c"length".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) as *mut Expression;
    if matches!((*v).type_, JsType::Unknown) { optional_chain(t(ctx), length) } else { length }
}

pub unsafe fn gen_counted_loop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
            block(t(ctx), &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static WHILE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_max_statements() {
    Tunable::construct(
        WHILE_LOOP_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WhileLoop.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the loop body".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static WHILE_LOOP_DO_WHILE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_while_loop_do_while_chance() {
    Tunable::construct(
        WHILE_LOOP_DO_WHILE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WhileLoop.do_while_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of do-while rather than while".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_while_loop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Bounded: let n = 0; while (cond && n++ < N) { ... }
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
                block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
                test,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            while_(t, test, block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement)
                as *mut Statement,
        );
    }
    true
}

pub static FOR_OF_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_max_statements() {
    Tunable::construct(
        FOR_OF_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOf.max_statements".as_ptr(),
            __size: 31,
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

pub static FOR_OF_AWAIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_await_chance() {
    Tunable::construct(
        FOR_OF_AWAIT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOf.await_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of for await when in an async context".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_CONST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_const_chance() {
    Tunable::construct(
        FOR_OF_CONST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOf.const_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop variable is const rather than let".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_for_of(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            iterable = call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Object".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::coin(r) {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"keys".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    }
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
            ) as *mut Expression;
        }
        _ => {}
    }
    if iterable.is_null() {
        iterable = CodeGen::array_literal(cg, 1);
    }
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, name, JsType::Unknown, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
            is_await,
        ) as *mut Statement,
    );
    true
}

pub static FOR_IN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_max_statements() {
    Tunable::construct(
        FOR_IN_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForIn.max_statements".as_ptr(),
            __size: 31,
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

pub static FOR_IN_TOUCH_PROPERTY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_in_touch_property_chance() {
    Tunable::construct(
        FOR_IN_TOUCH_PROPERTY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForIn.touch_property_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the body starts by loading obj[k] when the object is a variable".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_for_in(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"k".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let object = CodeGen::object_like(cg);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, name, JsType::String, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
        VectorStatementPtrAllocator::insert_move(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body)),
            &mut CodeGen::declare(
                &raw mut icg,
                index(
                    t,
                    id(t, (*Node::cast::<Identifier>(object as *mut Node)).name) as *mut Expression,
                    id(t, name) as *mut Expression,
                ) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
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
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static IF_ELSE_ELSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_if_else_else_chance() {
    Tunable::construct(
        IF_ELSE_ELSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IfElse.else_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the if has an else branch".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_if_else(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(
        VectorStatementPtrAllocator,
        consequent = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
    );
    let mut alternate: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::chance(r, Tunable::call(IF_ELSE_ELSE_CHANCE.p())) {
        rt::object!(
            VectorStatementPtrAllocator,
            alt = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
        );
        alternate = block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(alt)).0) as *mut Statement;
    }
    push(
        out,
        if_(
            t,
            CodeGen::condition(cg, 0),
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(consequent)).0) as *mut Statement,
            alternate,
        ) as *mut Statement,
    );
    true
}

pub static SWITCH_MAX_CASES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_max_cases() {
    Tunable::construct(
        SWITCH_MAX_CASES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Switch.max_cases".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most case clauses, not counting default".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SWITCH_CASE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_case_max_statements() {
    Tunable::construct(
        SWITCH_CASE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Switch.case_max_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in a case or default body".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SWITCH_BREAK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_break_chance() {
    Tunable::construct(
        SWITCH_BREAK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Switch.break_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a case ends with break".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SWITCH_INTEGER_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_integer_label_chance() {
    Tunable::construct(
        SWITCH_INTEGER_LABEL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Switch.integer_label_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a case label is an integer literal rather than an arbitrary value".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SWITCH_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_switch_default_chance() {
    Tunable::construct(
        SWITCH_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Switch.default_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the switch has a default clause".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_switch(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let discriminant = CodeGen::value(cg, if Random::coin(r) { JsType::Number } else { JsType::Unknown }, 0);
    rt::scoped!(VectorSwitchCase, cases = VectorSwitchCase::new());
    let n: i32 = 1i32.wrapping_add(Random::small_count(r, Tunable::as_int(SWITCH_MAX_CASES.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        rt::object!(inner = GenContext::inner(ctx, false, true));
        let mut icg = CodeGen::new(inner);
        rt::object!(
            VectorStatementPtrAllocator,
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
            VectorStatementPtrAllocator::push_back_move_move(
                body,
                break_(t, basic_string_view::<i8, CharTraitsI8>::new()) as *mut Statement,
            );
        }
        VectorSwitchCase::push_back_move_move(
            &raw mut cases,
            case(
                t,
                if Random::chance(r, Tunable::call(SWITCH_INTEGER_LABEL_CHANCE.p())) {
                    CodeGen::integer(cg)
                } else {
                    CodeGen::value(cg, JsType::Unknown, 1)
                },
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            ),
        );
    }
    if Random::chance(r, Tunable::call(SWITCH_DEFAULT_CHANCE.p())) {
        rt::object!(inner = GenContext::inner(ctx, false, true));
        let mut icg = CodeGen::new(inner);
        rt::object!(
            VectorStatementPtrAllocator,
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
        VectorSwitchCase::insert_move(
            &raw mut cases,
            __wrap_iter::<*const *mut SwitchCase>::from_ptr(
                VectorSwitchCase::begin(&raw mut cases)
                    .add(Random::index(r, VectorSwitchCase::size(&raw const cases).wrapping_add(1)) as isize),
            ),
            &mut case(
                t,
                std::ptr::null_mut::<Expression>(),
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            ),
        );
    }
    push(out, switch(t, discriminant, &mut rt::scoped(VectorSwitchCase::new_move(&raw mut cases)).0) as *mut Statement);
    true
}

pub static TRY_CATCH_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_throw_chance() {
    Tunable::construct(
        TRY_CATCH_THROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.throw_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the try block ends with a throw".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_CATCH_PARAM_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_param_chance() {
    Tunable::construct(
        TRY_CATCH_PARAM_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.param_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the catch clause binds the exception".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_CATCH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_handler_max_statements() {
    Tunable::construct(
        TRY_CATCH_HANDLER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.handler_max_statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the catch handler".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_CATCH_FINALLY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_chance() {
    Tunable::construct(
        TRY_CATCH_FINALLY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.finally_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a finally block".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_CATCH_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_finally_max_statements() {
    Tunable::construct(
        TRY_CATCH_FINALLY_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.finally_max_statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the finally block".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_CATCH_RICH_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_chance() {
    Tunable::construct(TRY_CATCH_RICH_HANDLER_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.TryCatch.rich_handler_chance".as_ptr(), __size: 39, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the catch handler gets a full nested body (loops, and await or yield where the function allows them)".as_ptr(), __size: 117, _of: std::marker::PhantomData });
}

pub static TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_catch_rich_handler_max_statements() {
    Tunable::construct(
        TRY_CATCH_RICH_HANDLER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryCatch.rich_handler_max_statements".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in such a catch handler".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_try_catch(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(
        VectorStatementPtrAllocator,
        block = inner_body(ctx, cg, false, false, Tunable::as_int(INNER_BODY_MAX_STATEMENTS.p()))
    );
    if Random::chance(r, Tunable::call(TRY_CATCH_THROW_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back_move_move(
            block,
            throw(t, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Statement,
        );
    }
    let param: basic_string_view<i8, CharTraitsI8> = if Random::chance(r, Tunable::call(TRY_CATCH_PARAM_CHANCE.p())) {
        Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )
    } else {
        basic_string_view::<i8, CharTraitsI8>::new()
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
    rt::object!(VectorStatementPtrAllocator, handler = CodeGen::body(&raw mut icg, inner, handler_statements));
    if Random::chance(r, Tunable::call(TRY_CATCH_FINALLY_CHANCE.p())) {
        rt::object!(
            VectorStatementPtrAllocator,
            finalizer = inner_body(ctx, cg, false, false, Tunable::as_int(TRY_CATCH_FINALLY_MAX_STATEMENTS.p()))
        );
        push(
            out,
            try_(
                t,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(block)).0,
                param,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(handler)).0,
                finalizer,
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            try_(
                t,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(block)).0,
                param,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(handler)).0,
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement,
        );
    }
    true
}

pub static THROW_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_chance() {
    Tunable::construct(
        THROW_HANDLER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Throw.handler_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the catch handler gets statements, which can use the exception".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static THROW_HANDLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_throw_handler_max_statements() {
    Tunable::construct(
        THROW_HANDLER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Throw.handler_max_statements".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in such a catch handler".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_throw(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let error = Random::coin(r);
    let value: *mut Expression = if error {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            make(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"Error".as_ptr(),
                                c"TypeError".as_ptr(),
                                c"RangeError".as_ptr(),
                                c"SyntaxError".as_ptr(),
                            ] as *const [*const i8; 4] as *const *const i8,
                            __size: 4,
                        },
                    )),
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::string(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    } else {
        CodeGen::value(cg, JsType::Unknown, 1)
    };
    // Only inside a try so that execution continues.
    rt::object!(
        block = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[throw(t, value) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size: 1
        })
    );
    let param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::scoped!(VectorStatementPtrAllocator, handler = VectorStatementPtrAllocator::new());
    if Random::chance(r, Tunable::call(THROW_HANDLER_CHANCE.p())) {
        rt::object!(inner = GenContext::inner(ctx, false, false));
        GenContext::declare(inner, param, if error { JsType::Error } else { JsType::Unknown }, false);
        let mut icg = CodeGen::new(inner);
        {
            rt::temp!(t_3, VectorStatementPtrAllocator);
            CodeGen::body(
                t_3.p(),
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(THROW_HANDLER_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            VectorStatementPtrAllocator::assign_move(&raw mut handler, t_3.live());
        }
    }
    push(
        out,
        try_(
            t,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(block)).0,
            param,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut handler)).0,
            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        ) as *mut Statement,
    );
    true
}

pub static LABELED_BLOCK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_block_max_statements() {
    Tunable::construct(
        LABELED_BLOCK_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledBlock.max_statements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the labeled block".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_labeled_block(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let label = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"L".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(ctx, false, false));
    VectorStringViewAllocator::push_back(&raw mut (*inner).syntax.labels, label);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
        VectorStatementPtrAllocator::insert_move(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                VectorStatementPtrAllocator::begin(body)
                    .add(Random::index(r, VectorStatementPtrAllocator::size(body).wrapping_add(1)) as isize),
            ),
            &mut (if_(
                t,
                CodeGen::condition(&raw mut icg, 1),
                break_(t, label) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    } else {
        VectorStatementPtrAllocator::push_back_move_move(body, break_(t, label) as *mut Statement);
    }
    push(
        out,
        labeled(t, label, block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement)
            as *mut Statement,
    );
    true
}

pub static RETURN_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_value_chance() {
    Tunable::construct(
        RETURN_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Return.value_chance".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the return has a value".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RETURN_CONDITIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_conditional_chance() {
    Tunable::construct(
        RETURN_CONDITIONAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Return.conditional_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the return is guarded by an if (keeping the rest of the function reachable)"
                .as_ptr(),
            __size: 92,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_return(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    // Conditional returns keep the rest of the function reachable.
    let ret_ = return_(
        self::t(ctx),
        if Random::chance(r, Tunable::call(RETURN_VALUE_CHANCE.p())) {
            CodeGen::value(cg, JsType::Unknown, 0)
        } else {
            std::ptr::null_mut::<Expression>()
        },
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(RETURN_CONDITIONAL_CHANCE.p())) {
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            push(
                out,
                if_(
                    self::t(ctx),
                    CodeGen::condition(cg, 0),
                    block(self::t(ctx), {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t = [ret_];
                                    &raw const t
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    }) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
        }
    } else {
        push(out, ret_);
    }
    true
}

pub static BREAK_CONTINUE_LABEL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_break_continue_label_chance() {
    Tunable::construct(
        BREAK_CONTINUE_LABEL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BreakContinue.label_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the break or continue names an enclosing label (a loop label for continue)"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) also name a label.
pub unsafe fn gen_break_continue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // The loop labels that are still in reach.
    rt::scoped!(VectorStringViewAllocator, loop_labels = VectorStringViewAllocator::new());
    for label in rt::values(
        VectorStringViewAllocator::begin(&raw mut (*ctx).syntax.loop_labels).__i,
        VectorStringViewAllocator::end(&raw mut (*ctx).syntax.loop_labels).__i,
    ) {
        if !eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin(&raw mut (*ctx).syntax.labels),
                VectorStringViewAllocator::end(&raw mut (*ctx).syntax.labels),
                &raw const label,
            ),
            VectorStringViewAllocator::end(&raw mut (*ctx).syntax.labels),
        ) {
            VectorStringViewAllocator::push_back(&raw mut loop_labels, label);
        }
    }
    let labeled = Random::chance(r, Tunable::call(BREAK_CONTINUE_LABEL_CHANCE.p()));
    let s: *mut Statement = if (*ctx).syntax.in_loop && Random::coin(r) {
        continue_(
            t,
            if labeled && !VectorStringViewAllocator::empty(&raw const loop_labels) {
                *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut loop_labels)
            } else {
                basic_string_view::<i8, CharTraitsI8>::new()
            },
        ) as *mut Statement
    } else {
        break_(
            t,
            if labeled && !VectorStringViewAllocator::empty(&raw const (*ctx).syntax.labels) {
                *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut (*ctx).syntax.labels)
            } else {
                basic_string_view::<i8, CharTraitsI8>::new()
            },
        ) as *mut Statement
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        push(
            out,
            if_(
                t,
                CodeGen::condition(cg, 0),
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [s];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    true
}

// --- JIT
// ------------------------------------------------------------------------

/// Picks a function to compile: a visible function variable, or a fresh one.
/// `*is_generator` tells if the function is a fresh generator function.
pub unsafe fn function_for_jit(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    is_generator: *mut bool,
) -> *mut Identifier {
    if !is_generator.is_null() {
        *is_generator = false;
    }
    let f = CodeGen::variable(cg, JsType::Function);
    if !f.is_null() {
        return f;
    }
    rt::scoped!(VectorStatementPtrAllocator, decl = VectorStatementPtrAllocator::new());
    if !gen_function_decl(ctx, cg, &raw mut decl) {
        return std::ptr::null_mut::<Identifier>();
    }
    VectorStatementPtrAllocator::insert_with_last(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(out)),
        VectorStatementPtrAllocator::begin(&raw mut decl),
        VectorStatementPtrAllocator::end(&raw mut decl),
    );
    if !is_generator.is_null() {
        *is_generator =
            (*Node::cast::<FunctionDeclaration>(*VectorStatementPtrAllocator::front(&raw mut decl) as *mut Node))
                .base_function_data
                .is_generator;
    }
    // The declaration registered the name as the newest visible function.
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.max_warmup_calls".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most calls between %PrepareFunctionForOptimization and the optimization request".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_turbofan_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_TURBOFAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.turbofan_chance".as_ptr(),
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

pub static JIT_OPTIMIZE_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_extra_call_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.extra_call_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a second call of the optimized function".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_DEOPT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_deopt_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_DEOPT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.deopt_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a %DeoptimizeFunction followed by another call".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_constant_caller_chance() {
    Tunable::construct(JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitOptimize.constant_caller_chance".as_ptr(), __size: 45, _of: std::marker::PhantomData }, 0.2, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the optimized function is a new caller passing literal arguments to the warmed-up function".as_ptr(), __size: 107, _of: std::marker::PhantomData });
}

pub static JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_outline_callee_chance() {
    Tunable::construct(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitOptimize.outline_callee_chance".as_ptr(), __size: 44, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the optimized function is a new caller and the callee gets %NeverOptimizeFunction or %DisableEagerInlining".as_ptr(), __size: 123, _of: std::marker::PhantomData });
}

pub static JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_never_optimize_callee_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.never_optimize_callee_chance".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that an outlined callee gets %NeverOptimizeFunction rather than %DisableEagerInlining"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_CALLER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_caller_max_statements() {
    Tunable::construct(
        JIT_OPTIMIZE_CALLER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.caller_max_statements".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the caller of an outlined callee".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_caller_post_call_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.caller_post_call_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a generated caller runs statements after the inner call before returning"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_PREPARE_HELPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_prepare_helper_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.prepare_helper_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that another visible function is prepared for inlining before the warm-up calls"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_array_warmup_chance() {
    Tunable::construct(JIT_OPTIMIZE_ARRAY_WARMUP_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitOptimize.array_warmup_chance".as_ptr(), __size: 42, _of: std::marker::PhantomData }, 0.2, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that each warm-up call passes a new array literal first, so that the calls see arrays of different elements kinds".as_ptr(), __size: 125, _of: std::marker::PhantomData });
}

pub static JIT_OPTIMIZE_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_max_argument_lists() {
    Tunable::construct(
        JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.max_argument_lists".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most different argument lists among the calls of the function to optimize".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_warmup_reuse_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.warmup_reuse_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a warm-up call after the first one reuses an earlier argument list".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_optimized_reuse_chance() {
    Tunable::construct(
        JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitOptimize.optimized_reuse_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a call of the optimized function reuses an earlier argument list".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_OPTIMIZE_OTHER_TYPES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_optimize_other_types_chance() {
    Tunable::construct(JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitOptimize.other_types_chance".as_ptr(), __size: 41, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the first call of the optimized function passes arguments of other types than the warm-up, to force a deoptimization".as_ptr(), __size: 133, _of: std::marker::PhantomData });
}

pub unsafe fn gen_jit_optimize(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let mut is_generator = false;
    let f = function_for_jit(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    if !VectorStatementPtrAllocator::empty(out) {
        // A function that function_for_jit just declared: maybe a GC inside it.
        let decl = Node::as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(
            *VectorStatementPtrAllocator::back(out) as *mut Node,
        );
        if !decl.is_null()
            && !(*decl).base_function_data.name.is_null()
            && eq((*(*decl).base_function_data.name).name, (*f).name)
            && !(*decl).base_function_data.body.is_null()
        {
            maybe_insert_gc_native(ctx, cg, &raw mut (*(*decl).base_function_data.body).body);
        }
    }
    let mut name = (*f).name;
    let mut target_name = name;
    let constant_caller = Random::chance(r, Tunable::call(JIT_OPTIMIZE_CONSTANT_CALLER_CHANCE.p()));
    let outline_callee = Random::chance(r, Tunable::call(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p()));
    let wrapped_caller = constant_caller || outline_callee;
    if wrapped_caller {
        target_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"caller".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        );
        rt::object!(caller_ctx = GenContext::nested(ctx, true, false, false, false));
        let mut caller_cg = CodeGen::new(caller_ctx);
        rt::scoped!(VectorStatementPtrAllocator, caller_body = VectorStatementPtrAllocator::new());
        let mut inner_call: *mut Expression = if constant_caller {
            // Literal arguments, of the parameter types if they are known.
            rt::scoped!(VectorJsType, types = VectorJsType::new());
            let info = Builder::info_of((*ctx).builder, name);
            if !info.is_null() {
                VectorJsType::assign_x_vector_3(&raw mut types, &raw const (*info).parameters);
            }
            if VectorJsType::empty(&raw const types) {
                VectorJsType::assign_usize_usize(
                    &raw mut types,
                    1usize.wrapping_add(Random::index(r, 3)),
                    &JsType::Unknown,
                );
            }
            rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
            VectorExpressionPtrAllocator::reserve(&raw mut args, VectorJsType::size(&raw const types));
            for type_ in rt::values(VectorJsType::begin(&raw mut types).__i, VectorJsType::end(&raw mut types).__i) {
                VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::literal(cg, type_));
            }
            call(
                t,
                id(t, name) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression
        } else {
            {
                rt::temp!(t_2, VectorStatementPtrAllocator);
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
                VectorStatementPtrAllocator::assign_move(&raw mut caller_body, t_2.live());
            }
            CodeGen::call_with_arguments(&raw mut caller_cg, id(t, name) as *mut Expression, 3) as *mut Expression
        };
        if is_generator {
            // Without next(), the body of the generator does not run.
            inner_call = call_method(
                t,
                inner_call,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"next".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression;
        }
        if Random::chance(r, Tunable::call(JIT_OPTIMIZE_CALLER_POST_CALL_CHANCE.p())) {
            let res = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut caller_body,
                let_(t, res, inner_call) as *mut Statement,
            );
            GenContext::declare(caller_ctx, res, JsType::Unknown, false);
            rt::object!(
                VectorStatementPtrAllocator,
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
                VectorStatementPtrAllocator::begin(post_body).__i,
                VectorStatementPtrAllocator::end(post_body).__i,
            ) {
                VectorStatementPtrAllocator::push_back(&raw mut caller_body, stmt);
            }
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut caller_body,
                return_(t, id(t, res) as *mut Expression) as *mut Statement,
            );
        } else {
            VectorStatementPtrAllocator::push_back_move_move(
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
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut caller_body)).0,
                false,
                false,
            ) as *mut Statement,
        );
        GenContext::declare(ctx, target_name, JsType::Function, false);
        if outline_callee {
            // Mark the callee so that the optimized caller emits a non-inlined or
            // non-eagerly-inlined call.
            if Random::chance(r, Tunable::call(JIT_OPTIMIZE_NEVER_OPTIMIZE_CALLEE_CHANCE.p())) {
                {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            native(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"NeverOptimizeFunction".as_ptr(),
                                    __size: 21,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_3 = [id(t, name) as *mut Expression];
                                                &raw const t_3
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
            } else {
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
                                                t_2 = [id(t, name) as *mut Expression];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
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
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            native(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"DisableEagerInlining".as_ptr(),
                                    __size: 20,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [id(t, name) as *mut Expression];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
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
        } else {
            // The callee gets feedback too, so that the caller can inline it.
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
                                            t_2 = [id(t, name) as *mut Expression];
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
    } else if Random::chance(r, Tunable::call(JIT_OPTIMIZE_PREPARE_HELPER_CHANCE.p())) {
        rt::scoped!(VectorStringViewAllocator, helpers = VectorStringViewAllocator::new());
        for v in rt::each(
            VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
            VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
        ) {
            if matches!((*v).type_, JsType::Function) && !eq((*v).name, name) {
                VectorStringViewAllocator::push_back(&raw mut helpers, (*v).name);
            }
        }
        if !VectorStringViewAllocator::empty(&raw const helpers) {
            let helper = *VectorStringViewAllocator::index(
                &raw mut helpers,
                Random::index(r, VectorStringViewAllocator::size(&raw const helpers)),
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
                                __data: c"PrepareFunctionForOptimization".as_ptr(),
                                __size: 30,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [id(t, helper) as *mut Expression];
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
            if Random::chance(r, Tunable::call(JIT_OPTIMIZE_OUTLINE_CALLEE_CHANCE.p())) {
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
                                    __data: c"DisableEagerInlining".as_ptr(),
                                    __size: 20,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [id(t, helper) as *mut Expression];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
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
                        __data: c"PrepareFunctionForOptimization".as_ptr(),
                        __size: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, target_name) as *mut Expression];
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
        rt::temp!(t_2, functional::function<*mut VectorExpressionPtrAllocator>);
        <functional::function<*mut VectorExpressionPtrAllocator>>::construct::<GenJitOptimizeClosure>(
            t_2.p(),
            GenJitOptimizeClosure { cg, t: &raw mut t, name: &raw mut name },
        );
        ArgumentLists::construct(lists, cg, t_2.live(), Tunable::as_int(JIT_OPTIMIZE_MAX_ARGUMENT_LISTS.p()));
    }
    let _lists = rt::guard(lists);
    let other_types = Random::chance(r, Tunable::call(JIT_OPTIMIZE_OTHER_TYPES_CHANCE.p()));
    let call_target = GenJitOptimizeClosure_2 {
        wrapped_caller: &raw const wrapped_caller,
        cg,
        t: &raw mut t,
        target_name: &raw mut target_name,
        lists,
        other_types: &raw const other_types,
        name: &raw mut name,
        array_warmup: &raw const array_warmup,
        is_generator: &raw mut is_generator,
    };
    let warmup: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(JIT_OPTIMIZE_MAX_WARMUP_CALLS.p()).wrapping_sub(1),
        0.5,
    ));
    for i in 0..warmup {
        push(out, GenJitOptimizeClosure_2::call(&raw const call_target, true, i));
    }
    let tier: *const i8 = if Random::chance(r, Tunable::call(JIT_OPTIMIZE_TURBOFAN_CHANCE.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(t, basic_string_view::<i8, CharTraitsI8>::from_s(tier), {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [id(t, target_name) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
            ),
        );
    }
    push(out, GenJitOptimizeClosure_2::call(&raw const call_target, false, 0));
    if Random::chance(r, Tunable::call(JIT_OPTIMIZE_EXTRA_CALL_CHANCE.p())) {
        push(out, GenJitOptimizeClosure_2::call(&raw const call_target, false, 1));
    }
    if Random::chance(r, Tunable::call(JIT_OPTIMIZE_DEOPT_CHANCE.p())) {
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
                            __data: c"DeoptimizeFunction".as_ptr(),
                            __size: 18,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [id(t, target_name) as *mut Expression];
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
        push(out, GenJitOptimizeClosure_2::call(&raw const call_target, false, 2));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitOptimizeClosure {
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
}

impl GenJitOptimizeClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorExpressionPtrAllocator, this: *const Self) {
        VectorExpressionPtrAllocator::construct_copy(
            ret,
            &raw const (*CodeGen::call_with_arguments((*this).cg, id(*(*this).t, *(*this).name) as *mut Expression, 3))
                .arguments,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitOptimizeClosure_2 {
    pub wrapped_caller: *const bool,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub target_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub lists: *mut ArgumentLists,
    pub other_types: *const bool,
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
    pub array_warmup: *const bool,
    pub is_generator: *mut bool,
}

impl GenJitOptimizeClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, warmup: bool, call_idx: i32) -> *mut Statement {
        if *(*this).wrapped_caller {
            return CodeGen::stmt(
                (*this).cg,
                ast_builder::call(
                    *(*this).t,
                    id(*(*this).t, *(*this).target_name) as *mut Expression,
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression,
            );
        }
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        if warmup {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
                ArgumentLists::next(
                    t.p(),
                    (*this).lists,
                    if call_idx == 0 { 1.0 } else { Tunable::call(JIT_OPTIMIZE_WARMUP_REUSE_CHANCE.p()) },
                );
                VectorExpressionPtrAllocator::assign_move(&raw mut args, t.live());
            }
        } else if call_idx == 0 && *(*this).other_types {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
                ArgumentLists::other_types(t.p(), (*this).lists);
                VectorExpressionPtrAllocator::assign_move(&raw mut args, t.live());
            }
        }
        if !warmup && VectorExpressionPtrAllocator::empty(&raw const args) {
            {
                rt::temp!(t, VectorExpressionPtrAllocator);
                ArgumentLists::next(t.p(), (*this).lists, Tunable::call(JIT_OPTIMIZE_OPTIMIZED_REUSE_CHANCE.p()));
                VectorExpressionPtrAllocator::assign_move(&raw mut args, t.live());
            }
        }
        let call = ast_builder::call(
            *(*this).t,
            id(*(*this).t, *(*this).name) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
        );
        if warmup && *(*this).array_warmup {
            VectorExpressionPtrAllocator::insert_move(
                &raw mut (*call).arguments,
                __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(
                    &raw mut (*call).arguments,
                )),
                &mut CodeGen::array_literal((*this).cg, 1),
            );
        }
        if *(*this).is_generator {
            return CodeGen::stmt(
                (*this).cg,
                call_method(
                    *(*this).t,
                    call as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"next".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression,
            );
        }
        CodeGen::stmt((*this).cg, call as *mut Expression)
    }
}

impl Call<VectorExpressionPtrAllocator> for GenJitOptimizeClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut VectorExpressionPtrAllocator, this: *const Self) { GenJitOptimizeClosure::call(ret, this) }
}

pub unsafe fn gen_jit_baseline(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let t = self::t(ctx);
    let f = function_for_jit(ctx, cg, out, std::ptr::null_mut::<bool>());
    if f.is_null() {
        return false;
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
                        __data: c"CompileBaseline".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [f as *mut Expression];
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Deopt.deoptimize_function_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of %DeoptimizeFunction(f) rather than %NeverOptimizeFunction(f)".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_deopt(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::coin(r) {
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DeoptimizeNow".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression,
            ),
        );
        return true;
    }
    let f = CodeGen::variable(cg, JsType::Function);
    if f.is_null() {
        return false;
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
                    if Random::chance(r, Tunable::call(DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p())) {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"DeoptimizeFunction".as_ptr(),
                            __size: 18,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"NeverOptimizeFunction".as_ptr(),
                            __size: 21,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [f as *mut Expression];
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

pub static OSR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_statements() {
    Tunable::construct(
        OSR_LOOP_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.OsrLoop.max_statements".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the OSR loop body".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OSR_LOOP_MIN_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_min_trigger_iteration() {
    Tunable::construct(
        OSR_LOOP_MIN_TRIGGER_ITERATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.OsrLoop.min_trigger_iteration".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        256.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"earliest loop iteration at which %OptimizeOsr/%BaselineOsr is requested".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OSR_LOOP_MAX_TRIGGER_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_max_trigger_iteration() {
    Tunable::construct(
        OSR_LOOP_MAX_TRIGGER_ITERATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.OsrLoop.max_trigger_iteration".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        5e01,
        1.0,
        256.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"latest loop iteration at which %OptimizeOsr/%BaselineOsr is requested".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static OSR_LOOP_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_osr_loop_function_chance() {
    Tunable::construct(OSR_LOOP_FUNCTION_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.OsrLoop.function_chance".as_ptr(), __size: 34, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the loop is in a new function that gets %PrepareFunctionForOptimization before its call".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub unsafe fn gen_osr_loop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // The loop runs here, or in a new function that gets
    // %PrepareFunctionForOptimization before its call. Then the OSR request
    // finds a function with feedback.
    let in_function = Random::chance(r, Tunable::call(OSR_LOOP_FUNCTION_CHANCE.p()));
    rt::object!(function_ctx = GenContext::nested(ctx, true, false, false, false));
    let at: *mut GenContext = if in_function { function_ctx } else { ctx };
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(at, true, false));
    GenContext::declare(inner, counter, JsType::Number, false);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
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
            if Random::coin(r) {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"OptimizeOsr".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"BaselineOsr".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                }
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression,
    );
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::insert_move(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body)),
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
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [osr];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    }
    let loop_ = counted_loop(
        t,
        counter,
        num(
            t,
            Random::pick_initializer_list::<f64>(
                r,
                initializer_list::<f64> {
                    __begin: &[5.0f64, 7.0, 10.0, 20.0, 100.0] as *const [f64; 5] as *const f64,
                    __size: 5,
                },
            ),
        ) as *mut Expression,
        block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
    ) as *mut Statement;
    if !in_function {
        push(out, loop_);
        return true;
    }
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_2, VectorStringViewAllocator);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        *t_2.p() = VectorStringViewAllocator::new();
        push(
            out,
            function_decl(
                t,
                name,
                t_2.live(),
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [loop_];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, name, JsType::Function, false);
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
                                    t_2 = [id(t, name) as *mut Expression];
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
    push(
        out,
        CodeGen::stmt(
            cg,
            call(t, id(t, name) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
        ),
    );
    true
}

pub static JIT_TRICKY_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_iterations() {
    Tunable::construct(
        JIT_TRICKY_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.iterations".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        5e01,
        1e01,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterations of each loop that calls the function".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_params() {
    Tunable::construct(
        JIT_TRICKY_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.max_params".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters after the iteration count".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_statements() {
    Tunable::construct(
        JIT_TRICKY_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in each part of the function body and in a gated block".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_ONE_ITERATION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_one_iteration_chance() {
    Tunable::construct(
        JIT_TRICKY_ONE_ITERATION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.one_iteration_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that gated code runs in one iteration (i === k) rather than in every m-th iteration"
                .as_ptr(),
            __size: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_LATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_late_chance() {
    Tunable::construct(
        JIT_TRICKY_LATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.late_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the one iteration is among the last ones".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_LATE_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_late_iterations() {
    Tunable::construct(
        JIT_TRICKY_LATE_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.late_iterations".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"number of last iterations that a late gate picks from".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_MAX_MODULUS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_modulus() {
    Tunable::construct(
        JIT_TRICKY_MAX_MODULUS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.max_modulus".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        25.0,
        2.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest m of a gate that runs in every m-th iteration".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_CALLER_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_caller_gate_chance() {
    Tunable::construct(
        JIT_TRICKY_CALLER_GATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.caller_gate_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a calling loop runs gated code too".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_optimize_chance() {
    Tunable::construct(
        JIT_TRICKY_OPTIMIZE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.optimize_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an optimization request in the calling loop".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_MAX_OPTIMIZE_ITERATION: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_optimize_iteration() {
    Tunable::construct(
        JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.max_optimize_iteration".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        25.0,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"latest iteration of the optimization request".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_turbofan_chance() {
    Tunable::construct(
        JIT_TRICKY_TURBOFAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.turbofan_chance".as_ptr(),
            __size: 36,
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

pub static JIT_TRICKY_REPEAT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_repeat_chance() {
    Tunable::construct(JIT_TRICKY_REPEAT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitTricky.repeat_chance".as_ptr(), __size: 34, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the calling loop runs more than once, so that a deoptimized function is optimized again".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static JIT_TRICKY_MAX_ROUNDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_max_rounds() {
    Tunable::construct(
        JIT_TRICKY_MAX_ROUNDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.max_rounds".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        2.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most runs of a repeated calling loop".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_FINAL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_final_loop_chance() {
    Tunable::construct(
        JIT_TRICKY_FINAL_LOOP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.JitTricky.final_loop_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a last calling loop with other arguments".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static JIT_TRICKY_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_jit_tricky_guard_chance() {
    Tunable::construct(JIT_TRICKY_GUARD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.JitTricky.guard_chance".as_ptr(), __size: 33, _of: std::marker::PhantomData }, 0.8, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the call in a calling loop is in a try block whose handler ends the loop, so that an exception does not end the program".as_ptr(), __size: 136, _of: std::marker::PhantomData });
}

/// Fuzzilli's JITTrickyFunction template. A function gets the iteration count
/// of a calling loop as its first parameter, and it runs some code only in
/// some iterations. The function gets feedback without that code, and the
/// loop requests its optimization. Then the gated code runs in optimized code.
/// A repeated loop can optimize the function again after a deopt.
pub unsafe fn gen_jit_tricky(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let iterations = Tunable::as_int(JIT_TRICKY_ITERATIONS.p());
    let max_statements = Tunable::as_int(JIT_TRICKY_MAX_STATEMENTS.p());
    let mut statements = GenJitTrickyClosure { r, max_statements: &raw const max_statements };
    // `if (gate) { ... }`: code that runs in one iteration of `counter`
    // (often a late one) or in every m-th iteration.
    let mut gated =
        GenJitTrickyClosure_2 { r, iterations: &raw const iterations, t: &raw mut t, statements: &raw mut statements };
    // The function: its parameters are the iteration count and the generated
    // parameters. Its body has generated code, a gated block, more generated
    // code and a return.
    let mut name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    GenContext::declare(nested, counter, JsType::Number, false);
    let params_count = Random::range(r, 0, Tunable::as_int(JIT_TRICKY_MAX_PARAMS.p()) as isize) as i32;
    rt::scoped!(VectorJsType, param_types = VectorJsType::new());
    rt::object!(
        VectorExpressionPtrAllocator,
        params = CodeGen::parameters(
            cg,
            nested,
            params_count,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            &raw mut param_types
        )
    );
    VectorExpressionPtrAllocator::insert_move(
        params,
        __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(params)),
        &mut (id(t, counter) as *mut Expression),
    );
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(&raw mut inner, nested, GenJitTrickyClosure::call(&raw const statements))
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        GenJitTrickyClosure_2::call(&raw const gated, nested, counter),
    );
    rt::object!(
        VectorStatementPtrAllocator,
        rest = CodeGen::body(&raw mut inner, nested, GenJitTrickyClosure::call(&raw const statements))
    );
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(body)),
        VectorStatementPtrAllocator::begin(rest),
        VectorStatementPtrAllocator::end(rest),
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    let fn_ = function_decl(
        t,
        name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        false,
        false,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    // The signature: the iteration count, then the generated parameters.
    let signature = &raw mut (*Builder::record_info((*ctx).builder, name)).parameters;
    VectorJsType::assign_initializer_list_initializer_list_3(
        signature,
        initializer_list::<JsType> { __begin: &[JsType::Number] as *const [JsType; 1] as *const JsType, __size: 1 },
    );
    VectorJsType::insert_with_last_ptr___wrap_iter_wrap_iter(
        signature,
        __wrap_iter::<*const JsType>::from_ptr(VectorJsType::end(signature)),
        VectorJsType::begin(&raw mut param_types),
        VectorJsType::end(&raw mut param_types),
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
                        __data: c"PrepareFunctionForOptimization".as_ptr(),
                        __size: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, name) as *mut Expression];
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
    // A calling loop over the iteration count j. Its body has an optional
    // gated block, the call f(j, ...) and an optional optimization request in
    // iteration k.
    let calling_loop = GenJitTrickyClosure_3 {
        ctx,
        r,
        gated: &raw mut gated,
        t: &raw mut t,
        name: &raw mut name,
        param_types: &raw mut param_types,
        iterations: &raw const iterations,
    };
    let mut loop_ = GenJitTrickyClosure_3::call(
        &raw const calling_loop,
        Random::chance(r, Tunable::call(JIT_TRICKY_OPTIMIZE_CHANCE.p())),
    );
    if Random::chance(r, Tunable::call(JIT_TRICKY_REPEAT_CHANCE.p())) {
        let rounds = Random::range(r, 2, Tunable::as_int(JIT_TRICKY_MAX_ROUNDS.p()) as isize) as i32;
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            loop_ = counted_loop(
                t,
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                num(t, rounds as f64) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [loop_];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
            ) as *mut Statement;
        }
    }
    push(out, loop_);
    // A last loop passes other arguments to the optimized function.
    if Random::chance(r, Tunable::call(JIT_TRICKY_FINAL_LOOP_CHANCE.p())) {
        push(out, GenJitTrickyClosure_3::call(&raw const calling_loop, false));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTrickyClosure {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenJitTrickyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        1i32.wrapping_add(Random::small_count((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTrickyClosure_2 {
    pub r: *mut Random,
    pub iterations: *const i32,
    pub t: *mut *mut Tree,
    pub statements: *mut GenJitTrickyClosure,
}

impl GenJitTrickyClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        at: *mut GenContext,
        counter: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut Statement {
        let test: *mut Expression = if Random::chance((*this).r, Tunable::call(JIT_TRICKY_ONE_ITERATION_CHANCE.p())) {
            let late = Tunable::as_int(JIT_TRICKY_LATE_ITERATIONS.p()).min(*(*this).iterations);
            let k: isize = if Random::chance((*this).r, Tunable::call(JIT_TRICKY_LATE_CHANCE.p())) {
                Random::range(
                    (*this).r,
                    (*(*this).iterations).wrapping_sub(late) as isize,
                    (*(*this).iterations).wrapping_sub(1) as isize,
                )
            } else {
                Random::range((*this).r, 0, (*(*this).iterations).wrapping_sub(1) as isize)
            };
            binary(
                *(*this).t,
                BinaryOp::StrictEq,
                id(*(*this).t, counter) as *mut Expression,
                num(*(*this).t, k as f64) as *mut Expression,
            ) as *mut Expression
        } else {
            let m = Random::range((*this).r, 2, Tunable::as_int(JIT_TRICKY_MAX_MODULUS.p()) as isize);
            binary(
                *(*this).t,
                BinaryOp::StrictEq,
                binary(
                    *(*this).t,
                    BinaryOp::Mod,
                    id(*(*this).t, counter) as *mut Expression,
                    num(*(*this).t, m as f64) as *mut Expression,
                ) as *mut Expression,
                num(*(*this).t, 0.0) as *mut Expression,
            ) as *mut Expression
        };
        rt::object!(block = GenContext::inner(at, false, false));
        let mut bcg = CodeGen::new(block);
        {
            rt::temp!(t, VectorStatementPtrAllocator);
            if_(
                *(*this).t,
                test,
                ast_builder::block(*(*this).t, {
                    CodeGen::body(t.p(), &raw mut bcg, block, GenJitTrickyClosure::call((*this).statements));
                    t.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTrickyClosure_3 {
    pub ctx: *mut GenContext,
    pub r: *mut Random,
    pub gated: *mut GenJitTrickyClosure_2,
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
    pub param_types: *mut VectorJsType,
    pub iterations: *const i32,
}

impl GenJitTrickyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, optimize: bool) -> *mut Statement {
        let loop_counter = Builder::fresh_name(
            (*(*this).ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        rt::object!(loop_ = GenContext::inner((*this).ctx, true, false));
        GenContext::declare(loop_, loop_counter, JsType::Number, false);
        let mut lcg = CodeGen::new(loop_);
        rt::scoped!(VectorStatementPtrAllocator, loop_body = VectorStatementPtrAllocator::new());
        if Random::chance((*this).r, Tunable::call(JIT_TRICKY_CALLER_GATE_CHANCE.p())) {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                GenJitTrickyClosure_2::call((*this).gated, loop_, loop_counter),
            );
        }
        // Arguments of the parameter types: the same types in each iteration.
        let call: *mut CallExpression = {
            rt::temp!(t, VectorExpressionPtrAllocator);
            ast_builder::call(*(*this).t, id(*(*this).t, *(*this).name) as *mut Expression, {
                CodeGen::arguments_for(t.p(), &raw mut lcg, (*this).param_types);
                t.live()
            })
        };
        VectorExpressionPtrAllocator::insert_move(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(
                &raw mut (*call).arguments,
            )),
            &mut (id(*(*this).t, loop_counter) as *mut Expression),
        );
        if Random::chance((*this).r, Tunable::call(JIT_TRICKY_GUARD_CHANCE.p())) {
            // A function that throws once usually throws in each iteration, so
            // the handler ends the loop.
            {
                let mut t = rt::room!([*mut Statement; 1]);
                rt::temp!(t_2, VectorStatementPtrAllocator);
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut loop_body,
                    try_(
                        *(*this).t,
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t = [CodeGen::stmt(&raw mut lcg, call as *mut Expression)];
                                        &raw const t
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        Builder::fresh_name(
                            (*(*this).ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_4 = [break_(*(*this).t, basic_string_view::<i8, CharTraitsI8>::new())
                                            as *mut Statement];
                                        &raw const t_4
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                    ) as *mut Statement,
                );
            }
        } else {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                CodeGen::stmt(&raw mut lcg, call as *mut Expression),
            );
        }
        if optimize {
            let at = Random::range(
                (*this).r,
                0,
                Tunable::as_int(JIT_TRICKY_MAX_OPTIMIZE_ITERATION.p()).min((*(*this).iterations).wrapping_sub(1))
                    as isize,
            );
            let tier: *const i8 = if Random::chance((*this).r, Tunable::call(JIT_TRICKY_TURBOFAN_CHANCE.p())) {
                c"OptimizeFunctionOnNextCall".as_ptr()
            } else {
                c"OptimizeMaglevOnNextCall".as_ptr()
            };
            {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                let mut t_3 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_4, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut loop_body,
                    if_(
                        *(*this).t,
                        binary(
                            *(*this).t,
                            BinaryOp::StrictEq,
                            id(*(*this).t, loop_counter) as *mut Expression,
                            num(*(*this).t, at as f64) as *mut Expression,
                        ) as *mut Expression,
                        block(*(*this).t, {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_4.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_3 = [CodeGen::stmt(
                                            &raw mut lcg,
                                            native(*(*this).t, basic_string_view::<i8, CharTraitsI8>::from_s(tier), {
                                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                    t_2.p(),
                                                    initializer_list::<*mut Expression> {
                                                        __begin: {
                                                            t = [id(*(*this).t, *(*this).name) as *mut Expression];
                                                            &raw const t
                                                        }
                                                            as *const *mut Expression,
                                                        __size: 1,
                                                    },
                                                );
                                                t_2.live()
                                            }) as *mut Expression,
                                        )];
                                        &raw const t_3
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_4.live()
                        }) as *mut Statement,
                        std::ptr::null_mut::<Statement>(),
                    ) as *mut Statement,
                );
            }
        }
        counted_loop(
            *(*this).t,
            loop_counter,
            num(*(*this).t, *(*this).iterations as f64) as *mut Expression,
            block(*(*this).t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut loop_body)).0)
                as *mut Statement,
        ) as *mut Statement
    }
}

pub static LAZY_DEOPT_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_params() {
    Tunable::construct(
        LAZY_DEOPT_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.max_params".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters after the first parameter of the function".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_statements() {
    Tunable::construct(
        LAZY_DEOPT_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements before and after the deoptimization point".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_TRIGGER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_trigger_max_statements() {
    Tunable::construct(
        LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.trigger_max_statements".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the callback or coercion hook".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_MAX_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_warmup_calls() {
    Tunable::construct(
        LAZY_DEOPT_MAX_WARMUP_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.max_warmup_calls".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most warm-up calls before the optimization request".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_depth() {
    Tunable::construct(
        LAZY_DEOPT_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.max_depth".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest depth of the bounded recursion".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_deoptimize_function_chance() {
    Tunable::construct(
        LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.deoptimize_function_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of %DeoptimizeFunction rather than %DeoptimizeNow".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_GATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_gate_chance() {
    Tunable::construct(
        LAZY_DEOPT_GATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.gate_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a counter gates the deoptimization until the optimized call".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_outline_trigger_chance() {
    Tunable::construct(
        LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.outline_trigger_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the callback gets %NeverOptimizeFunction or %DisableEagerInlining".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_ARRAY_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_array_callback_chance() {
    Tunable::construct(
        LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.array_callback_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an array method calls the callback".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_turbofan_chance() {
    Tunable::construct(
        LAZY_DEOPT_TURBOFAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.turbofan_chance".as_ptr(),
            __size: 36,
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

pub static LAZY_DEOPT_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_guard_chance() {
    Tunable::construct(
        LAZY_DEOPT_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.guard_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a top-level call is in a try statement".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_EXTRA_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_extra_call_chance() {
    Tunable::construct(
        LAZY_DEOPT_EXTRA_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.extra_call_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of one more call after the deoptimization".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_MAX_ARGUMENT_LISTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_max_argument_lists() {
    Tunable::construct(
        LAZY_DEOPT_MAX_ARGUMENT_LISTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.max_argument_lists".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most different lists of the arguments after the first one among the calls of the function"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_WARMUP_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_warmup_reuse_chance() {
    Tunable::construct(
        LAZY_DEOPT_WARMUP_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.warmup_reuse_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a warm-up call after the first one reuses an earlier argument list".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_lazy_deopt_optimized_reuse_chance() {
    Tunable::construct(
        LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LazyDeopt.optimized_reuse_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a call of the optimized function reuses an earlier argument list".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's IndirectLazyDeoptFuzzer and RecursiveLazyDeoptFuzzer templates.
/// An optimized function is on the call stack when a callback, a coercion
/// hook or a bounded recursive call requests a deoptimization. The function
/// then continues in the interpreter after the call or coercion.
pub unsafe fn gen_lazy_deopt(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let mut fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let warmup: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(LAZY_DEOPT_MAX_WARMUP_CALLS.p()).wrapping_sub(1),
        0.5,
    ));
    let max_statements = Tunable::as_int(LAZY_DEOPT_MAX_STATEMENTS.p());
    let statements = GenLazyDeoptClosure_2 { r, max_statements: &raw const max_statements };
    let mut deopt_stmt = GenLazyDeoptClosure_3 { r, t: &raw mut t, fn_name: &raw mut fn_name };
    let mode = GenLazyDeoptMode::mode(Random::index(r, 3) as u32);
    let gated = Random::chance(r, Tunable::call(LAZY_DEOPT_GATE_CHANCE.p()));
    let mut counter = basic_string_view::<i8, CharTraitsI8>::new();
    if matches!(mode, GenLazyDeoptMode::Recursive) || gated {
        counter = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"c".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
        // Mark the counter constant so that generated statements do not change it.
        GenContext::declare(ctx, counter, JsType::Number, true);
    }
    let gated_deopt = GenLazyDeoptClosure_4 {
        deopt_stmt: &raw mut deopt_stmt,
        gated: &raw const gated,
        t: &raw mut t,
        counter: &raw mut counter,
        warmup: &raw const warmup,
    };
    let mut trig_name = basic_string_view::<i8, CharTraitsI8>::new();
    let mut trig_params_count: i32 = 0;
    let mut obj_name = basic_string_view::<i8, CharTraitsI8>::new();
    let mut string_coercion = false;
    let mut max_depth: isize = 0;
    if matches!(mode, GenLazyDeoptMode::Callback) {
        // A callback function that requests a deoptimization of the outer frame.
        trig_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"trig".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        rt::object!(trig_ctx = GenContext::nested(ctx, true, false, false, false));
        trig_params_count = Random::range(r, 0, Tunable::as_int(LAZY_DEOPT_MAX_PARAMS.p()) as isize) as i32;
        rt::object!(
            VectorExpressionPtrAllocator,
            trig_params = CodeGen::parameters(
                cg,
                trig_ctx,
                trig_params_count,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData
                },
                std::ptr::null_mut::<VectorStringViewAllocator>(),
                std::ptr::null_mut::<VectorJsType>()
            )
        );
        let mut trig_cg = CodeGen::new(trig_ctx);
        rt::object!(
            VectorStatementPtrAllocator,
            trig_body = CodeGen::body(
                &raw mut trig_cg,
                trig_ctx,
                Random::small_count(r, Tunable::as_int(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        VectorStatementPtrAllocator::push_back_move_move(
            trig_body,
            GenLazyDeoptClosure_4::call(&raw const gated_deopt),
        );
        VectorStatementPtrAllocator::push_back_move_move(
            trig_body,
            return_(t, CodeGen::value(&raw mut trig_cg, JsType::Unknown, 1)) as *mut Statement,
        );
        let trig_fn = function_decl(
            t,
            trig_name,
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(trig_body)).0,
            false,
            false,
        );
        VectorExpressionPtrAllocator::assign_move(&raw mut (*trig_fn).base_function_data.params, trig_params);
        push(out, trig_fn as *mut Statement);
        GenContext::declare(ctx, trig_name, JsType::Function, false);
        if Random::chance(r, Tunable::call(LAZY_DEOPT_OUTLINE_TRIGGER_CHANCE.p())) {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            if Random::coin(r) {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"NeverOptimizeFunction".as_ptr(),
                                    __size: 21,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"DisableEagerInlining".as_ptr(),
                                    __size: 20,
                                    _of: std::marker::PhantomData,
                                }
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [id(t, trig_name) as *mut Expression];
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
        } else {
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
                                            t_2 = [id(t, trig_name) as *mut Expression];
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
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        // An object whose coercion method requests a deoptimization of the caller.
        obj_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push(out, let_(t, obj_name, CodeGen::object_literal(cg, 1)) as *mut Statement);
        GenContext::declare(ctx, obj_name, JsType::Object, false);
        rt::object!(hook_ctx = GenContext::nested(ctx, true, false, false, false));
        let mut hook_cg = CodeGen::new(hook_ctx);
        rt::object!(
            VectorStatementPtrAllocator,
            hook_body = CodeGen::body(
                &raw mut hook_cg,
                hook_ctx,
                Random::small_count(r, Tunable::as_int(LAZY_DEOPT_TRIGGER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        VectorStatementPtrAllocator::push_back_move_move(
            hook_body,
            GenLazyDeoptClosure_4::call(&raw const gated_deopt),
        );
        let hook_kind = Random::index(r, 3);
        string_coercion = hook_kind == 1;
        // Return a primitive value so that the conversion succeeds.
        VectorStatementPtrAllocator::push_back_move_move(
            hook_body,
            return_(
                t,
                if string_coercion { CodeGen::string(&raw mut hook_cg) } else { CodeGen::number(&raw mut hook_cg) },
            ) as *mut Statement,
        );
        let target: *mut Expression = if hook_kind == 0 {
            member(
                t,
                id(t, obj_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"valueOf".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression
        } else if hook_kind == 1 {
            member(
                t,
                id(t, obj_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toString".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression
        } else {
            index(
                t,
                id(t, obj_name) as *mut Expression,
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
                        __data: c"toPrimitive".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(hook_body)).0,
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
    let mut first_param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    GenContext::declare(
        f_ctx,
        first_param,
        if matches!(mode, GenLazyDeoptMode::Callback) { JsType::Function } else { JsType::Unknown },
        false,
    );
    let extra_params = Random::range(r, 0, Tunable::as_int(LAZY_DEOPT_MAX_PARAMS.p()) as isize) as i32;
    rt::scoped!(VectorJsType, param_types = VectorJsType::new());
    rt::object!(
        VectorExpressionPtrAllocator,
        params = CodeGen::parameters(
            cg,
            f_ctx,
            extra_params,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            &raw mut param_types
        )
    );
    VectorExpressionPtrAllocator::insert_move(
        params,
        __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(params)),
        &mut (id(t, first_param) as *mut Expression),
    );
    let mut f_cg = CodeGen::new(f_ctx);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(&raw mut f_cg, f_ctx, GenLazyDeoptClosure_2::call(&raw const statements))
    );
    if matches!(mode, GenLazyDeoptMode::Callback) {
        let callee = id(t, *if !gated || Random::coin(r) { &raw mut first_param } else { &raw mut trig_name })
            as *mut Expression;
        let call: *mut Expression = if Random::chance(r, Tunable::call(LAZY_DEOPT_ARRAY_CALLBACK_CHANCE.p())) {
            let method = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[
                        c"map".as_ptr(),
                        c"forEach".as_ptr(),
                        c"filter".as_ptr(),
                        c"some".as_ptr(),
                        c"every".as_ptr(),
                        c"find".as_ptr(),
                        c"findIndex".as_ptr(),
                        c"flatMap".as_ptr(),
                    ] as *const [*const i8; 8] as *const *const i8,
                    __size: 8,
                },
            );
            let arr: *mut Expression = {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                array(t, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [
                                    CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
                                    CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
                                ];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                }) as *mut Expression
            };
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(t, arr, basic_string_view::<i8, CharTraitsI8>::from_s(method), {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [callee];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression
            }
        } else {
            CodeGen::call_with_arguments(&raw mut f_cg, callee, trig_params_count) as *mut Expression
        };
        VectorStatementPtrAllocator::push_back_move_move(
            body,
            CodeGen::declare(
                &raw mut f_cg,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else if matches!(mode, GenLazyDeoptMode::Coercion) {
        let operand = id(t, first_param) as *mut Expression;
        let coerced: *mut Expression = if string_coercion {
            {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
                rt::temp!(t_3, VectorStringViewAllocator);
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, VectorExpressionPtrAllocator);
                if Random::coin(r) {
                    binary(t, BinaryOp::Add, operand, CodeGen::string(&raw mut f_cg)) as *mut Expression
                } else {
                    template(
                        t,
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: rt::EMPTY.as_ptr(),
                                                __size: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: rt::EMPTY.as_ptr(),
                                                __size: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                        ];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_4 = [operand];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_5.live()
                        },
                    ) as *mut Expression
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
        VectorStatementPtrAllocator::push_back_move_move(
            body,
            CodeGen::declare(
                &raw mut f_cg,
                coerced,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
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
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            ast_builder::call(t, id(t, fn_name) as *mut Expression, {
                CodeGen::arguments_for(t_2.p(), &raw mut f_cg, &raw const param_types);
                t_2.live()
            })
        };
        VectorExpressionPtrAllocator::insert_move(
            &raw mut (*rec_call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(
                &raw mut (*rec_call).arguments,
            )),
            &mut CodeGen::value(&raw mut f_cg, JsType::Unknown, 1),
        );
        let rec_stmt = CodeGen::declare(
            &raw mut f_cg,
            rec_call as *mut Expression,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        if gated {
            let else_block: *mut Statement = {
                let mut t_2 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [GenLazyDeoptClosure_3::call(&raw const deopt_stmt)];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement
            };
            {
                let mut t_2 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::push_back_move_move(
                    body,
                    if_(
                        t,
                        cond,
                        block(t, {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_2 = [inc, rec_stmt];
                                        &raw const t_2
                                    } as *const *mut Statement,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        }) as *mut Statement,
                        else_block,
                    ) as *mut Statement,
                );
            }
        } else {
            {
                let mut t_2 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::push_back_move_move(
                    body,
                    if_(
                        t,
                        cond,
                        block(t, {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_2 = [inc, rec_stmt];
                                        &raw const t_2
                                    } as *const *mut Statement,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        }) as *mut Statement,
                        std::ptr::null_mut::<Statement>(),
                    ) as *mut Statement,
                );
            }
            VectorStatementPtrAllocator::push_back_move_move(body, GenLazyDeoptClosure_3::call(&raw const deopt_stmt));
        }
    }
    rt::object!(
        VectorStatementPtrAllocator,
        after = CodeGen::body(&raw mut f_cg, f_ctx, GenLazyDeoptClosure_2::call(&raw const statements))
    );
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(body)),
        VectorStatementPtrAllocator::begin(after),
        VectorStatementPtrAllocator::end(after),
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
    );
    maybe_insert_gc_native(ctx, cg, body);
    let fn_ = function_decl(
        t,
        fn_name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        false,
        false,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    // The signature: the trigger (a callback or any value), then the
    // generated parameters.
    let signature = &raw mut (*Builder::record_info((*ctx).builder, fn_name)).parameters;
    VectorJsType::assign_initializer_list_initializer_list_3(
        signature,
        initializer_list::<JsType> {
            __begin: &[if matches!(mode, GenLazyDeoptMode::Callback) { JsType::Function } else { JsType::Unknown }]
                as *const [JsType; 1] as *const JsType,
            __size: 1,
        },
    );
    VectorJsType::insert_with_last_ptr___wrap_iter_wrap_iter(
        signature,
        __wrap_iter::<*const JsType>::from_ptr(VectorJsType::end(signature)),
        VectorJsType::begin(&raw mut param_types),
        VectorJsType::end(&raw mut param_types),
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
    let guard = Random::chance(r, Tunable::call(LAZY_DEOPT_GUARD_CHANCE.p()));
    // The arguments after the first one share a few lists, as in JitOptimize,
    // so that the optimized code sees the types of the warm-up.
    rt::local!(lists, ArgumentLists);
    {
        rt::temp!(t_2, functional::function<*mut VectorExpressionPtrAllocator>);
        <functional::function<*mut VectorExpressionPtrAllocator>>::construct::<GenLazyDeoptClosure>(
            t_2.p(),
            GenLazyDeoptClosure { cg, param_types: &raw mut param_types },
        );
        ArgumentLists::construct(lists, cg, t_2.live(), Tunable::as_int(LAZY_DEOPT_MAX_ARGUMENT_LISTS.p()));
    }
    let _lists = rt::guard(lists);
    let mut calls: i32 = 0;
    let emit_call = GenLazyDeoptClosure_5 {
        mode: &raw const mode,
        out: &raw mut out,
        cg,
        t: &raw mut t,
        counter: &raw mut counter,
        gated: &raw const gated,
        trig_name: &raw mut trig_name,
        obj_name: &raw mut obj_name,
        string_coercion: &raw mut string_coercion,
        calls: &raw mut calls,
        fn_name: &raw mut fn_name,
        lists,
        guard: &raw const guard,
        ctx,
    };
    for _ in 0..warmup {
        GenLazyDeoptClosure_5::call(&raw const emit_call, false);
    }
    let tier: *const i8 = if Random::chance(r, Tunable::call(LAZY_DEOPT_TURBOFAN_CHANCE.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(t, basic_string_view::<i8, CharTraitsI8>::from_s(tier), {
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
                }) as *mut Expression,
            ),
        );
    }
    GenLazyDeoptClosure_5::call(&raw const emit_call, true);
    if Random::chance(r, Tunable::call(LAZY_DEOPT_EXTRA_CALL_CHANCE.p())) {
        GenLazyDeoptClosure_5::call(&raw const emit_call, true);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeoptClosure_2 {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenLazyDeoptClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        1i32.wrapping_add(Random::small_count((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeoptClosure_3 {
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub fn_name: *mut basic_string_view<i8, CharTraitsI8>,
}

impl GenLazyDeoptClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Statement {
        if Random::chance((*this).r, Tunable::call(LAZY_DEOPT_DEOPTIMIZE_FUNCTION_CHANCE.p())) {
            return {
                let mut t = rt::room!([*mut Expression; 1]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                expr_stmt(
                    *(*this).t,
                    native(
                        *(*this).t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"DeoptimizeFunction".as_ptr(),
                            __size: 18,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t = [id(*(*this).t, *(*this).fn_name) as *mut Expression];
                                        &raw const t
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ) as *mut Expression,
                ) as *mut Statement
            };
        }
        expr_stmt(
            *(*this).t,
            native(
                *(*this).t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"DeoptimizeNow".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
        ) as *mut Statement
    }
}

impl GenLazyDeoptMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn mode(number: u32) -> Self {
        if !matches!(number, 0..=2) {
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
pub struct GenLazyDeoptClosure_4 {
    pub deopt_stmt: *mut GenLazyDeoptClosure_3,
    pub gated: *const bool,
    pub t: *mut *mut Tree,
    pub counter: *mut basic_string_view<i8, CharTraitsI8>,
    pub warmup: *const i32,
}

impl GenLazyDeoptClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Statement {
        let d = GenLazyDeoptClosure_3::call((*this).deopt_stmt);
        if !*(*this).gated {
            return d;
        }
        let inc = update(*(*this).t, UpdateOp::Increment, true, id(*(*this).t, *(*this).counter) as *mut Expression)
            as *mut Expression;
        let test = binary(
            *(*this).t,
            BinaryOp::GreaterThanEq,
            inc,
            num(*(*this).t, (*(*this).warmup).wrapping_add(1) as f64) as *mut Expression,
        ) as *mut Expression;
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            if_(
                *(*this).t,
                test,
                block(*(*this).t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t = [d];
                                &raw const t
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_2.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeoptClosure {
    pub cg: *mut CodeGen,
    pub param_types: *mut VectorJsType,
}

impl GenLazyDeoptClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorExpressionPtrAllocator, this: *const Self) {
        CodeGen::arguments_for(ret, (*this).cg, (*this).param_types);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeoptClosure_5 {
    pub mode: *const GenLazyDeoptMode,
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub counter: *mut basic_string_view<i8, CharTraitsI8>,
    pub gated: *const bool,
    pub trig_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub obj_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub string_coercion: *mut bool,
    pub calls: *mut i32,
    pub fn_name: *mut basic_string_view<i8, CharTraitsI8>,
    pub lists: *mut ArgumentLists,
    pub guard: *const bool,
    pub ctx: *mut GenContext,
}

impl GenLazyDeoptClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, trigger_active: bool) {
        if matches!(*(*this).mode, GenLazyDeoptMode::Recursive) {
            push(
                *(*this).out,
                CodeGen::stmt(
                    (*this).cg,
                    assign(
                        *(*this).t,
                        id(*(*this).t, *(*this).counter) as *mut Expression,
                        num(*(*this).t, 0.0) as *mut Expression,
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        let first_arg: *mut Expression = if matches!(*(*this).mode, GenLazyDeoptMode::Callback) {
            {
                rt::temp!(t, VectorStringViewAllocator);
                if trigger_active || *(*this).gated {
                    id(*(*this).t, *(*this).trig_name) as *mut Expression
                } else {
                    arrow_expr(
                        *(*this).t,
                        {
                            *t.p() = VectorStringViewAllocator::new();
                            t.live()
                        },
                        CodeGen::integer((*this).cg),
                        false,
                    ) as *mut Expression
                }
            }
        } else if matches!(*(*this).mode, GenLazyDeoptMode::Coercion) {
            if trigger_active || *(*this).gated {
                id(*(*this).t, *(*this).obj_name) as *mut Expression
            } else if *(*this).string_coercion {
                CodeGen::string((*this).cg)
            } else {
                CodeGen::number((*this).cg)
            }
        } else {
            CodeGen::value((*this).cg, JsType::Unknown, 1)
        };
        let reuse_chance: f64 = if *(*this).calls == 0 {
            1.0
        } else if trigger_active {
            Tunable::call(LAZY_DEOPT_OPTIMIZED_REUSE_CHANCE.p())
        } else {
            Tunable::call(LAZY_DEOPT_WARMUP_REUSE_CHANCE.p())
        };
        *(*this).calls = (*(*this).calls).wrapping_add(1);
        let call: *mut CallExpression = {
            rt::temp!(t, VectorExpressionPtrAllocator);
            ast_builder::call(*(*this).t, id(*(*this).t, *(*this).fn_name) as *mut Expression, {
                ArgumentLists::next(t.p(), (*this).lists, reuse_chance);
                t.live()
            })
        };
        VectorExpressionPtrAllocator::insert(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(
                &raw mut (*call).arguments,
            )),
            &raw const first_arg,
        );
        let mut stmt = CodeGen::stmt((*this).cg, call as *mut Expression);
        if *(*this).guard {
            {
                let mut t = rt::room!([*mut Statement; 1]);
                rt::temp!(t_2, VectorStatementPtrAllocator);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                stmt = try_(
                    *(*this).t,
                    {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t = [stmt];
                                    &raw const t
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                    Builder::fresh_name(
                        (*(*this).ctx).builder,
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
                    std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                ) as *mut Statement;
            }
        }
        push(*(*this).out, stmt);
    }
}

impl Call<VectorExpressionPtrAllocator> for GenLazyDeoptClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut VectorExpressionPtrAllocator, this: *const Self) { GenLazyDeoptClosure::call(ret, this) }
}

pub static NATIVE_CALL_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_native_call_declare_chance() {
    Tunable::construct(
        NATIVE_CALL_DECLARE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NativeCall.declare_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the result of the %Native call is bound to a variable".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_native_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let n = Random::pick::<NativeFunction>(r, Environment::natives((*ctx).env));
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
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
        VectorExpressionPtrAllocator::push_back(&raw mut args, arg);
        i += 1;
    }
    let call = native(t, (*n).name, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0)
        as *mut Expression;
    if Random::chance(r, Tunable::call(NATIVE_CALL_DECLARE_CHANCE.p())) {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub unsafe fn gen_gc(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"gc".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        1 => {
            let mut t_3 = rt::room!([*mut Node; 1]);
            rt::temp!(t_2, VectorNodePtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"gc".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        VectorNodePtrAllocator::construct_from_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Node> {
                                                __begin: {
                                                    t_3 = [prop(
                                                        t,
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"type".as_ptr(),
                                                            __size: 4,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        str_(
                                                            t,
                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"minor".as_ptr(),
                                                                __size: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                        )
                                                            as *mut Expression,
                                                    )
                                                        as *mut Node];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Node,
                                                __size: 1,
                                            },
                                        );
                                        t_4 = [object(t, t_2.live()) as *mut Expression];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_5.live()
                        },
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"SimulateNewspaceFull".as_ptr(),
                            __size: 20,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        _ => {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    call(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"gc".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        VectorNodePtrAllocator::construct_from_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Node> {
                                                __begin: {
                                                    t_2 = [prop(
                                                        t,
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"execution".as_ptr(),
                                                            __size: 9,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        str_(
                                                            t,
                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"async".as_ptr(),
                                                                __size: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                        )
                                                            as *mut Expression,
                                                    )
                                                        as *mut Node];
                                                    &raw const t_2
                                                }
                                                    as *const *mut Node,
                                                __size: 1,
                                            },
                                        );
                                        t_4 = [object(t, t_3.live()) as *mut Expression];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_5.live()
                        },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrototypeSet.null_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the new prototype is null".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_prototype_set(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    let proto: *mut Expression = if Random::chance(r, Tunable::call(PROTOTYPE_SET_NULL_CHANCE.p())) {
        null(t) as *mut Expression
    } else {
        CodeGen::object_like(cg)
    };
    if Random::coin(r) {
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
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
                            __data: c"setPrototypeOf".as_ptr(),
                            __size: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [object, proto];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
    } else {
        push(
            out,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    member(
                        t,
                        object,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"__proto__".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    proto,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static DEFINE_PROPERTY_STRING_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_define_property_string_key_chance() {
    Tunable::construct(
        DEFINE_PROPERTY_STRING_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DefineProperty.string_key_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the defined key is a property name string rather than a computed key".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_define_property(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    rt::scoped!(VectorNodePtrAllocator, descriptor = VectorNodePtrAllocator::new());
    if Random::coin(r) {
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        let mut inner = CodeGen::new(nested);
        rt::object!(
            getter = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                __begin: &[return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement]
                    as *const [*mut Statement; 1] as *const *mut Statement,
                __size: 1
            })
        );
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut descriptor,
            prop(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"get".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                function(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(getter)).0,
                    false,
                    false,
                ) as *mut Expression,
            ) as *mut Node,
        );
        if Random::coin(r) {
            let p = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::object!(
                setter =
                    VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                        __begin: &[CodeGen::stmt(
                            &raw mut inner,
                            assign(
                                t,
                                member(
                                    t,
                                    this_(t) as *mut Expression,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"x".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData
                                    }
                                ) as *mut Expression,
                                id(t, p) as *mut Expression,
                                AssignOp::Assign
                            ) as *mut Expression
                        )] as *const [*mut Statement; 1] as *const *mut Statement,
                        __size: 1
                    })
            );
            {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                rt::temp!(t_4, VectorStringViewAllocator);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut descriptor,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"set".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorStringViewAllocator::construct_from_initializer_list(
                                    t_4.p(),
                                    InitializerListStringView {
                                        __begin: {
                                            t_2 = [p];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, CharTraitsI8>,
                                        __size: 1,
                                    },
                                );
                                t_4.live()
                            },
                            {
                                *t_3.p() = VectorStatementPtrAllocator::new_move(setter);
                                t_3.live()
                            },
                            false,
                            false,
                        ) as *mut Expression,
                    ) as *mut Node,
                );
            }
        }
    } else {
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut descriptor,
            prop(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"value".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                CodeGen::value(cg, JsType::Unknown, 1),
            ) as *mut Node,
        );
        if Random::coin(r) {
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut descriptor,
                prop(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"writable".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    CodeGen::boolean(cg),
                ) as *mut Node,
            );
        }
    }
    if Random::coin(r) {
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut descriptor,
            prop(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"configurable".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                CodeGen::boolean(cg),
            ) as *mut Node,
        );
    }
    if Random::coin(r) {
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut descriptor,
            prop(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"enumerable".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                CodeGen::boolean(cg),
            ) as *mut Node,
        );
    }
    let key: *mut Expression = if Random::chance(r, Tunable::call(DEFINE_PROPERTY_STRING_KEY_CHANCE.p())) {
        str_(t, CodeGen::property_name(cg)) as *mut Expression
    } else {
        CodeGen::key(cg)
    };
    {
        rt::temp!(t_2, VectorNodePtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 3]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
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
                                    *t_2.p() = VectorNodePtrAllocator::new_move(&raw mut descriptor);
                                    t_3 = [object, key, ast_builder::object(t, t_2.live()) as *mut Expression];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 3,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub unsafe fn gen_value_of_override(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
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
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        CodeGen::value(&raw mut inner, if Random::coin(r) { JsType::Number } else { JsType::Unknown }, 1),
        false,
    ) as *mut Expression;
    let target: *mut Expression = match Random::index(r, 3) {
        0 => member(
            t,
            object,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"valueOf".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        1 => member(
            t,
            object,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toString".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        _ => index(
            t,
            object,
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
                    __data: c"toPrimitive".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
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
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

pub static ELEMENTS_KIND_MAX_TRANSITIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_elements_kind_max_transitions() {
    Tunable::construct(
        ELEMENTS_KIND_MAX_TRANSITIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ElementsKind.max_transitions".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements-kind transitions applied to the array".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_elements_kind(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut arr = CodeGen::variable(cg, JsType::Array);
    if arr.is_null() {
        let decl = CodeGen::declare(
            cg,
            CodeGen::array_literal(cg, 1),
            JsType::Array,
            basic_string_view::<i8, CharTraitsI8> { __data: c"arr".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        push(out, decl);
        arr = id(
            t,
            (*Node::cast::<Identifier>(
                (**VectorVariableDeclarator::index(
                    &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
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
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"push".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [num(t, 1.5) as *mut Expression];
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
            1 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"push".as_ptr(),
                                __size: 4,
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
                                        initializer_list::<f64> {
                                            __begin: &[10.0f64, 100.0, 1000.0, 100000.0, 4294967294.0]
                                                as *const [f64; 5]
                                                as *const f64,
                                            __size: 5,
                                        },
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
                            member(
                                t,
                                a as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"length".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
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
                            basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                                r,
                                initializer_list::<*const i8> {
                                    __begin: &[
                                        c"pop".as_ptr(),
                                        c"shift".as_ptr(),
                                        c"reverse".as_ptr(),
                                        c"sort".as_ptr(),
                                    ] as *const [*const i8; 4]
                                        as *const *const i8,
                                    __size: 4,
                                },
                            )),
                            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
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
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"unshift".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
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
            _ => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        native(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"NormalizeElements".as_ptr(),
                                __size: 17,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [a as *mut Expression];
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
    }
    true
}

pub unsafe fn gen_freeze_seal(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::object_like(cg);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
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
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[c"freeze".as_ptr(), c"seal".as_ptr(), c"preventExtensions".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size: 3,
                        },
                    )),
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [object];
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

pub static PROXY_DECL_MAX_TRAPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_max_traps() {
    Tunable::construct(
        PROXY_DECL_MAX_TRAPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProxyDecl.max_traps".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most traps in the proxy handler".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROXY_DECL_TRAP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_proxy_decl_trap_max_statements() {
    Tunable::construct(
        PROXY_DECL_TRAP_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ProxyDecl.trap_max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in a trap body before its return".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_proxy_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let target = CodeGen::object_like(cg);
    rt::scoped!(VectorNodePtrAllocator, handler = VectorNodePtrAllocator::new());
    let n: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROXY_DECL_MAX_TRAPS.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let trap = Random::pick_initializer_list::<*const i8>(
            r,
            initializer_list::<*const i8> {
                __begin: &[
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
                ] as *const [*const i8; 10] as *const *const i8,
                __size: 10,
            },
        );
        let p1 = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"t".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let p2 = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"k".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
        GenContext::declare(nested, p1, JsType::Object, false);
        GenContext::declare(nested, p2, JsType::Unknown, false);
        let mut inner = CodeGen::new(nested);
        rt::object!(
            VectorStatementPtrAllocator,
            body = CodeGen::body(
                &raw mut inner,
                nested,
                Random::small_count(r, Tunable::as_int(PROXY_DECL_TRAP_MAX_STATEMENTS.p()), 0.5)
            )
        );
        let trap_name = basic_string_view::<i8, CharTraitsI8>::from_s(trap);
        let result: *mut Expression = if eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> { __data: c"has".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"deleteProperty".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ) || eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"defineProperty".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            bool_(t, true) as *mut Expression
        } else if eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ownKeys".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Reflect".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ownKeys".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, p1) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        } else if eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"getOwnPropertyDescriptor".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Reflect".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getOwnPropertyDescriptor".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, p1) as *mut Expression, id(t, p2) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        } else if eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"getPrototypeOf".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Reflect".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getPrototypeOf".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, p1) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        } else if eq(
            trap_name,
            basic_string_view::<i8, CharTraitsI8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) {
            {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                if Random::coin(r) {
                    call_method(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Reflect".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"get".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [id(t, p1) as *mut Expression, id(t, p2) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                } else {
                    CodeGen::value(&raw mut inner, JsType::Unknown, 1)
                }
            }
        } else {
            CodeGen::value(&raw mut inner, JsType::Unknown, 1)
        };
        VectorStatementPtrAllocator::push_back_move_move(body, return_(t, result) as *mut Statement);
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_3, VectorStringViewAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut handler,
                method(
                    t,
                    basic_string_view::<i8, CharTraitsI8>::from_s(trap),
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [p1, p2];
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
                    ),
                ) as *mut Node,
            );
        }
    }
    {
        rt::temp!(t_2, VectorNodePtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 2]);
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
                            __data: c"Proxy".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    *t_2.p() = VectorNodePtrAllocator::new_move(&raw mut handler);
                                    t_3 = [target, object(t, t_2.live()) as *mut Expression];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"proxy".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

pub static WITH_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_with_max_statements() {
    Tunable::construct(
        WITH_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.With.max_statements".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the with body".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_with(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let t = self::t(ctx);
    let w = Tree::make::<WithStatement>(t, -1, -1);
    (*w).object = CodeGen::object_like(cg);
    rt::object!(
        VectorStatementPtrAllocator,
        body = inner_body(ctx, cg, false, false, Tunable::as_int(WITH_MAX_STATEMENTS.p()))
    );
    (*w).body = block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement;
    push(out, w as *mut Statement);
    true
}

pub static SHAPE_CHANGE_MAX_CHANGES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_changes() {
    Tunable::construct(
        SHAPE_CHANGE_MAX_CHANGES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.max_changes".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most property additions/deletions on the object".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_ADD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_add_chance() {
    Tunable::construct(
        SHAPE_CHANGE_ADD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.add_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a change stores a property rather than deleting one".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_HOMOMORPHIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_homomorphic_chance() {
    Tunable::construct(
        SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.homomorphic_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of building an offset-shifted object family and an optimized consumer function"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_MIN_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_min_objects() {
    Tunable::construct(
        SHAPE_CHANGE_MIN_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.min_objects".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest objects in the offset-shifted object family".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_MAX_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_max_objects() {
    Tunable::construct(
        SHAPE_CHANGE_MAX_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.max_objects".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most objects in the offset-shifted object family".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_WARMUP_OBJECTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_warmup_objects() {
    Tunable::construct(
        SHAPE_CHANGE_WARMUP_OBJECTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.warmup_objects".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"number of objects passed to the consumer function before the optimization request".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_consumer_max_statements() {
    Tunable::construct(
        SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.consumer_max_statements".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the consumer function of the object family".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_turbofan_chance() {
    Tunable::construct(SHAPE_CHANGE_TURBOFAN_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ShapeChange.turbofan_chance".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the consumer function".as_ptr(), __size: 106, _of: std::marker::PhantomData });
}

pub static SHAPE_CHANGE_PROTO_SEQ_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_chance() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.proto_seq_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a sequential prototype property assignment pattern followed by new".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_existing_ctor_chance() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.proto_seq_existing_ctor_chance".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the prototype assignment sequence uses a visible function or class".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_min_props() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.proto_seq_min_props".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        2.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest properties assigned to the prototype in sequence".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_proto_seq_max_props() {
    Tunable::construct(
        SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.proto_seq_max_props".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most properties assigned to the prototype in sequence".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_chance() {
    Tunable::construct(SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ShapeChange.shared_prefix_chance".as_ptr(), __size: 43, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of four sibling objects whose property sequences share a prefix and differ in the last field".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_literal_chance() {
    Tunable::construct(
        SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.shared_prefix_literal_chance".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the siblings are object literals instead of empty objects followed by stores"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_rename_chance() {
    Tunable::construct(SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ShapeChange.shared_prefix_rename_chance".as_ptr(), __size: 50, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the last sibling adds another name instead of the same name with a value of another representation".as_ptr(), __size: 115, _of: std::marker::PhantomData });
}

pub static SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_shape_change_shared_prefix_consumer_chance() {
    Tunable::construct(
        SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ShapeChange.shared_prefix_consumer_chance".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a function that loads the last field of each sibling and is then optimized"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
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
pub unsafe fn shared_prefix_family(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    while VectorStringViewAllocator::size(&raw const names) < 4 {
        let mut name = CodeGen::property_name(cg);
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) || !is_identifier_name(name)
            || !eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
                find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    VectorStringViewAllocator::begin(&raw mut names),
                    VectorStringViewAllocator::end(&raw mut names),
                    &raw const name,
                ),
                VectorStringViewAllocator::end(&raw mut names),
            )
        {
            name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
        VectorStringViewAllocator::push_back(&raw mut names, name);
    }
    // The shared values of the prefix: generated once, used by all siblings.
    rt::scoped!(VectorExpressionPtrAllocator, prefix_values = VectorExpressionPtrAllocator::new());
    for _ in 0..2i32 {
        let mut value = CodeGen::value(cg, JsType::Unknown, 1);
        if !(*value).base.is::<{ Identifier::KIND as u8 }>() && !(*value).base.is::<{ NumericLiteral::KIND as u8 }>() {
            push(
                out,
                CodeGen::declare(
                    cg,
                    value,
                    Builder::guess_type(value),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            value = id(t, last_declared(ctx)) as *mut Expression;
        }
        VectorExpressionPtrAllocator::push_back(&raw mut prefix_values, value);
    }
    let rep = Random::index(r, 4) as i32;
    let mut other_rep = Random::index(r, 3) as i32;
    if other_rep >= rep {
        other_rep = other_rep.wrapping_add(1);
    }
    let rename = Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_RENAME_CHANCE.p()));
    let literals = Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_LITERAL_CHANCE.p()));
    rt::scoped!(VectorStringViewAllocator, objects = VectorStringViewAllocator::new());
    for i in 0..4i32 {
        // Sibling i has i + 1 fields, except the last one, which has 3.
        let fields: i32 = if i < 3 { i + 1 } else { 3 };
        rt::scoped!(VectorStringViewPairAllocatorExpression, props = VectorStringViewPairAllocatorExpression::new());
        for k in 0..fields {
            let mut name = *VectorStringViewAllocator::index(&raw mut names, k as usize);
            let mut value: *mut Expression = if k < 2 {
                if (**VectorExpressionPtrAllocator::index(&raw mut prefix_values, k as usize))
                    .base
                    .is::<{ Identifier::KIND as u8 }>()
                {
                    id(
                        t,
                        (*Node::cast::<Identifier>(*VectorExpressionPtrAllocator::index(
                            &raw mut prefix_values,
                            k as usize,
                        ) as *mut Node))
                        .name,
                    ) as *mut Expression
                } else {
                    num(
                        t,
                        (*Node::cast::<NumericLiteral>(*VectorExpressionPtrAllocator::index(
                            &raw mut prefix_values,
                            k as usize,
                        ) as *mut Node))
                        .value,
                    ) as *mut Expression
                }
            } else if i < 3 {
                field_value(ctx, cg, rep)
            } else if rename {
                name = *VectorStringViewAllocator::index(&raw mut names, 3);
                field_value(ctx, cg, rep)
            } else {
                field_value(ctx, cg, other_rep)
            };
            VectorStringViewPairAllocatorExpression::emplace_back::<
                basic_string_view<i8, CharTraitsI8>,
                *mut Expression,
                *mut basic_string_view<i8, CharTraitsI8>,
                *mut *mut Expression,
            >(&raw mut props, name, value);
        }
        let obj = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        if literals {
            rt::scoped!(VectorNodePtrAllocator, nodes = VectorNodePtrAllocator::new());
            let mut begin = VectorStringViewPairAllocatorExpression::begin(&raw mut props);
            let end = VectorStringViewPairAllocatorExpression::end(&raw mut props);
            while !eq_wrap_iter::<PairStringViewBasicStringViewExpression>(begin, end) {
                let parts = begin.deref() as *const PairStringViewBasicStringViewExpression;
                let mut name = &raw const (*parts).first;
                let mut value = &raw const (*parts).second;
                VectorNodePtrAllocator::push_back_move_move(&raw mut nodes, prop(t, *name, *value) as *mut Node);
                __wrap_iter::<*mut PairStringViewBasicStringViewExpression>::inc_2(&raw mut begin);
            }
            push(
                out,
                const_(
                    t,
                    obj,
                    object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut nodes)).0) as *mut Expression,
                ) as *mut Statement,
            );
        } else {
            push(
                out,
                const_(t, obj, object(t, &mut rt::scoped(VectorNodePtrAllocator::new()).0) as *mut Expression)
                    as *mut Statement,
            );
            let mut begin = VectorStringViewPairAllocatorExpression::begin(&raw mut props);
            let end = VectorStringViewPairAllocatorExpression::end(&raw mut props);
            while !eq_wrap_iter::<PairStringViewBasicStringViewExpression>(begin, end) {
                let parts = begin.deref() as *const PairStringViewBasicStringViewExpression;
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
                __wrap_iter::<*mut PairStringViewBasicStringViewExpression>::inc_2(&raw mut begin);
            }
        }
        GenContext::declare(ctx, obj, JsType::Object, true);
        VectorStringViewAllocator::push_back(&raw mut objects, obj);
    }
    if !Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_CONSUMER_CHANCE.p())) {
        return;
    }
    // A load of the last field that sees all siblings, then optimized.
    let fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        let mut t_3 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_5, VectorStringViewAllocator);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        VectorStringViewAllocator::construct_from_initializer_list(
            t_5.p(),
            InitializerListStringView {
                __begin: {
                    t_3 = [param];
                    &raw const t_3
                } as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1,
            },
        );
        push(
            out,
            function_decl(
                t,
                fn_name,
                t_5.live(),
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [return_(
                                    t,
                                    member(
                                        t,
                                        id(t, param) as *mut Expression,
                                        *VectorStringViewAllocator::index(
                                            &raw mut names,
                                            if rename { 3i32 } else { 2i32 } as usize,
                                        ),
                                    ) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, VectorExpressionPtrAllocator);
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
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    rt::scoped!(VectorExpressionPtrAllocator, all = VectorExpressionPtrAllocator::new());
    for obj in rt::values(
        VectorStringViewAllocator::begin(&raw mut objects).__i,
        VectorStringViewAllocator::end(&raw mut objects).__i,
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut all, id(t, obj) as *mut Expression);
    }
    let elem = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        let mut t_5 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_6, VectorStatementPtrAllocator);
        VectorExpressionPtrAllocator::construct_copy(t_2.p(), &raw const all);
        push(
            out,
            for_of(
                t,
                VariableKind::Const,
                elem,
                array(t, t_2.live()) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_5 = [CodeGen::stmt(
                                    cg,
                                    call(t, id(t, fn_name) as *mut Expression, {
                                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                                            t_4.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin: {
                                                    t_3 = [id(t, elem) as *mut Expression];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size: 1,
                                            },
                                        );
                                        t_4.live()
                                    }) as *mut Expression,
                                )];
                                &raw const t_5
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_6.live()
                }) as *mut Statement,
                false,
            ) as *mut Statement,
        );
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
                    if Random::chance(r, Tunable::call(SHAPE_CHANGE_TURBOFAN_CHANCE.p())) {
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
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::declare(
                cg,
                call(t, id(t, fn_name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [id(
                                    t,
                                    *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut objects),
                                ) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

pub unsafe fn gen_shape_change(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_SHARED_PREFIX_CHANCE.p())) {
        shared_prefix_family(ctx, cg, out);
        return true;
    }
    let safe_prop = GenShapeChangeClosure { cg };
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_HOMOMORPHIC_CHANCE.p())) {
        // Several objects share one property at different offsets. A consumer
        // function warms up on a subset, optimizes, and then runs on all objects.
        let common = GenShapeChangeClosure::call(&raw const safe_prop);
        let min_objs = Tunable::as_int(SHAPE_CHANGE_MIN_OBJECTS.p());
        let max_objs = min_objs.max(Tunable::as_int(SHAPE_CHANGE_MAX_OBJECTS.p()));
        let total = Random::range(r, min_objs as isize, max_objs as isize) as i32;
        let warmup_count = Tunable::as_int(SHAPE_CHANGE_WARMUP_OBJECTS.p()).max(1).min(total.wrapping_sub(1));
        rt::scoped!(VectorStringViewAllocator, objs = VectorStringViewAllocator::new());
        VectorStringViewAllocator::reserve(&raw mut objs, total as usize);
        for _ in 0..total {
            let prefix = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let obj = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            {
                let mut t_2 = rt::room!([*mut Node; 1]);
                rt::temp!(t_3, VectorNodePtrAllocator);
                VectorNodePtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Node> {
                        __begin: {
                            t_2 = [prop(t, prefix, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node];
                            &raw const t_2
                        } as *const *mut Node,
                        __size: 1,
                    },
                );
                push(out, let_(t, obj, ast_builder::object(t, t_3.live()) as *mut Expression) as *mut Statement);
            }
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
            let suffix = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"q".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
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
            VectorStringViewAllocator::push_back(&raw mut objs, obj);
        }
        let fn_name = Builder::fresh_name(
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
        rt::object!(
            VectorStatementPtrAllocator,
            extra = CodeGen::body(
                &raw mut f_cg,
                f_ctx,
                Random::small_count(r, Tunable::as_int(SHAPE_CHANGE_CONSUMER_MAX_STATEMENTS.p()), 0.5)
            )
        );
        VectorStatementPtrAllocator::insert_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(&raw mut body)),
            VectorStatementPtrAllocator::begin(extra),
            VectorStatementPtrAllocator::end(extra),
        );
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 1)) as *mut Statement,
        );
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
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
            push(
                out,
                function_decl(
                    t,
                    fn_name,
                    t_3.live(),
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
        rt::scoped!(VectorExpressionPtrAllocator, warmup_elems = VectorExpressionPtrAllocator::new());
        rt::scoped!(VectorExpressionPtrAllocator, all_elems = VectorExpressionPtrAllocator::new());
        for i in 0..total {
            if i < warmup_count {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut warmup_elems,
                    id(t, *VectorStringViewAllocator::index(&raw mut objs, i as usize)) as *mut Expression,
                );
            }
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut all_elems,
                id(t, *VectorStringViewAllocator::index(&raw mut objs, i as usize)) as *mut Expression,
            );
        }
        let elem1 = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_6, VectorStatementPtrAllocator);
            *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut warmup_elems);
            push(
                out,
                for_of(
                    t,
                    VariableKind::Const,
                    elem1,
                    array(t, t_2.live()) as *mut Expression,
                    block(t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_6.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_5 = [CodeGen::stmt(
                                        cg,
                                        call(t, id(t, fn_name) as *mut Expression, {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_3 = [id(t, elem1) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        }) as *mut Expression,
                                    )];
                                    &raw const t_5
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_6.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
        let tier: *const i8 = if Random::chance(r, Tunable::call(SHAPE_CHANGE_TURBOFAN_CHANCE.p())) {
            c"OptimizeFunctionOnNextCall".as_ptr()
        } else {
            c"OptimizeMaglevOnNextCall".as_ptr()
        };
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(t, basic_string_view::<i8, CharTraitsI8>::from_s(tier), {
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
                    }) as *mut Expression,
                ),
            );
        }
        let elem2 = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_6, VectorStatementPtrAllocator);
            *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut all_elems);
            push(
                out,
                for_of(
                    t,
                    VariableKind::Const,
                    elem2,
                    array(t, t_2.live()) as *mut Expression,
                    block(t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_6.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_5 = [CodeGen::stmt(
                                        cg,
                                        call(t, id(t, fn_name) as *mut Expression, {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_3 = [id(t, elem2) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        }) as *mut Expression,
                                    )];
                                    &raw const t_5
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_6.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
        return true;
    }
    if Random::chance(r, Tunable::call(SHAPE_CHANGE_PROTO_SEQ_CHANCE.p())) {
        // Fuzzilli's ProtoAssignSeqOptFuzzer template. A sequence of stores on
        // C.prototype followed by new C(...) exercises set_prototype_properties.
        let mut ctor: *mut Identifier = std::ptr::null_mut::<Identifier>();
        if Random::chance(r, Tunable::call(SHAPE_CHANGE_PROTO_SEQ_EXISTING_CTOR_CHANCE.p())) {
            ctor = CodeGen::variable(cg, if Random::coin(r) { JsType::Class } else { JsType::Function });
        }
        let ctor_name: basic_string_view<i8, CharTraitsI8>;
        if !ctor.is_null() {
            ctor_name = (*ctor).name;
        } else {
            ctor_name = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"C".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let param = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::object!(
                cbody = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<
                    *mut Statement,
                > {
                    __begin: &[expr_stmt(
                        t,
                        assign(
                            t,
                            member(t, this_(t) as *mut Expression, GenShapeChangeClosure::call(&raw const safe_prop))
                                as *mut Expression,
                            id(t, param) as *mut Expression,
                            AssignOp::Assign
                        ) as *mut Expression
                    ) as *mut Statement] as *const [*mut Statement; 1]
                        as *const *mut Statement,
                    __size: 1
                })
            );
            {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                rt::temp!(t_3, VectorStringViewAllocator);
                rt::temp!(t_4, VectorStatementPtrAllocator);
                push(
                    out,
                    function_decl(
                        t,
                        ctor_name,
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [param];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorStatementPtrAllocator::new_move(cbody);
                            t_4.live()
                        },
                        false,
                        false,
                    ) as *mut Statement,
                );
            }
            GenContext::declare(ctx, ctor_name, JsType::Class, false);
        }
        let min_props = Tunable::as_int(SHAPE_CHANGE_PROTO_SEQ_MIN_PROPS.p());
        let max_props = min_props.max(Tunable::as_int(SHAPE_CHANGE_PROTO_SEQ_MAX_PROPS.p()));
        let count = Random::range(r, min_props as isize, max_props as isize) as i32;
        for _ in 0..count {
            let proto = member(
                t,
                id(t, ctor_name) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prototype".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            push(
                out,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(t, proto, GenShapeChangeClosure::call(&raw const safe_prop)) as *mut Expression,
                        CodeGen::value(cg, JsType::Unknown, 1),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                make(t, id(t, ctor_name) as *mut Expression, {
                    CodeGen::arguments_i32(t_2.p(), cg, 0, 2);
                    t_2.live()
                }) as *mut Expression,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                1.0,
            );
        }
        return true;
    }
    let mut object = CodeGen::variable(cg, JsType::Object);
    if object.is_null() {
        let decl = CodeGen::declare(
            cg,
            CodeGen::object_literal(cg, 1),
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"obj".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        push(out, decl);
        object = id(
            t,
            (*Node::cast::<Identifier>(
                (**VectorVariableDeclarator::index(
                    &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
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
            if eq(
                name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"__proto__".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                name = basic_string_view::<i8, CharTraitsI8> {
                    __data: c"x".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                };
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenShapeChangeClosure {
    pub cg: *mut CodeGen,
}

impl GenShapeChangeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        let name = CodeGen::property_name((*this).cg);
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) || !is_identifier_name(name)
        {
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData }
        } else {
            name
        }
    }
}

pub static ITERATION_ARRAY_TYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iteration_array_type_chance() {
    Tunable::construct(
        ITERATION_ARRAY_TYPE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Iteration.array_type_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the result variable is declared as an array rather than an object".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_iteration(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let source = CodeGen::object_like(cg);
    let v: *mut Expression = match Random::index(r, 4) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Array".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"from".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [source];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [spread(t, source) as *mut Expression];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            array(t, t_3.live()) as *mut Expression
        }
        2 => {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [&raw mut (*spread(t, source)).base.base];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            object(t, t_3.live()) as *mut Expression
        }
        _ => {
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
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"keys".as_ptr(),
                            c"values".as_ptr(),
                            c"entries".as_ptr(),
                            c"getOwnPropertyNames".as_ptr(),
                        ] as *const [*const i8; 4] as *const *const i8,
                        __size: 4,
                    },
                )),
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [source];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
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
            basic_string_view::<i8, CharTraitsI8> { __data: c"arr".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    true
}

// --- discovered APIs and builtin plumbing
// -----------------------------------------

/// "Intl.NumberFormat" -> Intl.NumberFormat (a member chain on identifiers).
pub unsafe fn path_expression(t: *mut Tree, path: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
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

pub unsafe fn member_of(
    t: *mut Tree,
    object: *mut Expression,
    name: basic_string_view<i8, CharTraitsI8>,
) -> *mut Expression {
    if is_identifier_name(name) {
        return member(t, object, name) as *mut Expression;
    }
    index(t, object, str_(t, name) as *mut Expression) as *mut Expression
}

pub static DISCOVERED_API_STATIC_NEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_static_new_chance() {
    Tunable::construct(DISCOVERED_API_STATIC_NEW_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.DiscoveredApi.static_new_chance".as_ptr(), __size: 42, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a static which the target also reported as a constructor (Intl.Locale, Temporal.PlainDate) is called with new".as_ptr(), __size: 126, _of: std::marker::PhantomData });
}

/// Arguments for a discovered callable: typed if the model knows its
/// signature (Environment::discovered_signature), else 0 to `arity` values.
pub unsafe fn discovered_arguments(
    ret: *mut VectorExpressionPtrAllocator,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    path: basic_string_view<i8, CharTraitsI8>,
    member: basic_string_view<i8, CharTraitsI8>,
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
pub unsafe fn discovered_instance_type(
    ctx: *mut GenContext,
    path: basic_string_view<i8, CharTraitsI8>,
    fallback: JsType,
) -> JsType {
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
        let mut path = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_4.p(),
                {
                    <basic_string<i8>>::construct_with_t(t_2.p(), (*api).path, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                c".".as_ptr(),
            );
            add_move_move(&raw mut path, t_4.live(), {
                <basic_string<i8>>::construct_with_t(t_3.p(), (*m).name, rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        let _path = rt::guard(&raw mut path);
        if !type_.is_null() {
            *type_ = discovered_instance_type(ctx, <basic_string<i8>>::to_string_view(&raw const path), JsType::Object);
        }
        return {
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            discovered_arguments(
                t_4.p(),
                ctx,
                cg,
                <basic_string<i8>>::to_string_view(&raw const path),
                basic_string_view::<i8, CharTraitsI8>::new(),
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
        rt::temp!(t_2, VectorExpressionPtrAllocator);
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
    if VectorDiscoveredApi::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Draw by surface: a namespace counts once per static it offers, a
    // function or constructor once, so every producer the target reported
    // is equally likely regardless of how the embedder grouped them.
    let mut total: usize = 0;
    for a in rt::each(VectorDiscoveredApi::begin_const(apis).__i, VectorDiscoveredApi::end_const(apis).__i) {
        total = total.wrapping_add(if matches!((*a).kind, DiscoveredApiKind::Namespace) {
            VectorDiscoveredMember::size(&raw const (*a).statics)
        } else {
            1
        });
    }
    if total == 0 {
        return std::ptr::null_mut::<Expression>();
    }
    let mut pick = Random::index(r, total);
    let mut found: *const DiscoveredApi = std::ptr::null::<DiscoveredApi>();
    for a in rt::each(VectorDiscoveredApi::begin_const(apis).__i, VectorDiscoveredApi::end_const(apis).__i) {
        let weight: usize = if matches!((*a).kind, DiscoveredApiKind::Namespace) {
            VectorDiscoveredMember::size(&raw const (*a).statics)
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
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            make(t, path_expression(t, (*api).path), {
                discovered_arguments(
                    t_2.p(),
                    ctx,
                    cg,
                    (*api).path,
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    false,
                    (*api).arity,
                );
                t_2.live()
            }) as *mut Expression
        }
        DiscoveredApiKind::Function => {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            call(t, path_expression(t, (*api).path), {
                discovered_arguments(
                    t_2.p(),
                    ctx,
                    cg,
                    (*api).path,
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    false,
                    (*api).arity,
                );
                t_2.live()
            }) as *mut Expression
        }
        DiscoveredApiKind::Namespace => {
            if VectorDiscoveredMember::empty(&raw const (*api).statics) {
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
    if VectorDiscoveredApi::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    for attempt in 0..8i32 {
        let api: *const DiscoveredApi = if !preferred.is_null() && attempt < 4 {
            preferred
        } else {
            VectorDiscoveredApi::index_const(apis, Random::index(r, VectorDiscoveredApi::size(apis)))
        };
        let mut callee: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut arity: i32 = 0;
        if matches!((*api).kind, DiscoveredApiKind::Function)
            && (VectorDiscoveredMember::empty(&raw const (*api).statics) || Random::coin(r))
        {
            callee = path_expression(t, (*api).path);
            arity = (*api).arity;
        } else if !VectorDiscoveredMember::empty(&raw const (*api).statics) {
            let m = Random::pick::<DiscoveredMember>(r, &raw const (*api).statics);
            callee = member_of(t, path_expression(t, (*api).path), (*m).name);
            arity = (*m).arity;
        }
        if callee.is_null() || arity < 1 {
            continue;
        }
        rt::object!(VectorExpressionPtrAllocator, args = CodeGen::arguments_i32(cg, 0, arity - 1));
        VectorExpressionPtrAllocator::insert(
            args,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(args)),
            &raw const value,
        );
        return call(t, callee, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0) as *mut Expression;
    }
    std::ptr::null_mut::<Expression>()
}

/// Signatures are unknown, so most calls are guarded; the unguarded
/// minority keeps exceptions (and their handlers) in the picture.
pub static DISCOVERED_API_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_guard_chance() {
    Tunable::construct(
        DISCOVERED_API_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DiscoveredApi.guard_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a discovered-API construction, call or getter load is wrapped in a try/catch"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_constructor_static_chance() {
    Tunable::construct(
        DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DiscoveredApi.constructor_static_chance".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of calling a static of a discovered constructor instead of constructing an instance"
                .as_ptr(),
            __size: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISCOVERED_API_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_method_chance() {
    Tunable::construct(
        DISCOVERED_API_METHOD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DiscoveredApi.method_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.85,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of calling a prototype method on the new instance rather than loading a getter"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISCOVERED_API_FUNCTION_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_function_static_chance() {
    Tunable::construct(
        DISCOVERED_API_FUNCTION_STATIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DiscoveredApi.function_static_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of calling a static of a discovered function instead of the function itself".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISCOVERED_API_NAMESPACE_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_discovered_api_namespace_static_chance() {
    Tunable::construct(
        DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DiscoveredApi.namespace_static_chance".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of calling a static of a discovered namespace rather than loading one of its getters"
                .as_ptr(),
            __size: 96,
            _of: std::marker::PhantomData,
        },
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
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let apis = Environment::discovered((*ctx).env);
    if VectorDiscoveredApi::empty(apis) {
        return false;
    }
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let api = VectorDiscoveredApi::index_const(apis, Random::index(r, VectorDiscoveredApi::size(apis)));
    let call_static = GenDiscoveredApiClosure { ctx, cg, api, out: &raw mut out };
    match (*api).kind {
        DiscoveredApiKind::Constructor => {
            let model = Environment::global((*ctx).env, (*api).path);
            let no_new = !model.is_null() && !(*model).constructible;
            if !VectorDiscoveredMember::empty(&raw const (*api).statics)
                && (no_new || Random::chance(r, Tunable::call(DISCOVERED_API_CONSTRUCTOR_STATIC_CHANCE.p())))
            {
                // `new` throws for some constructors that the model knows (BigInt,
                // Symbol, Iterator): call a static of them instead.
                GenDiscoveredApiClosure::call(
                    &raw const call_static,
                    Random::pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            let value: *mut Expression = {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                make(t, path_expression(t, (*api).path), {
                    discovered_arguments(
                        t_2.p(),
                        ctx,
                        cg,
                        (*api).path,
                        basic_string_view::<i8, CharTraitsI8>::new(),
                        false,
                        (*api).arity,
                    );
                    t_2.live()
                }) as *mut Expression
            };
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                value,
                discovered_instance_type(ctx, (*api).path, JsType::Object),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
            );
            let name = last_declared(ctx);
            if !VectorDiscoveredMember::empty(&raw const (*api).methods)
                && Random::chance(r, Tunable::call(DISCOVERED_API_METHOD_CHANCE.p()))
            {
                let m = Random::pick::<DiscoveredMember>(r, &raw const (*api).methods);
                let f = Environment::discovered_signature((*ctx).env, (*api).path, (*m).name, true);
                {
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    CodeGen::declare_maybe_guarded(
                        cg,
                        out,
                        call(t, member_of(t, id(t, name) as *mut Expression, (*m).name), {
                            if !f.is_null() {
                                CodeGen::arguments(t_2.p(), cg, f);
                            } else {
                                CodeGen::arguments_i32(t_2.p(), cg, 0, (*m).arity);
                            }
                            t_2.live()
                        }) as *mut Expression,
                        if !f.is_null() { (*f).result } else { JsType::Unknown },
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"r".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                        Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                    );
                }
            } else if !VectorDiscoveredMember::empty(&raw const (*api).getters) {
                CodeGen::declare_maybe_guarded(
                    cg,
                    out,
                    member_of(
                        t,
                        id(t, name) as *mut Expression,
                        (*Random::pick::<DiscoveredMember>(r, &raw const (*api).getters)).name,
                    ),
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"r".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                );
            }
            true
        }
        DiscoveredApiKind::Function => {
            if !VectorDiscoveredMember::empty(&raw const (*api).statics)
                && Random::chance(r, Tunable::call(DISCOVERED_API_FUNCTION_STATIC_CHANCE.p()))
            {
                GenDiscoveredApiClosure::call(
                    &raw const call_static,
                    Random::pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            let f = Environment::discovered_signature(
                (*ctx).env,
                (*api).path,
                basic_string_view::<i8, CharTraitsI8>::new(),
                false,
            );
            {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                CodeGen::declare_maybe_guarded(
                    cg,
                    out,
                    call(t, path_expression(t, (*api).path), {
                        if !f.is_null() {
                            CodeGen::arguments(t_2.p(), cg, f);
                        } else {
                            CodeGen::arguments_i32(t_2.p(), cg, 0, (*api).arity);
                        }
                        t_2.live()
                    }) as *mut Expression,
                    if !f.is_null() { (*f).result } else { JsType::Unknown },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"r".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
                );
            }
            true
        }
        DiscoveredApiKind::Namespace => {
            if !VectorDiscoveredMember::empty(&raw const (*api).statics)
                && (VectorDiscoveredMember::empty(&raw const (*api).getters)
                    || Random::chance(r, Tunable::call(DISCOVERED_API_NAMESPACE_STATIC_CHANCE.p())))
            {
                GenDiscoveredApiClosure::call(
                    &raw const call_static,
                    Random::pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            if VectorDiscoveredMember::empty(&raw const (*api).getters) {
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
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
            );
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenDiscoveredApiClosure {
    pub ctx: *mut GenContext,
    pub cg: *mut CodeGen,
    pub api: *const DiscoveredApi,
    pub out: *mut *mut VectorStatementPtrAllocator,
}

impl GenDiscoveredApiClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const DiscoveredMember) {
        let mut type_ = JsType::Unknown;
        let call = discovered_static_call((*this).ctx, (*this).cg, (*this).api, m, &raw mut type_);
        CodeGen::declare_maybe_guarded(
            (*this).cg,
            *(*this).out,
            call,
            type_,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            Tunable::call(DISCOVERED_API_GUARD_CHANCE.p()),
        );
    }
}

pub static PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_object_receiver_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrototypeMethodCall.object_receiver_chance".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the foreign receiver is an object-like value rather than any value".as_ptr(),
            __size: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTOTYPE_METHOD_CALL_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_call_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrototypeMethodCall.call_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of invoking the method with .call rather than .apply".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROTOTYPE_METHOD_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_prototype_method_call_guard_chance() {
    Tunable::construct(
        PROTOTYPE_METHOD_CALL_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrototypeMethodCall.guard_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the invocation is wrapped in a try/catch".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

/// A builtin prototype method applied to an unrelated receiver:
/// `Array.prototype.map.call(obj, f)`, `String.prototype.at.call(123, 0)`.
pub unsafe fn gen_prototype_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let e = (GEN_PROTOTYPE_METHOD_CALL_ENTRIES.p() as *const GenPrototypeMethodCallEntry).add(Random::index(
        r,
        size_of::<[GenPrototypeMethodCallEntry; 11]>() / size_of::<GenPrototypeMethodCallEntry>(),
    ));
    let bt = Environment::for_type((*ctx).env, (*e).type_);
    if bt.is_null() || VectorBuiltinFunction::empty(&raw const (*bt).methods) {
        return false;
    }
    let m = Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods);
    let method = member(
        t,
        member(
            t,
            id(t, basic_string_view::<i8, CharTraitsI8>::from_s((*e).ctor)) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        (*m).name,
    ) as *mut Expression;
    let receiver: *mut Expression =
        if Random::chance(r, Tunable::call(PROTOTYPE_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p())) {
            CodeGen::object_like(cg)
        } else {
            CodeGen::value(cg, JsType::Unknown, 1)
        };
    rt::object!(VectorExpressionPtrAllocator, args = CodeGen::arguments(cg, m));
    let call: *mut Expression = if Random::chance(r, Tunable::call(PROTOTYPE_METHOD_CALL_CALL_CHANCE.p())) {
        VectorExpressionPtrAllocator::insert(
            args,
            __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(args)),
            &raw const receiver,
        );
        call_method(
            t,
            method,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"call".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
        ) as *mut Expression
    } else {
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            call_method(
                t,
                method,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"apply".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                *t_2.p() = VectorExpressionPtrAllocator::new_move(args);
                                t_3 = [receiver, array(t, t_2.live()) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_4.live()
                },
            ) as *mut Expression
        }
    };
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        call,
        (*m).result,
        basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UnboundMethodCall.max_args".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments when the method is a generic name rather than a known builtin".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static UNBOUND_METHOD_CALL_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_builtin_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UnboundMethodCall.builtin_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of taking a builtin method of the object's type rather than a generic method name"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_method_guard_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UnboundMethodCall.method_guard_chance".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the method load is wrapped in a try/catch".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_object_receiver_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UnboundMethodCall.object_receiver_chance".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the new receiver is an object-like value rather than any value".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_unbound_method_call_call_guard_chance() {
    Tunable::construct(
        UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UnboundMethodCall.call_guard_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the call/apply/bind invocation is wrapped in a try/catch".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

/// A method taken off its object and invoked with another `this`, or bound:
/// `const m = obj.method; m.call(other, ...)`, `obj.method.bind(other)(...)`.
pub unsafe fn gen_unbound_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let object = CodeGen::variable(cg, JsType::Unknown);
    if object.is_null() {
        return false;
    }
    let mut type_ = JsType::Unknown;
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, (*object).name) {
            type_ = (*v).type_;
            break;
        }
    }
    let bt = Environment::for_type((*ctx).env, type_);
    let mut min_args: i32 = 0;
    let mut max_args = Tunable::as_int(UNBOUND_METHOD_CALL_MAX_ARGS.p());
    let method_name: basic_string_view<i8, CharTraitsI8>;
    if !bt.is_null()
        && !VectorBuiltinFunction::empty(&raw const (*bt).methods)
        && Random::chance(r, Tunable::call(UNBOUND_METHOD_CALL_BUILTIN_CHANCE.p()))
    {
        let m = Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods);
        method_name = (*m).name;
        min_args = (*m).min_args;
        max_args = (*m).max_args;
    } else {
        method_name = basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
            r,
            initializer_list::<*const i8> {
                __begin: &[
                    c"toString".as_ptr(),
                    c"valueOf".as_ptr(),
                    c"call".as_ptr(),
                    c"apply".as_ptr(),
                    c"bind".as_ptr(),
                    c"constructor".as_ptr(),
                    c"hasOwnProperty".as_ptr(),
                    c"toLocaleString".as_ptr(),
                ] as *const [*const i8; 8] as *const *const i8,
                __size: 8,
            },
        ));
    }
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        member_of(t, id(t, (*object).name) as *mut Expression, method_name),
        JsType::Function,
        basic_string_view::<i8, CharTraitsI8> { __data: c"m".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        Tunable::call(UNBOUND_METHOD_CALL_METHOD_GUARD_CHANCE.p()),
    );
    let m = last_declared(ctx);
    let receiver: *mut Expression = if Random::chance(r, Tunable::call(UNBOUND_METHOD_CALL_OBJECT_RECEIVER_CHANCE.p()))
    {
        CodeGen::object_like(cg)
    } else {
        CodeGen::value(cg, JsType::Unknown, 1)
    };
    rt::object!(VectorExpressionPtrAllocator, args = CodeGen::arguments_i32(cg, min_args, max_args));
    let call: *mut Expression = match Random::index(r, 3) {
        0 => {
            VectorExpressionPtrAllocator::insert(
                args,
                __wrap_iter::<*const *mut Expression>::from_ptr(VectorExpressionPtrAllocator::begin(args)),
                &raw const receiver,
            );
            call_method(
                t,
                id(t, m) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"call".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
            ) as *mut Expression
        }
        1 => {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(t, m) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"apply".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                *t_2.p() = VectorExpressionPtrAllocator::new_move(args);
                                t_3 = [receiver, array(t, t_2.live()) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_4.live()
                },
            ) as *mut Expression
        }
        _ => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, VectorExpressionPtrAllocator);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            ast_builder::call(
                t,
                call_method(
                    t,
                    id(t, m) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bind".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [receiver];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
                {
                    *t_3.p() = VectorExpressionPtrAllocator::new_move(args);
                    t_3.live()
                },
            ) as *mut Expression
        }
    };
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        call,
        JsType::Unknown,
        basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        Tunable::call(UNBOUND_METHOD_CALL_CALL_GUARD_CHANCE.p()),
    );
    true
}

pub static BUILTIN_OVERWRITE_PROTOTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_prototype_chance() {
    Tunable::construct(
        BUILTIN_OVERWRITE_PROTOTYPE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinOverwrite.prototype_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of overwriting a prototype method rather than a static method of a namespace"
                .as_ptr(),
            __size: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_OVERWRITE_SYMBOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_symbol_chance() {
    Tunable::construct(BUILTIN_OVERWRITE_SYMBOL_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.BuiltinOverwrite.symbol_chance".as_ptr(), __size: 41, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the overwritten prototype member is a well-known symbol hook rather than a named method".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

pub static BUILTIN_OVERWRITE_CALLABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_callable_chance() {
    Tunable::construct(
        BUILTIN_OVERWRITE_CALLABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinOverwrite.callable_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the replacement is an existing callable rather than a fresh function".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_OVERWRITE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_element_chance() {
    Tunable::construct(BUILTIN_OVERWRITE_ELEMENT_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.BuiltinOverwrite.element_chance".as_ptr(), __size: 42, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of an element store at a small index of Array.prototype or Object.prototype instead, which the holes of arrays then read".as_ptr(), __size: 132, _of: std::marker::PhantomData });
}

pub static BUILTIN_OVERWRITE_MAX_INDEX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_overwrite_max_index() {
    Tunable::construct(
        BUILTIN_OVERWRITE_MAX_INDEX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinOverwrite.max_index".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        1024.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest index of such an element store".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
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
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_ELEMENT_CHANCE.p())) {
        // A hole of an array, or a missing element of an object, now finds this
        // value on the prototype chain.
        let proto = member(
            t,
            id(
                t,
                if Random::coin(r) {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Array".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Object".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    }
                },
            ) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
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
            .add(Random::index(r, size_of::<[GenBuiltinOverwriteEntry; 8]>() / size_of::<GenBuiltinOverwriteEntry>()));
        let bt = Environment::for_type((*ctx).env, (*e).type_);
        if bt.is_null() || VectorBuiltinFunction::empty(&raw const (*bt).methods) {
            return false;
        }
        let proto = member(
            t,
            id(t, basic_string_view::<i8, CharTraitsI8>::from_s((*e).ctor)) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_SYMBOL_CHANCE.p())) {
            ast_builder::index(
                t,
                proto,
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
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[
                                c"iterator".as_ptr(),
                                c"toPrimitive".as_ptr(),
                                c"hasInstance".as_ptr(),
                                c"species".as_ptr(),
                                c"toStringTag".as_ptr(),
                                c"isConcatSpreadable".as_ptr(),
                                c"match".as_ptr(),
                                c"replace".as_ptr(),
                                c"split".as_ptr(),
                            ] as *const [*const i8; 9] as *const *const i8,
                            __size: 9,
                        },
                    )),
                ) as *mut Expression,
            ) as *mut Expression
        } else {
            member(t, proto, (*Random::pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name) as *mut Expression
        }
    } else {
        rt::scoped!(VectorBuiltinGlobalPtrAllocator, namespaces = VectorBuiltinGlobalPtrAllocator::new());
        let range = Environment::globals((*ctx).env);
        for g in rt::each(
            VectorBuiltinGlobalAllocator::begin_const(range).__i,
            VectorBuiltinGlobalAllocator::end_const(range).__i,
        ) {
            if !VectorBuiltinFunction::empty(&raw const (*g).static_methods) {
                VectorBuiltinGlobalPtrAllocator::push_back_move_move(&raw mut namespaces, g);
            }
        }
        if VectorBuiltinGlobalPtrAllocator::empty(&raw const namespaces) {
            return false;
        }
        let g = *Random::pick_ref::<*const BuiltinGlobal>(r, &raw mut namespaces);
        member(
            t,
            CodeGen::global_path(cg, (*g).name),
            (*Random::pick::<BuiltinFunction>(r, &raw const (*g).static_methods)).name,
        ) as *mut Expression
    };
    let replacement: *mut Expression = if Random::chance(r, Tunable::call(BUILTIN_OVERWRITE_CALLABLE_CHANCE.p())) {
        CodeGen::callable(cg)
    } else {
        CodeGen::function_value(cg, (*ctx).depth.wrapping_add(1), std::ptr::null_mut::<VectorJsType>())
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.min_params".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"fewest parameters of the constructor function (the first one is passed to the new.target fallback)"
                    .as_ptr(),
            __size: 98,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_max_params() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.max_params".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the constructor function".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_max_fields() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_MAX_FIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.max_fields".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most this.x = ... initializations in the constructor body".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_param_field_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.param_field_chance".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a field is initialized from the matching parameter rather than a fresh value"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_length_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_LENGTH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.length_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an extra this.length = <integer> initialization".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_prototype_method_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunction.prototype_method_chance".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of adding a method to C.prototype".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

/// A constructor function in the old style, with `new.target`, `this.x =`
/// initialization, default and rest parameters, then instantiated.
pub unsafe fn gen_constructor_function(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"C".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    let np = Random::range(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MIN_PARAMS.p()) as isize,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MAX_PARAMS.p()) as isize,
    ) as i32;
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    rt::scoped!(VectorJsType, types = VectorJsType::new());
    rt::object!(
        VectorExpressionPtrAllocator,
        param_nodes = CodeGen::parameters(
            cg,
            nested,
            np,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            &raw mut params,
            &raw mut types
        )
    );
    let mut inner = CodeGen::new(nested);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    // if (!new.target) { throw ... } / return new C(...)
    {
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_5, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            if_(
                t,
                unary(t, UnaryOp::Not, new_target(t) as *mut Expression) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [return_(
                                    t,
                                    make(t, id(t, name) as *mut Expression, {
                                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin: {
                                                    t_3 =
                                                        [id(t, *VectorStringViewAllocator::index(&raw mut params, 0))
                                                            as *mut Expression];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size: 1,
                                            },
                                        );
                                        t_2.live()
                                    }) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    let fields: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_MAX_FIELDS.p()).wrapping_sub(1),
        0.5,
    ));
    for i in 0..fields {
        let value: *mut Expression =
            if i < np && Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_PARAM_FIELD_CHANCE.p())) {
                id(t, *VectorStringViewAllocator::index(&raw mut params, i as usize)) as *mut Expression
            } else {
                CodeGen::value(&raw mut inner, JsType::Unknown, 1)
            };
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            expr_stmt(
                t,
                assign(
                    t,
                    member(
                        t,
                        this_(t) as *mut Expression,
                        *VectorStringViewAllocator::index_const(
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
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            expr_stmt(
                t,
                assign(
                    t,
                    member(
                        t,
                        this_(t) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"length".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    CodeGen::integer(&raw mut inner),
                    AssignOp::Assign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    let decl = function_decl(
        t,
        name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
        false,
        false,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, param_nodes);
    push(out, decl as *mut Statement);
    GenContext::declare(ctx, name, JsType::Class, false);
    VectorJsType::assign_x_vector_3(
        &raw mut (*Builder::record_info((*ctx).builder, name)).parameters,
        &raw const types,
    );
    if Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_PROTOTYPE_METHOD_CHANCE.p())) {
        // A prototype method that uses this.
        rt::object!(method_ctx = GenContext::nested(ctx, true, false, false, false));
        rt::scoped!(VectorStatementPtrAllocator, mbody = VectorStatementPtrAllocator::new());
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut mbody,
            return_(
                t,
                member(
                    t,
                    this_(t) as *mut Expression,
                    *VectorStringViewAllocator::index_const(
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
                        member(
                            t,
                            id(t, name) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"prototype".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[
                                    c"get".as_ptr(),
                                    c"valueOf".as_ptr(),
                                    c"toString".as_ptr(),
                                    c"m".as_ptr(),
                                    c"f".as_ptr(),
                                ] as *const [*const i8; 5] as *const *const i8,
                                __size: 5,
                            },
                        )),
                    ) as *mut Expression,
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut mbody)).0,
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
        rt::temp!(t_5, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::declare(
                cg,
                make(t, id(t, name) as *mut Expression, {
                    CodeGen::arguments_for(t_5.p(), cg, &raw const types);
                    t_5.live()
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
    true
}

// --- async / generators
// ---------------------------------------------------------

pub unsafe fn gen_await(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let value: *mut Expression = match Random::index(r, 4) {
        0 => CodeGen::value(cg, JsType::Promise, 1),
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Promise".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::coin(r) {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"resolve".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reject".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    }
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        _ => CodeGen::value(cg, JsType::Unknown, 1),
    };
    let a = await_(t, value) as *mut Expression;
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                a,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, a));
    }
    true
}

pub static YIELD_DELEGATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_delegate_chance() {
    Tunable::construct(
        YIELD_DELEGATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Yield.delegate_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of yield* over an array".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static YIELD_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_yield_value_chance() {
    Tunable::construct(
        YIELD_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Yield.value_chance".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a plain yield has a value".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_yield(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
        push(
            out,
            CodeGen::declare(
                cg,
                y,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, y));
    }
    true
}

pub static ASYNC_IIFE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_async_iife_max_statements() {
    Tunable::construct(
        ASYNC_IIFE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.AsyncIife.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the async IIFE body".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_async_iife(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, true, true, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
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
    rt::scoped!(VectorStatementPtrAllocator, await_stmt = VectorStatementPtrAllocator::new());
    gen_await(nested, &raw mut inner, &raw mut await_stmt);
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body).add(Random::index(
            r,
            VectorStatementPtrAllocator::size(body).wrapping_add(1),
        )
            as isize)),
        VectorStatementPtrAllocator::begin(&raw mut await_stmt),
        VectorStatementPtrAllocator::end(&raw mut await_stmt),
    );
    let fn_ = arrow(
        t,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        /* is_async= */ true,
    ) as *mut Expression;
    let call = ast_builder::call(t, fn_, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression;
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Promise,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub static GENERATOR_ITERATE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_statements() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.max_statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the generator body besides the yields".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_yields() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_YIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.max_yields".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most yields in the generator body".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_loop_max_statements() {
    Tunable::construct(
        GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.loop_max_statements".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the for-of body that consumes the generator".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_steps() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.max_steps".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most manual next(), return() and throw() steps when the generator is not consumed by a loop"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_NEXT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_next_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_NEXT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.next_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a manual step is it.next() rather than it.return()".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_throw_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_THROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.throw_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a manual step is it.throw(v) in a try statement".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_MIN_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_min_params() {
    Tunable::construct(
        GENERATOR_ITERATE_MIN_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.min_params".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest parameters of the generator function".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_params() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.max_params".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the generator function".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_optimize_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_OPTIMIZE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.optimize_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the generator function runs in a warm-up loop, is optimized and runs again"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_MAX_WARMUPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_max_warmups() {
    Tunable::construct(
        GENERATOR_ITERATE_MAX_WARMUPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.max_warmups".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most iterations of the warm-up loop".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GENERATOR_ITERATE_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_generator_iterate_turbofan_chance() {
    Tunable::construct(
        GENERATOR_ITERATE_TURBOFAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GeneratorIterate.turbofan_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_generator_iterate(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    // A generator function with parameters and yields, then runs of it.
    let mut name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"gen".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, false, true));
    let mut np = Random::range(
        r,
        Tunable::as_int(GENERATOR_ITERATE_MIN_PARAMS.p()) as isize,
        Tunable::as_int(GENERATOR_ITERATE_MAX_PARAMS.p()) as isize,
    ) as i32;
    rt::object!(
        VectorExpressionPtrAllocator,
        params = CodeGen::parameters(
            cg,
            nested,
            np,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            std::ptr::null_mut::<VectorJsType>()
        )
    );
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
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
        rt::scoped!(VectorStatementPtrAllocator, y = VectorStatementPtrAllocator::new());
        gen_yield(nested, &raw mut inner, &raw mut y);
        VectorStatementPtrAllocator::insert_with_last(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                VectorStatementPtrAllocator::begin(body)
                    .add(Random::index(r, VectorStatementPtrAllocator::size(body).wrapping_add(1)) as isize),
            ),
            VectorStatementPtrAllocator::begin(&raw mut y),
            VectorStatementPtrAllocator::end(&raw mut y),
        );
    }
    let fn_ = function_decl(
        t,
        name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
        false,
        true,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
    push(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    // One run of the generator at `at`: a for-of loop over g(...), or manual
    // steps of it = g(...).
    let loop_ = Random::coin(r);
    let run = GenGeneratorIterateClosure {
        t: &raw mut t,
        name: &raw mut name,
        np: &raw mut np,
        loop_: &raw const loop_,
        ctx,
        r,
    };
    if !Random::chance(r, Tunable::call(GENERATOR_ITERATE_OPTIMIZE_CHANCE.p())) {
        GenGeneratorIterateClosure::call(&raw const run, ctx, out);
        return true;
    }
    // Warm-up runs, then a run of the optimized code. The optimized code of a
    // generator function runs when next() resumes the generator.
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
                                    t_2 = [id(t, name) as *mut Expression];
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
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(warmup = GenContext::inner(ctx, true, false));
    GenContext::declare(warmup, counter, JsType::Number, false);
    rt::scoped!(VectorStatementPtrAllocator, warmup_body = VectorStatementPtrAllocator::new());
    GenGeneratorIterateClosure::call(&raw const run, warmup, &raw mut warmup_body);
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
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut warmup_body)).0) as *mut Statement,
        ) as *mut Statement,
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
                    if Random::chance(r, Tunable::call(GENERATOR_ITERATE_TURBOFAN_CHANCE.p())) {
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
                                    t_2 = [id(t, name) as *mut Expression];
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
    GenGeneratorIterateClosure::call(&raw const run, ctx, out);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenGeneratorIterateClosure {
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
    pub np: *mut i32,
    pub loop_: *const bool,
    pub ctx: *mut GenContext,
    pub r: *mut Random,
}

impl GenGeneratorIterateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, at: *mut GenContext, into: *mut VectorStatementPtrAllocator) {
        let mut acg = CodeGen::new(at);
        let call = CodeGen::call_with_arguments(
            &raw mut acg,
            id(*(*this).t, *(*this).name) as *mut Expression,
            (*(*this).np).wrapping_add(1),
        ) as *mut Expression;
        if *(*this).loop_ {
            let e = Builder::fresh_name(
                (*(*this).ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"e".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::object!(loop_ctx = GenContext::inner(at, true, false));
            GenContext::declare(loop_ctx, e, JsType::Unknown, false);
            let mut lcg = CodeGen::new(loop_ctx);
            rt::object!(
                VectorStatementPtrAllocator,
                lbody = CodeGen::body(
                    &raw mut lcg,
                    loop_ctx,
                    1i32.wrapping_add(Random::small_count(
                        (*this).r,
                        Tunable::as_int(GENERATOR_ITERATE_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                        0.5
                    ))
                )
            );
            VectorStatementPtrAllocator::push_back_move_move(
                into,
                for_of(
                    *(*this).t,
                    VariableKind::Const,
                    e,
                    call,
                    block(*(*this).t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(lbody)).0)
                        as *mut Statement,
                    false,
                ) as *mut Statement,
            );
            return;
        }
        VectorStatementPtrAllocator::push_back_move_move(
            into,
            CodeGen::declare(
                &raw mut acg,
                call,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"it".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        let it_name = last_declared(at);
        let steps: i32 = 1i32.wrapping_add(Random::small_count(
            (*this).r,
            Tunable::as_int(GENERATOR_ITERATE_MAX_STEPS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..steps {
            if Random::chance((*this).r, Tunable::call(GENERATOR_ITERATE_THROW_CHANCE.p())) {
                // The generator gets the exception at its yield, and it can catch
                // it there. Otherwise the try statement here catches it.
                {
                    let mut t = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    let mut t_3 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_4, VectorStatementPtrAllocator);
                    rt::temp!(t_5, VectorStatementPtrAllocator);
                    VectorStatementPtrAllocator::push_back_move_move(
                        into,
                        try_(
                            *(*this).t,
                            {
                                VectorStatementPtrAllocator::construct_from_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin: {
                                            t_3 = [CodeGen::stmt(
                                                &raw mut acg,
                                                call_method(
                                                    *(*this).t,
                                                    id(*(*this).t, it_name) as *mut Expression,
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"throw".as_ptr(),
                                                        __size: 5,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    {
                                                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                            t_2.p(),
                                                            initializer_list::<*mut Expression> {
                                                                __begin: {
                                                                    t = [CodeGen::value(
                                                                        &raw mut acg,
                                                                        JsType::Unknown,
                                                                        1,
                                                                    )];
                                                                    &raw const t
                                                                }
                                                                    as *const *mut Expression,
                                                                __size: 1,
                                                            },
                                                        );
                                                        t_2.live()
                                                    },
                                                ) as *mut Expression,
                                            )];
                                            &raw const t_3
                                        } as *const *mut Statement,
                                        __size: 1,
                                    },
                                );
                                t_4.live()
                            },
                            Builder::fresh_name(
                                (*(*this).ctx).builder,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"e".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            {
                                *t_5.p() = VectorStatementPtrAllocator::new();
                                t_5.live()
                            },
                            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                        ) as *mut Statement,
                    );
                }
                continue;
            }
            rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
            if Random::coin((*this).r) {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    CodeGen::value(&raw mut acg, JsType::Unknown, 1),
                );
            }
            let step: *const i8 = if Random::chance((*this).r, Tunable::call(GENERATOR_ITERATE_NEXT_CHANCE.p())) {
                c"next".as_ptr()
            } else {
                c"return".as_ptr()
            };
            VectorStatementPtrAllocator::push_back_move_move(
                into,
                CodeGen::declare(
                    &raw mut acg,
                    call_method(
                        *(*this).t,
                        id(*(*this).t, it_name) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(step),
                        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
                    ) as *mut Expression,
                    JsType::Object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
    }
}

pub static PROMISE_THEN_RESOLVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_resolve_chance() {
    Tunable::construct(
        PROMISE_THEN_RESOLVE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseThen.resolve_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of Promise.resolve rather than Promise.reject when no promise variable is visible"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_THEN_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_max_statements() {
    Tunable::construct(
        PROMISE_THEN_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseThen.max_statements".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the fulfillment callback before its return".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_THEN_THEN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_then_then_chance() {
    Tunable::construct(
        PROMISE_THEN_THEN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseThen.then_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of .then rather than .finally".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_promise_then(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let p = CodeGen::variable(cg, JsType::Promise);
    let promise: *mut Expression = if !p.is_null() {
        p as *mut Expression
    } else {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Promise".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::chance(r, Tunable::call(PROMISE_THEN_RESOLVE_CHANCE.p())) {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"resolve".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reject".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    }
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    };
    let p = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    GenContext::declare(nested, p, JsType::Unknown, false);
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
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
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
    );
    rt::local!(args, VectorExpressionPtrAllocator);
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStringViewAllocator::construct_from_initializer_list(
            t_3.p(),
            InitializerListStringView {
                __begin: {
                    t_2 = [p];
                    &raw const t_2
                } as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1,
            },
        );
        VectorExpressionPtrAllocator::construct_from_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[arrow(
                    t,
                    t_3.live(),
                    {
                        *t_4.p() = VectorStatementPtrAllocator::new_move(body);
                        t_4.live()
                    },
                    false,
                ) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1,
            },
        );
    }
    let _args = rt::guard(args);
    if Random::coin(r) {
        let e = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            VectorStringViewAllocator::construct_from_initializer_list(
                t_3.p(),
                InitializerListStringView {
                    __begin: {
                        t_2 = [e];
                        &raw const t_2
                    } as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            VectorExpressionPtrAllocator::push_back_move_move(
                args,
                arrow_expr(t, t_3.live(), id(t, e) as *mut Expression, false) as *mut Expression,
            );
        }
    }
    let call = call_method(
        t,
        promise,
        if Random::chance(r, Tunable::call(PROMISE_THEN_THEN_CHANCE.p())) {
            basic_string_view::<i8, CharTraitsI8> { __data: c"then".as_ptr(), __size: 4, _of: std::marker::PhantomData }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"finally".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            }
        },
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
    ) as *mut Expression;
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Promise,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(out, CodeGen::stmt(cg, call));
    }
    true
}

pub unsafe fn gen_string_ops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let s = CodeGen::value(cg, JsType::String, 1);
    let v: *mut Expression = match Random::index(r, 6) {
        0 => binary(t, BinaryOp::Add, s, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression,
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                s,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"repeat".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::integer(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        2 => index(t, s, CodeGen::integer(cg)) as *mut Expression,
        3 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[c"InternalizeString".as_ptr(), c"FlattenString".as_ptr()] as *const [*const i8; 2]
                            as *const *const i8,
                        __size: 2,
                    },
                )),
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [s];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        4 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                s,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"charCodeAt".as_ptr(),
                            c"codePointAt".as_ptr(),
                            c"at".as_ptr(),
                            c"slice".as_ptr(),
                            c"indexOf".as_ptr(),
                            c"split".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size: 6,
                    },
                )),
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        _ => {
            let target_str: *mut Expression = if Random::coin(r) {
                s
            } else {
                str_(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"áḅc̄".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression
            };
            {
                let mut t_2 = rt::room!([*const i8; 4]);
                let mut t_3 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    target_str,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"normalize".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [c"NFC".as_ptr(), c"NFD".as_ptr(), c"NFKC".as_ptr(), c"NFKD".as_ptr()];
                                    t_3 = [str_(
                                        t,
                                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<
                                            *const i8,
                                        >(
                                            r,
                                            initializer_list::<*const i8> {
                                                __begin: &raw const t_2 as *const *const i8,
                                                __size: 4,
                                            },
                                        )),
                                    ) as *mut Expression];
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
    };
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub static INTL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_max_calls() {
    Tunable::construct(
        INTL_OPS_MAX_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IntlOps.max_calls".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most method calls on the Intl object after its construction".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static INTL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_intl_ops_guard_chance() {
    Tunable::construct(
        INTL_OPS_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IntlOps.guard_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a call is wrapped in try/catch (values from the program can make it throw)"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

/// One Intl service: a constructor, consistent options and its methods. The
/// locales and options are valid, so that ICU's locale and formatting code
/// runs instead of the argument checks.
pub unsafe fn gen_intl_ops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let mut str_ = GenIntlOpsClosure { t: &raw mut t };
    let locale = GenIntlOpsClosure_4 { str_: &raw mut str_, r, t: &raw mut t };
    let option = GenIntlOpsClosure_6 { t: &raw mut t, str_: &raw mut str_, r };
    let mut number = GenIntlOpsClosure_2 { r, cg };
    let string = GenIntlOpsClosure_3 { r, cg };
    let date = GenIntlOpsClosure_7 { t: &raw mut t, r, number: &raw mut number };
    rt::scoped!(VectorNodePtrAllocator, props = VectorNodePtrAllocator::new());
    rt::scoped!(VectorStringViewPairAllocatorI32, methods = VectorStringViewPairAllocatorI32::new()); // name, kind of argument
    let ctor: basic_string_view<i8, CharTraitsI8>;
    match Random::index(r, 10) {
        0 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"NumberFormat".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            };
            let style = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[c"decimal".as_ptr(), c"percent".as_ptr(), c"currency".as_ptr(), c"unit".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size: 4,
                },
            );
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut props,
                prop(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"style".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    GenIntlOpsClosure::call(&raw const str_, basic_string_view::<i8, CharTraitsI8>::from_s(style)),
                ) as *mut Node,
            );
            if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(style),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"currency".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"currency".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"EUR".as_ptr(), c"JPY".as_ptr(), c"USD".as_ptr(), c"BHD".as_ptr(), c"CHF".as_ptr()]
                            as *const [*const i8; 5] as *const *const i8,
                        __size: 5,
                    },
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"currencyDisplay".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"symbol".as_ptr(), c"code".as_ptr(), c"name".as_ptr(), c"narrowSymbol".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size: 4,
                    },
                );
            }
            if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(style),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unit".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"unit".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"kilometer-per-hour".as_ptr(),
                            c"liter".as_ptr(),
                            c"byte".as_ptr(),
                            c"percent".as_ptr(),
                            c"celsius".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size: 5,
                    },
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"unitDisplay".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"short".as_ptr(), c"long".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                );
            }
            if Random::coin(r) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"notation".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"standard".as_ptr(),
                            c"scientific".as_ptr(),
                            c"engineering".as_ptr(),
                            c"compact".as_ptr(),
                        ] as *const [*const i8; 4] as *const *const i8,
                        __size: 4,
                    },
                );
            }
            if Random::coin(r) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"signDisplay".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"auto".as_ptr(),
                            c"always".as_ptr(),
                            c"exceptZero".as_ptr(),
                            c"negative".as_ptr(),
                            c"never".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size: 5,
                    },
                );
            }
            if Random::coin(r) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"roundingMode".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"ceil".as_ptr(),
                            c"floor".as_ptr(),
                            c"halfEven".as_ptr(),
                            c"halfExpand".as_ptr(),
                            c"trunc".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size: 5,
                    },
                );
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut props,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"maximumFractionDigits".as_ptr(),
                            __size: 21,
                            _of: std::marker::PhantomData,
                        },
                        num(t, Random::index(r, 6) as f64) as *mut Expression,
                    ) as *mut Node,
                );
            }
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"format\0"), NUMBER_ARG),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<14>(
                            rt::literal(b"formatToParts\0"),
                            NUMBER_ARG,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<12>(
                            rt::literal(b"formatRange\0"),
                            TWO_NUMBERS,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 4]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 4,
                },
            );
        }
        1 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"DateTimeFormat".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            };
            if Random::coin(r) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"dateStyle".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"full".as_ptr(), c"long".as_ptr(), c"medium".as_ptr(), c"short".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size: 4,
                    },
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"timeStyle".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"full".as_ptr(), c"long".as_ptr(), c"medium".as_ptr(), c"short".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size: 4,
                    },
                );
            } else {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"weekday".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"hour".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"numeric".as_ptr(), c"2-digit".as_ptr()] as *const [*const i8; 2]
                            as *const *const i8,
                        __size: 2,
                    },
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"era".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                );
                if Random::coin(r) {
                    VectorNodePtrAllocator::push_back_move_move(
                        &raw mut props,
                        prop(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"fractionalSecondDigits".as_ptr(),
                                __size: 22,
                                _of: std::marker::PhantomData,
                            },
                            num(t, 1usize.wrapping_add(Random::index(r, 3)) as f64) as *mut Expression,
                        ) as *mut Node,
                    );
                }
            }
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"timeZone".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[
                        c"UTC".as_ptr(),
                        c"Asia/Kolkata".as_ptr(),
                        c"America/New_York".as_ptr(),
                        c"Europe/Berlin".as_ptr(),
                        c"Pacific/Chatham".as_ptr(),
                    ] as *const [*const i8; 5] as *const *const i8,
                    __size: 5,
                },
            );
            if Random::coin(r) {
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"calendar".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"gregory".as_ptr(),
                            c"islamic".as_ptr(),
                            c"hebrew".as_ptr(),
                            c"japanese".as_ptr(),
                            c"chinese".as_ptr(),
                            c"ethiopic".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size: 6,
                    },
                );
            }
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"format\0"), DATE_ARG),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<14>(
                            rt::literal(b"formatToParts\0"),
                            DATE_ARG,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<12>(
                            rt::literal(b"formatRange\0"),
                            TWO_DATES,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<19>(
                            rt::literal(b"formatRangeToParts\0"),
                            TWO_DATES,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 5]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 5,
                },
            );
        }
        2 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Collator".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sensitivity".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"base".as_ptr(), c"accent".as_ptr(), c"case".as_ptr(), c"variant".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size: 4,
                },
            );
            if Random::coin(r) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut props,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"numeric".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        bool_(t, Random::coin(r)) as *mut Expression,
                    ) as *mut Node,
                );
                GenIntlOpsClosure_6::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"caseFirst".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin: &[c"upper".as_ptr(), c"lower".as_ptr(), c"false".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                );
            }
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"usage".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"sort".as_ptr(), c"search".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size: 2,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<8>(
                            rt::literal(b"compare\0"),
                            TWO_STRINGS,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 2]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 2,
                },
            );
        }
        3 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"PluralRules".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"type".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"cardinal".as_ptr(), c"ordinal".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size: 2,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"select\0"), NUMBER_ARG),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<12>(
                            rt::literal(b"selectRange\0"),
                            TWO_NUMBERS,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 3]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 3,
                },
            );
        }
        4 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"RelativeTimeFormat".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"numeric".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"always".as_ptr(), c"auto".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size: 2,
                },
            );
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"style".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size: 3,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"format\0"), UNIT),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<14>(
                            rt::literal(b"formatToParts\0"),
                            UNIT,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 3]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 3,
                },
            );
        }
        5 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"ListFormat".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"type".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"conjunction".as_ptr(), c"disjunction".as_ptr(), c"unit".as_ptr()]
                        as *const [*const i8; 3] as *const *const i8,
                    __size: 3,
                },
            );
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"style".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size: 3,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"format\0"), STRING_LIST),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<14>(
                            rt::literal(b"formatToParts\0"),
                            STRING_LIST,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 3]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 3,
                },
            );
        }
        6 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"DisplayNames".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"type".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[
                        c"region".as_ptr(),
                        c"language".as_ptr(),
                        c"script".as_ptr(),
                        c"currency".as_ptr(),
                        c"calendar".as_ptr(),
                        c"dateTimeField".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size: 6,
                },
            );
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"fallback".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"code".as_ptr(), c"none".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size: 2,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<3>(rt::literal(b"of\0"), STRING_ARG),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 2]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 2,
                },
            );
        }
        7 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Segmenter".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"granularity".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"grapheme".as_ptr(), c"word".as_ptr(), c"sentence".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size: 3,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<8>(rt::literal(b"segment\0"), STRING_ARG),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 2]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 2,
                },
            );
        }
        8 => {
            ctor = basic_string_view::<i8, CharTraitsI8> {
                __data: c"DurationFormat".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            };
            GenIntlOpsClosure_6::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"style".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr(), c"digital".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size: 4,
                },
            );
            VectorStringViewPairAllocatorI32::assign_initializer_list_string_view(
                &raw mut methods,
                initializer_list::<PairStringViewBasicStringViewConstI32> {
                    __begin: &[
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<7>(rt::literal(b"format\0"), NONE),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<14>(
                            rt::literal(b"formatToParts\0"),
                            NONE,
                        ),
                        PairStringViewBasicStringViewConstI32::with_u1_i8_2::<16>(
                            rt::literal(b"resolvedOptions\0"),
                            NONE,
                        ),
                    ] as *const [PairStringViewBasicStringViewConstI32; 3]
                        as *const PairStringViewBasicStringViewConstI32,
                    __size: 3,
                },
            );
        }
        _ => {
            // Primitive methods that take locales and options.
            let v: *mut Expression = match Random::index(r, 4) {
                0 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        GenIntlOpsClosure_2::call(&raw const number),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"toLocaleString".as_ptr(),
                            __size: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [GenIntlOpsClosure_4::call(&raw const locale)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                }
                1 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        GenIntlOpsClosure_7::call(&raw const date),
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[c"toLocaleDateString".as_ptr(), c"toLocaleTimeString".as_ptr()]
                                    as *const [*const i8; 2]
                                    as *const *const i8,
                                __size: 2,
                            },
                        )),
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [GenIntlOpsClosure_4::call(&raw const locale)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                }
                2 => {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        GenIntlOpsClosure_3::call(&raw const string),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"localeCompare".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [
                                            GenIntlOpsClosure_3::call(&raw const string),
                                            GenIntlOpsClosure_4::call(&raw const locale),
                                        ];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                }
                _ => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        GenIntlOpsClosure_3::call(&raw const string),
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[c"toLocaleUpperCase".as_ptr(), c"toLocaleLowerCase".as_ptr()]
                                    as *const [*const i8; 2]
                                    as *const *const i8,
                                __size: 2,
                            },
                        )),
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [GenIntlOpsClosure_4::call(&raw const locale)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                }
            };
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                v,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"loc".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(INTL_OPS_GUARD_CHANCE.p()),
            );
            return true;
        }
    }
    // const f = new Intl.X(locales, {...});
    let construct: *mut Expression = {
        rt::temp!(t_2, VectorNodePtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        make(
            t,
            member(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Intl".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                ctor,
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_3 = [
                                GenIntlOpsClosure_4::call(&raw const locale),
                                object(t, {
                                    *t_2.p() = VectorNodePtrAllocator::new_move(&raw mut props);
                                    t_2.live()
                                }) as *mut Expression,
                            ];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size: 2,
                    },
                );
                t_4.live()
            },
        ) as *mut Expression
    };
    let decl = CodeGen::declare(
        cg,
        construct,
        JsType::Object,
        basic_string_view::<i8, CharTraitsI8> { __data: c"intl".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    push(out, decl);
    let name = (*Node::cast::<Identifier>(
        (**VectorVariableDeclarator::index(
            &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    let calls: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(INTL_OPS_MAX_CALLS.p()) as usize) as i32);
    for _ in 0..calls {
        let method = VectorStringViewPairAllocatorI32::index(
            &raw mut methods,
            Random::index(r, VectorStringViewPairAllocatorI32::size(&raw const methods)),
        ) as *const PairStringViewBasicStringViewConstI32;
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        match (*method).second as GenIntlOpsEnum {
            NUMBER_ARG => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[if Random::chance(r, 0.2) {
                            CodeGen::bigint(cg)
                        } else {
                            GenIntlOpsClosure_2::call(&raw const number)
                        }] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size: 1,
                    },
                );
            }
            STRING_ARG => {
                let mut t_2 = rt::room!([*const i8; 7]);
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[if Random::chance(r, 0.5) {
                            t_2 = [
                                c"US".as_ptr(),
                                c"de".as_ptr(),
                                c"Latn".as_ptr(),
                                c"EUR".as_ptr(),
                                c"gregory".as_ptr(),
                                c"era".as_ptr(),
                                c"áb😀c d.".as_ptr(),
                            ];
                            GenIntlOpsClosure::call(
                                &raw const str_,
                                basic_string_view::<i8, CharTraitsI8>::from_s(
                                    Random::pick_initializer_list::<*const i8>(
                                        r,
                                        initializer_list::<*const i8> {
                                            __begin: &raw const t_2 as *const *const i8,
                                            __size: 7,
                                        },
                                    ),
                                ),
                            )
                        } else {
                            GenIntlOpsClosure_3::call(&raw const string)
                        }] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size: 1,
                    },
                );
            }
            DATE_ARG => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[GenIntlOpsClosure_7::call(&raw const date)] as *const [*mut Expression; 1]
                            as *const *mut Expression,
                        __size: 1,
                    },
                );
            }
            TWO_NUMBERS => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[
                            GenIntlOpsClosure_2::call(&raw const number),
                            GenIntlOpsClosure_2::call(&raw const number),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size: 2,
                    },
                );
            }
            TWO_DATES => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[
                            GenIntlOpsClosure_7::call(&raw const date),
                            GenIntlOpsClosure_7::call(&raw const date),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size: 2,
                    },
                );
            }
            TWO_STRINGS => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[
                            GenIntlOpsClosure_3::call(&raw const string),
                            GenIntlOpsClosure_3::call(&raw const string),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size: 2,
                    },
                );
            }
            STRING_LIST => {
                let mut t_2 = rt::room!([*mut Expression; 3]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[array(t, {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [
                                            GenIntlOpsClosure_3::call(&raw const string),
                                            GenIntlOpsClosure_3::call(&raw const string),
                                            GenIntlOpsClosure::call(
                                                &raw const str_,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"x".as_ptr(),
                                                    __size: 1,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ),
                                        ];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 3,
                                },
                            );
                            t_3.live()
                        }) as *mut Expression] as *const [*mut Expression; 1]
                            as *const *mut Expression,
                        __size: 1,
                    },
                );
            }
            UNIT => {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[
                            GenIntlOpsClosure_2::call(&raw const number),
                            GenIntlOpsClosure::call(
                                &raw const str_,
                                basic_string_view::<i8, CharTraitsI8>::from_s(
                                    Random::pick_initializer_list::<*const i8>(
                                        r,
                                        initializer_list::<*const i8> {
                                            __begin: &[
                                                c"second".as_ptr(),
                                                c"minutes".as_ptr(),
                                                c"day".as_ptr(),
                                                c"quarter".as_ptr(),
                                                c"years".as_ptr(),
                                            ]
                                                as *const [*const i8; 5]
                                                as *const *const i8,
                                            __size: 5,
                                        },
                                    ),
                                ),
                            ),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size: 2,
                    },
                );
            }
            _ => {
                if eq(
                    ctor,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DurationFormat".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                ) && !eq(
                    (*method).first,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"resolvedOptions".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    {
                        let mut t_2 = rt::room!([*mut Node; 2]);
                        rt::temp!(t_3, VectorNodePtrAllocator);
                        VectorExpressionPtrAllocator::assign_initializer_list(
                            &raw mut args,
                            initializer_list::<*mut Expression> {
                                __begin: &[object(t, {
                                    VectorNodePtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Node> {
                                            __begin: {
                                                t_2 = [
                                                    prop(
                                                        t,
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"hours".as_ptr(),
                                                            __size: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        num(t, Random::index(r, 30) as f64) as *mut Expression,
                                                    ) as *mut Node,
                                                    prop(
                                                        t,
                                                        basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"minutes".as_ptr(),
                                                            __size: 7,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        GenIntlOpsClosure_2::call(&raw const number),
                                                    ) as *mut Node,
                                                ];
                                                &raw const t_2
                                            } as *const *mut Node,
                                            __size: 2,
                                        },
                                    );
                                    t_3.live()
                                }) as *mut Expression]
                                    as *const [*mut Expression; 1]
                                    as *const *mut Expression,
                                __size: 1,
                            },
                        );
                    }
                }
            }
        }
        let mut call = call_method(
            t,
            id(t, name) as *mut Expression,
            (*method).first,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
        ) as *mut Expression;
        if eq(
            (*method).first,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"segment".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) && Random::coin(r)
        {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call = array(t, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [spread(t, call) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression;
            } // iterate the segments
        }
        CodeGen::declare_maybe_guarded(
            cg,
            out,
            call,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            Tunable::call(INTL_OPS_GUARD_CHANCE.p()),
        );
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure {
    pub t: *mut *mut Tree,
}

impl GenIntlOpsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, s: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
        str_(*(*this).t, s) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_4 {
    pub str_: *mut GenIntlOpsClosure,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
}

impl GenIntlOpsClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let pick = GenIntlOpsClosure_5 { str_: (*this).str_, r: (*this).r };
        match Random::index((*this).r, 5) {
            0 => undefined(*(*this).t) as *mut Expression,
            1 => {
                let mut t = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                array(*(*this).t, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [
                                    GenIntlOpsClosure_5::call(&raw const pick),
                                    GenIntlOpsClosure_5::call(&raw const pick),
                                ];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }) as *mut Expression
            }
            _ => GenIntlOpsClosure_5::call(&raw const pick),
        }
    }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_5 {
    pub str_: *mut GenIntlOpsClosure,
    pub r: *mut Random,
}

impl GenIntlOpsClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        GenIntlOpsClosure::call(
            (*this).str_,
            basic_string_view::<i8, CharTraitsI8>::from_s(
                *(GEN_INTL_OPS_LOCALES.p() as *const *const i8)
                    .add(Random::index((*this).r, size_of::<[*const i8; 22]>() / size_of::<*const i8>())),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_6 {
    pub t: *mut *mut Tree,
    pub str_: *mut GenIntlOpsClosure,
    pub r: *mut Random,
}

impl GenIntlOpsClosure_6 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        props: *mut VectorNodePtrAllocator,
        key: basic_string_view<i8, CharTraitsI8>,
        values: initializer_list<*const i8>,
    ) {
        VectorNodePtrAllocator::push_back_move_move(
            props,
            prop(
                *(*this).t,
                key,
                GenIntlOpsClosure::call(
                    (*this).str_,
                    basic_string_view::<i8, CharTraitsI8>::from_s(
                        *values.begin().add(Random::index((*this).r, values.size())),
                    ),
                ),
            ) as *mut Node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_2 {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl GenIntlOpsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if Random::coin((*this).r) {
            CodeGen::value((*this).cg, JsType::Number, 1)
        } else {
            CodeGen::number((*this).cg)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_3 {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl GenIntlOpsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if Random::coin((*this).r) {
            CodeGen::value((*this).cg, JsType::String, 1)
        } else {
            CodeGen::string((*this).cg)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOpsClosure_7 {
    pub t: *mut *mut Tree,
    pub r: *mut Random,
    pub number: *mut GenIntlOpsClosure_2,
}

impl GenIntlOpsClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let mut t = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        make(
            *(*this).t,
            id(
                *(*this).t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Date".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t = [if Random::coin((*this).r) {
                                GenIntlOpsClosure_2::call((*this).number)
                            } else {
                                num(*(*this).t, 1.7e12 + Random::range((*this).r, 0, 1000000) as f64) as *mut Expression
                            }];
                            &raw const t
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_2.live()
            },
        ) as *mut Expression
    }
}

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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TypedArrayOps.max_args".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments passed to a typed array method".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_typed_array_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut ta = CodeGen::variable(cg, JsType::TypedArray);
    if ta.is_null() {
        let ctor = CodeGen::construct(cg, JsType::TypedArray);
        if ctor.is_null() {
            return false;
        }
        let decl = CodeGen::declare(
            cg,
            ctor,
            JsType::TypedArray,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ta".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        );
        push(out, decl);
        ta = id(
            t,
            (*Node::cast::<Identifier>(
                (**VectorVariableDeclarator::index(
                    &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let a = id(t, (*ta).name);
    rt::object!(
        all_kinds = VectorStrAllocator::construct_from_initializer_list(initializer_list::<*const i8> {
            __begin: &[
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
            ] as *const [*const i8; 11] as *const *const i8,
            __size: 11
        })
    );
    if !Environment::global(
        CodeGen::env(cg),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float16Array".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    )
    .is_null()
    {
        VectorStrAllocator::push_back_move_move(all_kinds, c"Float16Array".as_ptr());
    }
    let random_kind = *Random::pick_ref::<*const i8>(r, all_kinds);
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        2 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::stmt(
                    cg,
                    native(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ArrayBufferDetach".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [member(
                                            t,
                                            a as *mut Expression,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"buffer".as_ptr(),
                                                __size: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression];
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
        3 => {
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[c"fill".as_ptr(), c"map".as_ptr(), c"sort".as_ptr()] as *const [*const i8; 3]
                                    as *const *const i8,
                                __size: 3,
                            },
                        )),
                        {
                            CodeGen::arguments_i32(t_3.p(), cg, 0, Tunable::as_int(TYPED_ARRAY_OPS_MAX_ARGS.p()));
                            t_3.live()
                        },
                    ) as *mut Expression,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        4 => {
            // original new from buffer, modified to use all kinds
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        make(t, id(t, basic_string_view::<i8, CharTraitsI8>::from_s(random_kind)) as *mut Expression, {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [member(
                                            t,
                                            a as *mut Expression,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"buffer".as_ptr(),
                                                __size: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        }) as *mut Expression,
                        JsType::TypedArray,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ta".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
        }
        5 => {
            // set with another typed array or plain array
            let source: *mut Expression = if Random::coin(r) {
                CodeGen::value(cg, JsType::Array, 1)
            } else {
                CodeGen::value(cg, JsType::TypedArray, 1)
            };
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"set".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [source];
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
        6 => {
            // constructors from another typed array, from, of, subarray, slice across
            // element kinds
            let op = Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[
                        c"from".as_ptr(),
                        c"of".as_ptr(),
                        c"subarray".as_ptr(),
                        c"slice".as_ptr(),
                        c"constructor".as_ptr(),
                    ] as *const [*const i8; 5] as *const *const i8,
                    __size: 5,
                },
            );
            if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(op),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            make(
                                t,
                                id(t, basic_string_view::<i8, CharTraitsI8>::from_s(random_kind)) as *mut Expression,
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [a as *mut Expression];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                            JsType::TypedArray,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ta".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            } else if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(op),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"from".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(op),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"of".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ) {
                let arg: *mut Expression = if eq(
                    basic_string_view::<i8, CharTraitsI8>::from_s(op),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    a as *mut Expression
                } else {
                    spread(t, a as *mut Expression) as *mut Expression
                };
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                id(t, basic_string_view::<i8, CharTraitsI8>::from_s(random_kind)) as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8>::from_s(op),
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [arg];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                            JsType::TypedArray,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"ta".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            } else {
                // subarray, slice
                {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(t, a as *mut Expression, basic_string_view::<i8, CharTraitsI8>::from_s(op), {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [CodeGen::integer(cg), CodeGen::integer(cg)];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size: 2,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression,
                            JsType::Unknown,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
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
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[
                                    c"length".as_ptr(),
                                    c"byteLength".as_ptr(),
                                    c"byteOffset".as_ptr(),
                                    c"buffer".as_ptr(),
                                ] as *const [*const i8; 4] as *const *const i8,
                                __size: 4,
                            },
                        )),
                    ) as *mut Expression,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.FrozenArrayOps.max_args".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments passed to a frozen array method".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_frozen_array_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let arr = CodeGen::array_literal(cg, 1);
    let sealed_or_frozen: *mut Expression = {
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
            if Random::coin(r) {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"freeze".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"seal".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                }
            },
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [arr];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            },
        ) as *mut Expression
    };
    let decl = CodeGen::declare(
        cg,
        sealed_or_frozen,
        JsType::Array,
        basic_string_view::<i8, CharTraitsI8> { __data: c"farr".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    push(out, decl);
    let a = id(
        t,
        (*Node::cast::<Identifier>(
            (**VectorVariableDeclarator::index(
                &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    match Random::index(r, 3) {
        0 => {
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[c"includes".as_ptr(), c"indexOf".as_ptr()] as *const [*const i8; 2]
                                    as *const *const i8,
                                __size: 2,
                            },
                        )),
                        {
                            CodeGen::arguments_i32(t_3.p(), cg, 1, 2);
                            t_3.live()
                        },
                    ) as *mut Expression,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        1 => {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    call_method(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"concat".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        {
                            CodeGen::arguments_i32(t_2.p(), cg, 1, Tunable::as_int(FROZEN_ARRAY_OPS_MAX_ARGS.p()));
                            t_2.live()
                        },
                    ) as *mut Expression,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        _ => {
            let obj: *mut Expression = {
                let mut t_2 = rt::room!([*mut Node; 3]);
                rt::temp!(t_3, VectorNodePtrAllocator);
                VectorNodePtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Node> {
                        __begin: {
                            t_2 = [
                                prop_expression(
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
                                            __data: c"isConcatSpreadable".as_ptr(),
                                            __size: 18,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    bool_(t, Random::coin(r)) as *mut Expression,
                                    true,
                                ) as *mut Node,
                                prop(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"length".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    CodeGen::integer(cg),
                                ) as *mut Node,
                                prop(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"0".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                    CodeGen::value(cg, JsType::Unknown, 1),
                                ) as *mut Node,
                            ];
                            &raw const t_2
                        } as *const *mut Node,
                        __size: 3,
                    },
                );
                object(t, t_3.live()) as *mut Expression
            };
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        call_method(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"concat".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [obj];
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
                    ),
                );
            }
        }
    }
    true
}

pub static TEMPORAL_OPS_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_max_calls() {
    Tunable::construct(
        TEMPORAL_OPS_MAX_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TemporalOps.max_calls".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most method calls on the Temporal object after its construction".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TEMPORAL_OPS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_temporal_ops_guard_chance() {
    Tunable::construct(
        TEMPORAL_OPS_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TemporalOps.guard_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a call is wrapped in try/catch (values from the program can make it throw)"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_temporal_ops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let create_temporal = GenTemporalOpsClosure { t: &raw mut t, r };
    let mut ctors: [*const i8; 6] = [
        c"PlainDate".as_ptr(),
        c"PlainTime".as_ptr(),
        c"PlainDateTime".as_ptr(),
        c"ZonedDateTime".as_ptr(),
        c"Instant".as_ptr(),
        c"Duration".as_ptr(),
    ];
    let ctor =
        *(&raw mut ctors as *mut *const i8).add(Random::index(r, size_of::<[*const i8; 6]>() / size_of::<*const i8>()));
    let construct = GenTemporalOpsClosure::call(&raw const create_temporal, ctor);
    let decl = CodeGen::declare(
        cg,
        construct,
        JsType::Object,
        basic_string_view::<i8, CharTraitsI8> { __data: c"temp".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    push(out, decl);
    let a = id(
        t,
        (*Node::cast::<Identifier>(
            (**VectorVariableDeclarator::index(
                &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    let calls: i32 = 1i32.wrapping_add(Random::index(r, Tunable::as_int(TEMPORAL_OPS_MAX_CALLS.p()) as usize) as i32);
    for _ in 0..calls {
        rt::object!(
            all_methods = VectorStrAllocator::construct_from_initializer_list(initializer_list::<*const i8> {
                __begin: &[
                    c"add".as_ptr(),
                    c"subtract".as_ptr(),
                    c"with".as_ptr(),
                    c"round".as_ptr(),
                    c"compare".as_ptr(),
                    c"toString".as_ptr()
                ] as *const [*const i8; 6] as *const *const i8,
                __size: 6
            })
        );
        if !eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Duration".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorStrAllocator::push_back_move_move(all_methods, c"since".as_ptr());
            VectorStrAllocator::push_back_move_move(all_methods, c"until".as_ptr());
        }
        let method = *Random::pick_ref::<*const i8>(r, all_methods);
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"compare".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[a as *mut Expression, GenTemporalOpsClosure::call(&raw const create_temporal, ctor)]
                        as *const [*mut Expression; 2] as *const *mut Expression,
                    __size: 2,
                },
            );
            let call = call_method(
                t,
                member(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Temporal".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Number,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toString".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            if Random::coin(r) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"fractionalSecondDigits".as_ptr(),
                                                    __size: 22,
                                                    _of: std::marker::PhantomData,
                                                },
                                                str_(
                                                    t,
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"auto".as_ptr(),
                                                        __size: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            }
            let call = call_method(
                t,
                a as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::String,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"with".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainDate".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainDateTime".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ) || eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ZonedDateTime".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"year".as_ptr(),
                                                    __size: 4,
                                                    _of: std::marker::PhantomData,
                                                },
                                                num(t, 2024.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            } else if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainTime".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"hour".as_ptr(),
                                                    __size: 4,
                                                    _of: std::marker::PhantomData,
                                                },
                                                num(t, 12.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            } else if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Duration".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"hours".as_ptr(),
                                                    __size: 5,
                                                    _of: std::marker::PhantomData,
                                                },
                                                num(t, 5.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            } else {
                VectorExpressionPtrAllocator::assign_initializer_list(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin: &[a as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size: 1,
                    },
                );
            }
            let call = call_method(
                t,
                a as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> { __data: c"add".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"subtract".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[GenTemporalOpsClosure::call(&raw const create_temporal, c"Duration".as_ptr())]
                        as *const [*mut Expression; 1] as *const *mut Expression,
                    __size: 1,
                },
            );
            let call = call_method(
                t,
                a as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"since".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) || eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"until".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[GenTemporalOpsClosure::call(&raw const create_temporal, ctor)]
                        as *const [*mut Expression; 1] as *const *mut Expression,
                    __size: 1,
                },
            );
            let call = call_method(
                t,
                a as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        } else {
            // round
            if eq(
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainDate".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"smallestUnit".as_ptr(),
                                                    __size: 12,
                                                    _of: std::marker::PhantomData,
                                                },
                                                str_(
                                                    t,
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"day".as_ptr(),
                                                        __size: 3,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            } else {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_2 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"smallestUnit".as_ptr(),
                                                    __size: 12,
                                                    _of: std::marker::PhantomData,
                                                },
                                                str_(
                                                    t,
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"second".as_ptr(),
                                                        __size: 6,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
            }
            let call = call_method(
                t,
                a as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"r".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(TEMPORAL_OPS_GUARD_CHANCE.p()),
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenTemporalOpsClosure {
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenTemporalOpsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ctor: *const i8) -> *mut Expression {
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"PlainDate".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[
                        num(*(*this).t, 2023.0) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 1, 13) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 1, 29) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 3] as *const *mut Expression,
                    __size: 3,
                },
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"PlainTime".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[
                        num(*(*this).t, Random::range((*this).r, 0, 24) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 0, 60) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 0, 60) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 3] as *const *mut Expression,
                    __size: 3,
                },
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"PlainDateTime".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[
                        num(*(*this).t, 2023.0) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 1, 13) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 1, 29) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 0, 24) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 4] as *const *mut Expression,
                    __size: 4,
                },
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ZonedDateTime".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[
                        bigint(
                            *(*this).t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"123456789".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        str_(
                            *(*this).t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"UTC".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                    ] as *const [*mut Expression; 2] as *const *mut Expression,
                    __size: 2,
                },
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Instant".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[bigint(
                        *(*this).t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"123456789".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression] as *const [*mut Expression; 1]
                        as *const *mut Expression,
                    __size: 1,
                },
            );
        } else if eq(
            basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Duration".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::assign_initializer_list(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin: &[
                        num(*(*this).t, Random::range((*this).r, 0, 11) as f64) as *mut Expression,
                        num(*(*this).t, Random::range((*this).r, 0, 11) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 2] as *const *mut Expression,
                    __size: 2,
                },
            );
        }
        make(
            *(*this).t,
            member(
                *(*this).t,
                id(
                    *(*this).t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Temporal".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s(ctor),
            ) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
        ) as *mut Expression
    }
}

pub static MAP_SET_OPS_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_map_set_ops_max_ops() {
    Tunable::construct(
        MAP_SET_OPS_MAX_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.MapSetOps.max_ops".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most set/get/has/delete operations on the map or set".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_map_set_ops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let map = Random::coin(r);
    let mut m = CodeGen::variable(cg, if map { JsType::Map } else { JsType::Set });
    if m.is_null() {
        let decl = CodeGen::declare(
            cg,
            make(
                t,
                id(
                    t,
                    if map {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Map".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Set".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        }
                    },
                ) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
            if map { JsType::Map } else { JsType::Set },
            if map {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"map".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"set".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                }
            },
        );
        push(out, decl);
        m = id(
            t,
            (*Node::cast::<Identifier>(
                (**VectorVariableDeclarator::index(
                    &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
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
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"set".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [
                                                    CodeGen::value(cg, JsType::Unknown, 1),
                                                    CodeGen::value(cg, JsType::Unknown, 1),
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 2,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"get".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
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
                        ),
                    );
                }
                2 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"delete".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"has".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                            JsType::Boolean,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"b".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
        } else {
            match Random::index(r, 3) {
                0 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"delete".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    push(
                        out,
                        CodeGen::declare(
                            cg,
                            call_method(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"has".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                            JsType::Boolean,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"b".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
        }
    }
    true
}

pub unsafe fn gen_arguments_use(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let v: *mut Expression = match Random::index(r, 3) {
        0 => member(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"length".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        1 => index(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"arguments".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            CodeGen::integer(cg),
        ) as *mut Expression,
        _ => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [spread(
                            t,
                            id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"arguments".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                        ) as *mut Expression];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            array(t, t_3.live()) as *mut Expression
        }
    };
    push(
        out,
        CodeGen::declare(
            cg,
            v,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

pub unsafe fn gen_this_use(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::coin(r) {
        push(
            out,
            CodeGen::declare(
                cg,
                CodeGen::property(cg, this_(t) as *mut Expression),
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        let mut name = CodeGen::property_name(cg);
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"__proto__".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"x".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            };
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Eval.explicit_strict_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to explicitly prepend 'use strict' to the eval snippet".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_eval(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // Indirect and direct eval of small snippets.
    rt::object!(
        snippets = VectorStrAllocator::construct_from_initializer_list(initializer_list::<*const i8> {
            __begin: &[
                c"1+1".as_ptr(),
                c"this".as_ptr(),
                c"typeof x".as_ptr(),
                c"[]".as_ptr(),
                c"({})".as_ptr(),
                c"new Array(3)".as_ptr(),
                c"undefined".as_ptr()
            ] as *const [*const i8; 7] as *const *const i8,
            __size: 7
        })
    );
    if !(*ctx).syntax.strict {
        VectorStrAllocator::push_back_move_move(snippets, c"var a=1; a;".as_ptr());
        VectorStrAllocator::push_back_move_move(snippets, c"function f(){return 2;} f();".as_ptr());
    }
    let snippet = *Random::pick_ref::<*const i8>(r, snippets);
    let mut callee = id(
        t,
        basic_string_view::<i8, CharTraitsI8> { __data: c"eval".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) as *mut Expression;
    if Random::coin(r) {
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [num(t, 0.0) as *mut Expression, callee];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 2,
                },
            );
            callee = seq(t, t_3.live()) as *mut Expression;
        } // indirect
    }
    let mut arg = str_(t, basic_string_view::<i8, CharTraitsI8>::from_s(snippet)) as *mut Expression;
    let mut use_strict = Random::chance(r, Tunable::call(EVAL_EXPLICIT_STRICT_CHANCE.p()));
    // if we added sloppy mode snippets, make sure we don't accidentally
    // strict-ify them
    if eq(
        basic_string_view::<i8, CharTraitsI8>::from_s(snippet),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"var a=1; a;".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        basic_string_view::<i8, CharTraitsI8>::from_s(snippet),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"function f(){return 2;} f();".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    ) {
        use_strict = false;
    }
    if use_strict {
        arg = binary(
            t,
            BinaryOp::Add,
            str_(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"'use strict'; ".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            arg,
        ) as *mut Expression;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::declare(
                cg,
                call(t, callee, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [arg];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

pub static CLOSURE_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_statements() {
    Tunable::construct(
        CLOSURE_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Closure.max_statements".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the arrow body before the update of the captured variable".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLOSURE_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_closure_max_calls() {
    Tunable::construct(
        CLOSURE_MAX_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Closure.max_calls".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most calls of the closure after it is declared".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_closure(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    // let v = 0; const f = () => v++; f(); f();
    let decl = CodeGen::declare(
        cg,
        CodeGen::value(cg, JsType::Number, 1),
        JsType::Number,
        basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    push(out, decl);
    let captured = (*Node::cast::<Identifier>(
        (**VectorVariableDeclarator::index(
            &raw mut (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    (*Node::cast::<VariableDeclaration>(decl as *mut Node)).declaration_kind = VariableKind::Let;
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, captured) {
            (*v).is_constant = false;
        }
    }
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(CLOSURE_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::push_back_move_move(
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
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, id(t, captured) as *mut Expression) as *mut Statement,
    );
    let fdecl = CodeGen::declare(
        cg,
        arrow(
            t,
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            false,
        ) as *mut Expression,
        JsType::Function,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    push(out, fdecl);
    let f = (*Node::cast::<Identifier>(
        (**VectorVariableDeclarator::index(
            &raw mut (*Node::cast::<VariableDeclaration>(fdecl as *mut Node)).declarations,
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
                call(t, id(t, f) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                    as *mut Expression,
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Recursion.unbounded_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the recursion has no depth guard and ends in a caught stack overflow".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RECURSION_MAX_DEPTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_max_depth() {
    Tunable::construct(
        RECURSION_MAX_DEPTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Recursion.max_depth".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        5e03,
        1.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest depth guard of a bounded recursion".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RECURSION_CONSTRUCTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_constructor_chance() {
    Tunable::construct(
        RECURSION_CONSTRUCTOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Recursion.constructor_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that the recursive function is a constructor recursing through new this.constructor()"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RECURSION_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_recursion_max_statements() {
    Tunable::construct(
        RECURSION_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Recursion.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements executed at every level of the recursion".as_ptr(),
            __size: 66,
            _of: std::marker::PhantomData,
        },
    );
}

/// A function that calls itself under try/catch, until a depth guard or until
/// the stack overflows (the range_error is then caught at every level on the
/// way out). Whatever the body does at each level is interrupted at some
/// depth and resumed while unwinding: literals, property definitions and map
/// transitions left half-done there are a classic source of stale state.
pub unsafe fn gen_recursion(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"rec".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    );
    let depth = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"d".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let unbounded = Random::chance(r, Tunable::call(RECURSION_UNBOUNDED_CHANCE.p()));
    let as_ctor = Random::chance(r, Tunable::call(RECURSION_CONSTRUCTOR_CHANCE.p()));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    GenContext::declare(nested, depth, JsType::Number, false);
    let mut inner = CodeGen::new(nested);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if as_ctor {
        // if (!new.target) return new rec(d);
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                if_(
                    t,
                    unary(t, UnaryOp::Not, new_target(t) as *mut Expression) as *mut Expression,
                    block(t, {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_4 = [return_(
                                        t,
                                        make(t, id(t, name) as *mut Expression, {
                                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                t_2.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin: {
                                                        t_3 = [id(t, depth) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size: 1,
                                                },
                                            );
                                            t_2.live()
                                        }) as *mut Expression,
                                    ) as *mut Statement];
                                    &raw const t_4
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    }) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
        }
    }
    rt::object!(
        VectorStatementPtrAllocator,
        level_ = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(RECURSION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::insert_with_last(
        &raw mut body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(&raw mut body)),
        VectorStatementPtrAllocator::begin(level_),
        VectorStatementPtrAllocator::end(level_),
    );
    // The recursive call: through the name, or through this.constructor for
    // constructors (which also exercises the prototype chain lookup).
    let callee: *mut Expression = if as_ctor && Random::coin(r) {
        member(
            t,
            this_(t) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression
    } else {
        id(t, name) as *mut Expression
    };
    let next =
        binary(t, BinaryOp::Add, id(t, depth) as *mut Expression, num(t, 1.0) as *mut Expression) as *mut Expression;
    let call: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, VectorExpressionPtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        if as_ctor {
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [next];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            make(t, callee, t_5.live()) as *mut Expression
        } else {
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_3 = [next];
                        &raw const t_3
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            ast_builder::call(t, callee, t_4.live()) as *mut Expression
        }
    };
    let guarded: *mut Statement = {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [expr_stmt(t, call) as *mut Statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        try_(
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
        ) as *mut Statement
    };
    if unbounded {
        VectorStatementPtrAllocator::push_back(&raw mut body, guarded);
    } else {
        let limit = Random::range(r, 1, Tunable::as_int(RECURSION_MAX_DEPTH.p()) as isize) as f64;
        VectorStatementPtrAllocator::push_back_move_move(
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
        rt::object!(VectorStatementPtrAllocator, after = CodeGen::body(&raw mut inner, nested, 1));
        VectorStatementPtrAllocator::insert_with_last(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(&raw mut body)),
            VectorStatementPtrAllocator::begin(after),
            VectorStatementPtrAllocator::end(after),
        );
    }
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStringViewAllocator::construct_from_initializer_list(
            t_3.p(),
            InitializerListStringView {
                __begin: {
                    t_2 = [depth];
                    &raw const t_2
                } as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1,
            },
        );
        push(
            out,
            function_decl(
                t,
                name,
                t_3.live(),
                {
                    *t_4.p() = VectorStatementPtrAllocator::new_move(&raw mut body);
                    t_4.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, name, if as_ctor { JsType::Class } else { JsType::Function }, false);
    // Start it. The top-level call is guarded too: the overflow may happen
    // before the first level installed its handler.
    let start: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        let mut t_4 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, VectorExpressionPtrAllocator);
        if as_ctor {
            make(t, id(t, name) as *mut Expression, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [num(t, 0.0) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            }) as *mut Expression
        } else {
            ast_builder::call(t, id(t, name) as *mut Expression, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_4 = [num(t, 0.0) as *mut Expression];
                            &raw const t_4
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_5.live()
            }) as *mut Expression
        }
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [expr_stmt(t, start) as *mut Statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        push(
            out,
            try_(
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
            ) as *mut Statement,
        );
    }
    true
}

pub static WRAPPER_CHAIN_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_max_length() {
    Tunable::construct(
        WRAPPER_CHAIN_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WrapperChain.max_length".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        5e04,
        1.0,
        1e06,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"longest chain built (the length is drawn from a heavy-tailed list capped here)".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static WRAPPER_CHAIN_OPTIMIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrapper_chain_optimize_chance() {
    Tunable::construct(
        WRAPPER_CHAIN_OPTIMIZE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WrapperChain.optimize_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the consumer of the chain is a function that gets JIT-optimized".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

/// A value wrapped around itself N times in a loop (a bound function bound
/// again, an object whose prototype is the previous one, an array or object
/// nested in a new one, a proxy around a proxy, a string appended to), then
/// consumed by an operation that walks the whole chain. Anything that recurses
/// over such a chain (instanceof, call reduction in the optimizing compilers,
/// prototype walks, JSON, string flattening) meets its depth limits here.
pub unsafe fn gen_wrapper_chain(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let w = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"w".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let i = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let kind = GenWrapperChainKind::kind(Random::index(r, 6) as u32);
    let seed: *mut Expression;
    let wrap: *mut Expression;
    match kind {
        GenWrapperChainKind::Bind => {
            seed = CodeGen::callable(cg);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                wrap = call_method(
                    t,
                    id(t, w) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bind".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        if Random::coin(r) {
                            *t_3.p() = VectorExpressionPtrAllocator::new();
                        } else {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                        }
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
        GenWrapperChainKind::Proto => {
            seed = CodeGen::object_like(cg);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                wrap = call_method(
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
                        __data: c"create".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, w) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
        GenWrapperChainKind::Array => {
            seed = CodeGen::array_literal(cg, 1);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [id(t, w) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                wrap = array(t, t_3.live()) as *mut Expression;
            }
        }
        GenWrapperChainKind::Object => {
            let key = CodeGen::property_name(cg);
            seed = CodeGen::object_literal(cg, 1);
            {
                let mut t_2 = rt::room!([*mut Node; 1]);
                rt::temp!(t_3, VectorNodePtrAllocator);
                VectorNodePtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Node> {
                        __begin: {
                            t_2 = [if is_identifier_name(key) {
                                prop(t, key, id(t, w) as *mut Expression)
                            } else {
                                prop_expression(
                                    t,
                                    str_(t, key) as *mut Expression,
                                    id(t, w) as *mut Expression,
                                    /* computed= */ true,
                                )
                            } as *mut Node];
                            &raw const t_2
                        } as *const *mut Node,
                        __size: 1,
                    },
                );
                wrap = object(t, t_3.live()) as *mut Expression;
            }
        }
        GenWrapperChainKind::Proxy => {
            seed = CodeGen::object_like(cg);
            {
                rt::temp!(t_2, VectorNodePtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                wrap = make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Proxy".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_3 = [
                                        id(t, w) as *mut Expression,
                                        object(t, {
                                            *t_2.p() = VectorNodePtrAllocator::new();
                                            t_2.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression;
            }
        }
        GenWrapperChainKind::String => {
            seed = CodeGen::string(cg);
            wrap = binary(t, BinaryOp::Add, id(t, w) as *mut Expression, CodeGen::string(cg)) as *mut Expression;
        }
    }
    let length = *min::<f64>(
        (GEN_WRAPPER_CHAIN_LENGTHS.p() as *const f64).add(Random::index(r, size_of::<[f64; 8]>() / size_of::<f64>())),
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
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        push(
            out,
            counted_loop(
                t,
                i,
                num(t, length) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [expr_stmt(
                                    t,
                                    assign(t, id(t, w) as *mut Expression, wrap, AssignOp::Assign) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    // A consumer that has to walk the chain.
    let use_: *mut Expression = match kind {
        GenWrapperChainKind::Bind => match Random::index(r, 3) {
            0 => binary(t, BinaryOp::Instanceof, CodeGen::value(cg, JsType::Object, 1), id(t, w) as *mut Expression)
                as *mut Expression,
            1 => call(t, id(t, w) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
            _ => make(t, id(t, w) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
        },
        GenWrapperChainKind::Proto | GenWrapperChainKind::Proxy => match Random::index(r, 3) {
            0 => CodeGen::property(cg, id(t, w) as *mut Expression),
            1 => binary(
                t,
                BinaryOp::In,
                str_(t, CodeGen::property_name(cg)) as *mut Expression,
                id(t, w) as *mut Expression,
            ) as *mut Expression,
            _ => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"JSON".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stringify".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, w) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        },
        GenWrapperChainKind::Array | GenWrapperChainKind::Object => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            if Random::coin(r) {
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"JSON".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stringify".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, w) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            } else {
                call(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"String".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_4 = [id(t, w) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression
            }
        }
        GenWrapperChainKind::String => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            if Random::coin(r) {
                call_method(
                    t,
                    id(t, w) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"indexOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [CodeGen::string(cg)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            } else {
                member(
                    t,
                    id(t, w) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"length".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression
            }
        }
    };
    let guarded_use: *mut Statement = {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [expr_stmt(t, use_) as *mut Statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        try_(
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
        ) as *mut Statement
    };
    if !Random::chance(r, Tunable::call(WRAPPER_CHAIN_OPTIMIZE_CHANCE.p())) {
        push(out, guarded_use);
        return true;
    }
    // The consumer inside a function the optimizing compiler gets to see
    // (the chain is a constant to it).
    let f = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_2, VectorStringViewAllocator);
        let mut t_3 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        *t_2.p() = VectorStringViewAllocator::new();
        push(
            out,
            function_decl(
                t,
                f,
                t_2.live(),
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_3 = [guarded_use];
                                &raw const t_3
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_4.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, f, JsType::Function, false);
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
                                    t_2 = [id(t, f) as *mut Expression];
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
    push(
        out,
        CodeGen::stmt(
            cg,
            call(t, id(t, f) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
        ),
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
                                    t_2 = [id(t, f) as *mut Expression];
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
    push(
        out,
        CodeGen::stmt(
            cg,
            call(t, id(t, f) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
        ),
    );
    true
}

impl GenWrapperChainKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn kind(number: u32) -> Self {
        if !matches!(number, 0..=5) {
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
    Tunable::construct(MANY_PROPERTIES_MAX_COUNT.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ManyProperties.max_count".as_ptr(), __size: 35, _of: std::marker::PhantomData }, 2e03, 1.0, 1e05, basic_string_view::<i8, CharTraitsI8> { __data: c"most properties added (counts are drawn around V8's limits: 1020 descriptors, 1024 fast properties, the dictionary-mode and large-object thresholds)".as_ptr(), __size: 148, _of: std::marker::PhantomData });
}

/// A loop that gives an object N distinct property names, with N drawn around
/// the points where V8 changes representation (1020 descriptors, 1024 fast
/// properties, dictionary mode beyond, literal boilerplates with ever new
/// names). The name is built from the loop counter, so every iteration brings
/// a name the object has not seen.
pub unsafe fn gen_many_properties(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let o = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"obj".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    );
    let i = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let count = *min::<f64>(
        (GEN_MANY_PROPERTIES_COUNTS.p() as *const f64).add(Random::index(r, size_of::<[f64; 13]>() / size_of::<f64>())),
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
            {
                let mut t_3 = rt::room!([*mut Node; 4]);
                rt::temp!(t_2, VectorNodePtrAllocator);
                let mut t_4 = rt::room!([*mut Expression; 3]);
                rt::temp!(t_5, VectorExpressionPtrAllocator);
                expr_stmt(
                    t,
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
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_4 = [
                                            id(t, o) as *mut Expression,
                                            name,
                                            object(t, {
                                                VectorNodePtrAllocator::construct_from_initializer_list(
                                                    t_2.p(),
                                                    initializer_list::<*mut Node> {
                                                        __begin: {
                                                            t_3 = [
                                                                prop(
                                                                    t,
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"value".as_ptr(),
                                                                        __size: 5,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    value,
                                                                )
                                                                    as *mut Node,
                                                                prop(
                                                                    t,
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"configurable".as_ptr(),
                                                                        __size: 12,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    bool_(t, Random::coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                                prop(
                                                                    t,
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"enumerable".as_ptr(),
                                                                        __size: 10,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    bool_(t, Random::coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                                prop(
                                                                    t,
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"writable".as_ptr(),
                                                                        __size: 8,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    bool_(t, Random::coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                            ];
                                                            &raw const t_3
                                                        }
                                                            as *const *mut Node,
                                                        __size: 4,
                                                    },
                                                );
                                                t_2.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 3,
                                },
                            );
                            t_5.live()
                        },
                    ) as *mut Expression,
                ) as *mut Statement
            }
        }
        _ => {
            // eval("({" + ("p" + i) + ": 1})"): a literal with a name the parser has
            // never seen
            let text = binary(
                t,
                BinaryOp::Add,
                binary(
                    t,
                    BinaryOp::Add,
                    str_(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"({".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    name,
                ) as *mut Expression,
                str_(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c": 1})".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
            ) as *mut Expression;
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, VectorExpressionPtrAllocator);
                expr_stmt(
                    t,
                    assign(
                        t,
                        id(t, o) as *mut Expression,
                        call(
                            t,
                            id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"eval".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            {
                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_2 = [text];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                t_5.live()
                            },
                        ) as *mut Expression,
                        AssignOp::Assign,
                    ) as *mut Expression,
                ) as *mut Statement
            }
        }
    };
    push(out, let_(t, o, CodeGen::object_like(cg)) as *mut Statement);
    GenContext::declare(ctx, o, JsType::Object, false);
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        push(
            out,
            counted_loop(
                t,
                i,
                num(t, count) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [step];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    // Then use the result: a new literal (fresh boilerplate next to the full
    // caches), a property count or a key walk.
    match Random::index(r, 3) {
        0 => {
            push(
                out,
                CodeGen::declare(
                    cg,
                    CodeGen::object_literal(cg, 1),
                    JsType::Object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"obj".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            push(
                out,
                CodeGen::declare(
                    cg,
                    member(
                        t,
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
                                __data: c"keys".as_ptr(),
                                __size: 4,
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"length".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    JsType::Number,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ReturnOverride.max_members".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most fields and methods the derived class installs on the receiver".as_ptr(),
            __size: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RETURN_OVERRIDE_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_private_chance() {
    Tunable::construct(
        RETURN_OVERRIDE_PRIVATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ReturnOverride.private_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a member is a private (#name) field or method rather than a public field"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RETURN_OVERRIDE_MAX_RECEIVERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_max_receivers() {
    Tunable::construct(
        RETURN_OVERRIDE_MAX_RECEIVERS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ReturnOverride.max_receivers".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most receivers the class is applied to".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RETURN_OVERRIDE_REPEAT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_repeat() {
    Tunable::construct(
        RETURN_OVERRIDE_REPEAT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ReturnOverride.repeat".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2e01,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterations of the loop that applies the class and its accessors to the receivers".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RETURN_OVERRIDE_DISCOVERED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_return_override_discovered_chance() {
    Tunable::construct(RETURN_OVERRIDE_DISCOVERED_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ReturnOverride.discovered_chance".as_ptr(), __size: 43, _of: std::marker::PhantomData }, 0.35, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a receiver is an object produced by the target's own API (DiscoveredValue) rather than one of the generic kinds".as_ptr(), __size: 128, _of: std::marker::PhantomData });
}

/// A derived class whose base constructor returns its argument, so that the
/// derived class's fields and private members are installed on that argument
/// (a function, an array, a proxy, an API object, ...). Static methods give
/// the program access to the private members afterwards.
pub unsafe fn gen_return_override(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let base = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"B".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let mut cls = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"D".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let arg = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(
        base_body = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[return_(t, id(t, arg) as *mut Expression) as *mut Statement] as *const [*mut Statement; 1]
                as *const *mut Statement,
            __size: 1
        })
    );
    let base_ctor: *mut MethodDefinition = {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_4, VectorStringViewAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        class_method(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_4.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [arg];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_3.p() = VectorStatementPtrAllocator::new_move(base_body);
                    t_3.live()
                },
                false,
                false,
            ),
            MethodKind::Constructor,
            false,
        )
    };
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_4, VectorNodePtrAllocator);
        push(
            out,
            class_decl(t, base, std::ptr::null_mut::<Expression>(), {
                VectorNodePtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Node> {
                        __begin: {
                            t_2 = [base_ctor as *mut Node];
                            &raw const t_2
                        } as *const *mut Node,
                        __size: 1,
                    },
                );
                t_4.live()
            }) as *mut Statement,
        );
    }
    GenContext::declare(ctx, base, JsType::Class, false);
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    (*nested).syntax.strict = true;
    (*nested).syntax.in_method = true;
    let mut inner = CodeGen::new(nested);
    // A field initializer has no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let mut field_cg = CodeGen::new(field_ctx);
    rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
    rt::scoped!(VectorGenReturnOverrideAccessor, accessors = VectorGenReturnOverrideAccessor::new());
    let param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let vparam = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let n: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(RETURN_OVERRIDE_MAX_MEMBERS.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..n {
        let pname = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        if !Random::chance(r, Tunable::call(RETURN_OVERRIDE_PRIVATE_CHANCE.p())) {
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_field(t, pname, CodeGen::value(&raw mut field_cg, JsType::Unknown, 1), false) as *mut Node,
            );
            continue;
        }
        if Random::chance(r, 0.25) {
            // #m() { return v; }  static call(o) { return o.#m(); }
            rt::object!(
                mbody =
                    VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                        __begin: &[return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement]
                            as *const [*mut Statement; 1] as *const *mut Statement,
                        __size: 1
                    })
            );
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_method_expression(
                    t,
                    private_id(t, pname) as *mut Expression,
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(mbody)).0,
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    false,
                ) as *mut Node,
            );
            let call = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"call".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            rt::object!(
                cbody =
                    VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                        __begin: &[return_(
                            t,
                            ast_builder::call(
                                t,
                                private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression,
                                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0
                            ) as *mut Expression
                        ) as *mut Statement] as *const [*mut Statement; 1]
                            as *const *mut Statement,
                        __size: 1
                    })
            );
            {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                rt::temp!(t_3, VectorStringViewAllocator);
                rt::temp!(t_4, VectorStatementPtrAllocator);
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut members,
                    class_method(
                        t,
                        call,
                        function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorStringViewAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    InitializerListStringView {
                                        __begin: {
                                            t_2 = [param];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, CharTraitsI8>,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            {
                                *t_4.p() = VectorStatementPtrAllocator::new_move(cbody);
                                t_4.live()
                            },
                            false,
                            false,
                        ),
                        MethodKind::Method,
                        true,
                    ) as *mut Node,
                );
            }
            VectorGenReturnOverrideAccessor::push_back_move_move_2(
                &raw mut accessors,
                &mut GenReturnOverrideAccessor { name: call, arity: 1 },
            );
            continue;
        }
        // #p = v;  static get(o) { return o.#p; }  static set(o, v) { o.#p = v; }
        VectorNodePtrAllocator::push_back_move_move(
            &raw mut members,
            class_field_expression(
                t,
                private_id(t, pname) as *mut Expression,
                CodeGen::value(&raw mut field_cg, JsType::Unknown, 1),
                false,
            ) as *mut Node,
        );
        let get = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        rt::object!(
            gbody = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                __begin: &[return_(t, private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression)
                    as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
                __size: 1
            })
        );
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_method(
                    t,
                    get,
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [param];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorStatementPtrAllocator::new_move(gbody);
                            t_4.live()
                        },
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    true,
                ) as *mut Node,
            );
        }
        VectorGenReturnOverrideAccessor::push_back_move_move_2(
            &raw mut accessors,
            &mut GenReturnOverrideAccessor { name: get, arity: 1 },
        );
        let set = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        rt::object!(
            sbody = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                __begin: &[expr_stmt(
                    t,
                    assign(
                        t,
                        private_member(t, id(t, param) as *mut Expression, pname) as *mut Expression,
                        id(t, vparam) as *mut Expression,
                        AssignOp::Assign
                    ) as *mut Expression
                ) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
                __size: 1
            })
        );
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_3, VectorStringViewAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_method(
                    t,
                    set,
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [param, vparam];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 2,
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorStatementPtrAllocator::new_move(sbody);
                            t_4.live()
                        },
                        false,
                        false,
                    ),
                    MethodKind::Method,
                    true,
                ) as *mut Node,
            );
        }
        VectorGenReturnOverrideAccessor::push_back_move_move_2(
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
            &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, cls, JsType::Class, false);
    rt::scoped!(VectorGenReturnOverrideReceiver, receivers = VectorGenReturnOverrideReceiver::new());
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
                rt::temp!(t_2, VectorNodePtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                receiver = make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Proxy".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_3 = [
                                        CodeGen::object_like(cg),
                                        object(t, {
                                            *t_2.p() = VectorNodePtrAllocator::new();
                                            t_2.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression;
            }
            3 => {
                receiver = CodeGen::construct(cg, JsType::Unknown);
            }
            4 => {
                receiver = id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"globalThis".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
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
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, VectorNodePtrAllocator);
                    let mut t_4 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_5, VectorExpressionPtrAllocator);
                    receiver = call_method(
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
                            __data: c"assign".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_4 = [
                                            CodeGen::callable(cg),
                                            object(t, {
                                                VectorNodePtrAllocator::construct_from_initializer_list(
                                                    t_3.p(),
                                                    initializer_list::<*mut Node> {
                                                        __begin: {
                                                            t_2 = [prop(
                                                                t,
                                                                *VectorStringViewAllocator::index_const(
                                                                    Environment::property_names((*ctx).env),
                                                                    Random::index(r, 12),
                                                                ),
                                                                CodeGen::value(cg, JsType::Unknown, 1),
                                                            )
                                                                as *mut Node];
                                                            &raw const t_2
                                                        }
                                                            as *const *mut Node,
                                                        __size: 1,
                                                    },
                                                );
                                                t_3.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 2,
                                },
                            );
                            t_5.live()
                        },
                    ) as *mut Expression;
                }
            }
            7 => {
                // A function made by the Function constructor, sloppy or strict:
                // new Function("'use strict'") has a map of its own.
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    receiver = make(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Function".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [str_(
                                            t,
                                            if Random::coin(r) {
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"'use strict'".as_ptr(),
                                                    __size: 12,
                                                    _of: std::marker::PhantomData,
                                                }
                                            } else {
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: rt::EMPTY.as_ptr(),
                                                    __size: 0,
                                                    _of: std::marker::PhantomData,
                                                }
                                            },
                                        ) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression;
                }
            }
            8 => {
                // The same, constructed with a foreign new.target (a visible
                // class, or a builtin): its prototype is taken from there, so
                // the function gets a map of yet another shape.
                let mut new_target = CodeGen::variable(cg, JsType::Class) as *mut Expression;
                if new_target.is_null() {
                    new_target = id(
                        t,
                        basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin: &[
                                    c"Object".as_ptr(),
                                    c"Array".as_ptr(),
                                    c"Proxy".as_ptr(),
                                    c"Map".as_ptr(),
                                    c"Error".as_ptr(),
                                    c"Promise".as_ptr(),
                                ] as *const [*const i8; 6] as *const *const i8,
                                __size: 6,
                            },
                        )),
                    ) as *mut Expression;
                }
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    let mut t_4 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_5, VectorExpressionPtrAllocator);
                    receiver = call_method(
                        t,
                        id(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Reflect".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"construct".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_4 = [
                                            id(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Function".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ) as *mut Expression,
                                            array(t, {
                                                VectorExpressionPtrAllocator::construct_from_initializer_list(
                                                    t_3.p(),
                                                    initializer_list::<*mut Expression> {
                                                        __begin: {
                                                            t_2 = [str_(
                                                                t,
                                                                if Random::coin(r) {
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: c"'use strict'".as_ptr(),
                                                                        __size: 12,
                                                                        _of: std::marker::PhantomData,
                                                                    }
                                                                } else {
                                                                    basic_string_view::<i8, CharTraitsI8> {
                                                                        __data: rt::EMPTY.as_ptr(),
                                                                        __size: 0,
                                                                        _of: std::marker::PhantomData,
                                                                    }
                                                                },
                                                            )
                                                                as *mut Expression];
                                                            &raw const t_2
                                                        }
                                                            as *const *mut Expression,
                                                        __size: 1,
                                                    },
                                                );
                                                t_3.live()
                                            }) as *mut Expression,
                                            new_target,
                                        ];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size: 3,
                                },
                            );
                            t_5.live()
                        },
                    ) as *mut Expression;
                }
            }
            _ => {
                receiver = CodeGen::object_like(cg);
            }
        }
        if !receiver.is_null() {
            VectorGenReturnOverrideReceiver::push_back_move_move(
                &raw mut receivers,
                GenReturnOverrideReceiver { value: receiver, source },
            );
        }
    }
    // for (let i = 0; i < repeat; i++) { try { new D(r); D.get(r); D.set(r, v); }
    // catch (e) {} ... }
    rt::scoped!(VectorStatementPtrAllocator, loop_body = VectorStatementPtrAllocator::new());
    let mut guarded = GenReturnOverrideClosure { t: &raw mut t, ctx };
    let accessor_calls = GenReturnOverrideClosure_2 {
        accessors: &raw mut accessors,
        t: &raw mut t,
        cg,
        guarded: &raw mut guarded,
        cls: &raw mut cls,
    };
    for receiver in rt::each(
        VectorGenReturnOverrideReceiver::begin(&raw mut receivers).__i,
        VectorGenReturnOverrideReceiver::end(&raw mut receivers).__i,
    ) {
        let rv = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut loop_body,
            let_(t, rv, std::ptr::null_mut::<Expression>()) as *mut Statement,
        );
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut loop_body,
            GenReturnOverrideClosure::call(
                &raw const guarded,
                assign(t, id(t, rv) as *mut Expression, (*receiver).value, AssignOp::Assign) as *mut Expression,
            ) as *mut Statement,
        );
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                GenReturnOverrideClosure::call(
                    &raw const guarded,
                    make(t, id(t, cls) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, rv) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression,
                ) as *mut Statement,
            );
        }
        GenReturnOverrideClosure_2::call(&raw const accessor_calls, rv, &raw mut loop_body);
        // Hand the object to the embedder in between (an API that changes
        // its state, say) and read the members back afterwards; twice, so
        // that a state can be left and entered again.
        let rounds = Random::index(r, 3) as i32;
        for _ in 0..rounds {
            let embedder = discovered_call_on(ctx, cg, id(t, rv) as *mut Expression, (*receiver).source);
            if embedder.is_null() {
                break;
            }
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                GenReturnOverrideClosure::call(&raw const guarded, embedder) as *mut Statement,
            );
            GenReturnOverrideClosure_2::call(&raw const accessor_calls, rv, &raw mut loop_body);
        }
    }
    let i = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let repeat = Random::range(r, 1, Tunable::as_int(RETURN_OVERRIDE_REPEAT.p()) as isize) as f64;
    push(
        out,
        counted_loop(
            t,
            i,
            num(t, repeat) as *mut Expression,
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut loop_body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideAccessor {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub arity: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideReceiver {
    pub value: *mut Expression,
    /// the API it came from, if any
    pub source: *const DiscoveredApi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideClosure {
    pub t: *mut *mut Tree,
    pub ctx: *mut GenContext,
}

impl GenReturnOverrideClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: *mut Expression) -> *mut TryStatement {
        let mut t = rt::room!([*mut Statement; 1]);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        try_(
            *(*this).t,
            {
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t = [expr_stmt(*(*this).t, e) as *mut Statement];
                            &raw const t
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                t_2.live()
            },
            Builder::fresh_name(
                (*(*this).ctx).builder,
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
            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverrideClosure_2 {
    pub accessors: *mut VectorGenReturnOverrideAccessor,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub guarded: *mut GenReturnOverrideClosure,
    pub cls: *mut basic_string_view<i8, CharTraitsI8>,
}

impl GenReturnOverrideClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        rv: basic_string_view<i8, CharTraitsI8>,
        steps: *mut VectorStatementPtrAllocator,
    ) {
        for a in rt::each(
            VectorGenReturnOverrideAccessor::begin((*this).accessors).__i,
            VectorGenReturnOverrideAccessor::end((*this).accessors).__i,
        ) {
            rt::object!(
                args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<
                    *mut Expression,
                > {
                    __begin: &[id(*(*this).t, rv) as *mut Expression] as *const [*mut Expression; 1]
                        as *const *mut Expression,
                    __size: 1
                })
            );
            if (*a).arity > 1 {
                VectorExpressionPtrAllocator::push_back_move_move(args, CodeGen::value((*this).cg, JsType::Unknown, 1));
            }
            VectorStatementPtrAllocator::push_back_move_move(
                steps,
                GenReturnOverrideClosure::call(
                    (*this).guarded,
                    call_method(
                        *(*this).t,
                        id(*(*this).t, *(*this).cls) as *mut Expression,
                        (*a).name,
                        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
        }
    }
}

// --- General Code Patterns
// ------------------------------------------------------

pub static ARROW_STORE_GC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_gc_chance() {
    Tunable::construct(
        ARROW_STORE_GC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ArrowStore.gc_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to do GC".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ARROW_STORE_ARGUMENTS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_arrow_store_arguments_chance() {
    Tunable::construct(
        ARROW_STORE_ARGUMENTS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ArrowStore.arguments_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to reference arguments".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_arrow_store(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    rt::object!(f_ctx = GenContext::nested(ctx, true, false, false, false));
    let mut f_cg = CodeGen::new(f_ctx);
    rt::scoped!(VectorStatementPtrAllocator, f_body = VectorStatementPtrAllocator::new());
    let num_locals = Random::range(r, 1, 4) as i32;
    VectorStatementPtrAllocator::reserve(&raw mut f_body, num_locals as usize);
    for _ in 0..num_locals {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut f_body,
            CodeGen::declare(
                &raw mut f_cg,
                CodeGen::value(&raw mut f_cg, JsType::Unknown, 0),
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    let arrow_body = CodeGen::expression(&raw mut f_cg, 2);
    let arrow: *mut Expression = {
        rt::temp!(t_2, VectorStringViewAllocator);
        let mut t_3 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        *t_2.p() = VectorStringViewAllocator::new();
        ast_builder::arrow(
            t,
            t_2.live(),
            {
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_3 = [return_(t, arrow_body) as *mut Statement];
                            &raw const t_3
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                t_4.live()
            },
            false,
        ) as *mut Expression
    };
    let arrow_name = Builder::fresh_name(
        (*f_ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"arrow".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    VectorStatementPtrAllocator::push_back_move_move(&raw mut f_body, let_(t, arrow_name, arrow) as *mut Statement);
    let result_name = Builder::fresh_name(
        (*f_ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"res".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    );
    let mut call_arrow =
        call(t, id(t, arrow_name) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
            as *mut Expression;
    if Random::chance(r, 0.5) {
        let wrap_name = Builder::fresh_name(
            (*f_ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"wrap".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        let p = Builder::fresh_name(
            (*f_ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let mut call_stmt = return_(
            t,
            call(t, id(t, p) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                as *mut Expression,
        ) as *mut Statement;
        if Random::chance(r, 0.5) {
            {
                let mut t_2 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_4, VectorStatementPtrAllocator);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_2 = [call_stmt];
                            &raw const t_2
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                call_stmt = try_(
                    t,
                    t_4.live(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"e".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t_3.p() = VectorStatementPtrAllocator::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                ) as *mut Statement;
            }
        }
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            VectorStringViewAllocator::construct_from_initializer_list(
                t_3.p(),
                InitializerListStringView {
                    __begin: {
                        t_2 = [p];
                        &raw const t_2
                    } as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut f_body,
                function_decl(
                    t,
                    wrap_name,
                    t_3.live(),
                    {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_4 = [call_stmt];
                                    &raw const t_4
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                    false,
                    false,
                ) as *mut Statement,
            );
        }
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_arrow = call(t, id(t, wrap_name) as *mut Expression, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [id(t, arrow_name) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            }) as *mut Expression;
        }
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut f_body,
        let_(t, result_name, call_arrow) as *mut Statement,
    );
    GenContext::declare(f_ctx, result_name, JsType::Unknown, false);
    let num_ops = Random::range(r, 1, 4) as i32;
    for _ in 0..num_ops {
        if Random::chance(r, 0.3) {
            VectorStatementPtrAllocator::push_back_move_move(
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
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut f_body,
                CodeGen::stmt(
                    &raw mut f_cg,
                    assign(t, CodeGen::target(&raw mut f_cg), id(t, result_name) as *mut Expression, AssignOp::Assign)
                        as *mut Expression,
                ),
            );
        } else {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut f_body,
                CodeGen::stmt(
                    &raw mut f_cg,
                    CodeGen::call_with_arguments(&raw mut f_cg, id(t, result_name) as *mut Expression, 2)
                        as *mut Expression,
                ),
            );
        }
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut f_body,
        return_(t, CodeGen::value(&raw mut f_cg, JsType::Unknown, 0)) as *mut Statement,
    );
    let f_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    push(
        out,
        function_decl(
            t,
            f_name,
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut f_body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    let call_f = CodeGen::stmt(
        cg,
        call(t, id(t, f_name) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
            as *mut Expression,
    );
    if Random::chance(r, 0.5) {
        push(
            out,
            counted_loop(
                t,
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                num(t, loop_count(r)) as *mut Expression,
                call_f,
            ) as *mut Statement,
        );
    } else {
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
                                        t_2 = [id(t, f_name) as *mut Expression];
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
        push(out, call_f);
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
                                        t_2 = [id(t, f_name) as *mut Expression];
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
        push(out, call_f);
    }
    true
}

pub static DYNAMIC_FUNCTION_STRICT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_strict_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_STRICT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.strict_chance".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to emit strict mode".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DYNAMIC_FUNCTION_REFLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_reflect_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_REFLECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.reflect_construct_chance".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Reflect.construct makes the function".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_new_target_value_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.new_target_value_chance".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Reflect.construct gets a value of the program as new.target rather than Proxy"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DYNAMIC_FUNCTION_NEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_new_chance() {
    Tunable::construct(
        DYNAMIC_FUNCTION_NEW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.new_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of new Function(...) rather than Function(...)".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DYNAMIC_FUNCTION_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_class_chance() {
    Tunable::construct(DYNAMIC_FUNCTION_CLASS_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.DynamicFunctionTransition.class_chance".as_ptr(), __size: 49, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of a derived class whose base constructor returns the function, rather than stores to the function".as_ptr(), __size: 110, _of: std::marker::PhantomData });
}

pub static DYNAMIC_FUNCTION_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_fields() {
    Tunable::construct(
        DYNAMIC_FUNCTION_MAX_FIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.max_fields".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most fields of the derived class".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DYNAMIC_FUNCTION_MAX_STORES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dynamic_function_max_stores() {
    Tunable::construct(
        DYNAMIC_FUNCTION_MAX_STORES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DynamicFunctionTransition.max_stores".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most property stores to the function".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_dynamic_function_transition(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let mut body = CodeGen::string(cg);
    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_STRICT_CHANCE.p())) {
        body = binary(
            t,
            BinaryOp::Add,
            str_(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"'use strict'; ".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            body,
        ) as *mut Expression;
    }
    let func_ctor: *mut Expression = if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_REFLECT_CHANCE.p())) {
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Reflect".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"construct".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_4 = [
                                    id(
                                        t,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Function".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    array(t, {
                                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin: {
                                                    t_3 = [body];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size: 1,
                                            },
                                        );
                                        t_2.live()
                                    }) as *mut Expression,
                                    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_NEW_TARGET_VALUE_CHANCE.p())) {
                                        CodeGen::value(cg, JsType::Unknown, 0)
                                    } else {
                                        id(
                                            t,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"Proxy".as_ptr(),
                                                __size: 5,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression
                                    },
                                ];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size: 3,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
    } else if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_NEW_CHANCE.p())) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            make(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Function".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [body];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
    } else {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Function".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [body];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    };
    let fn_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"dynFn".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    );
    push(out, let_(t, fn_name, func_ctor) as *mut Statement);
    GenContext::declare(ctx, fn_name, JsType::Function, false);
    if Random::chance(r, Tunable::call(DYNAMIC_FUNCTION_CLASS_CHANCE.p())) {
        let base_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Base".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        let o_param = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let base_ctor: *mut FunctionExpression = {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [o_param];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [return_(t, id(t, fn_name) as *mut Expression) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
                false,
                false,
            )
        };
        let base_ctor_method = class_method(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            base_ctor,
            MethodKind::Constructor,
            false,
        ) as *mut Node;
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [base_ctor_method];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            push(out, class_decl(t, base_name, std::ptr::null_mut::<Expression>(), t_3.live()) as *mut Statement);
        }
        let def_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Derived".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        );
        rt::scoped!(VectorNodePtrAllocator, class_members = VectorNodePtrAllocator::new());
        let num_fields = Random::range(r, 0, Tunable::as_int(DYNAMIC_FUNCTION_MAX_FIELDS.p()) as isize) as i32;
        // A field initializer is strict code without `arguments`.
        rt::object!(GenContext, field_ctx = class_field_context(ctx));
        let mut fcg = CodeGen::new(field_ctx);
        for _ in 0..num_fields {
            // A class field named "constructor" is a syntax_error.
            let mut field = CodeGen::property_name(cg);
            if eq(
                field,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ) {
                field = Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"f".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            VectorNodePtrAllocator::push_back_move_move(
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
                &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut class_members)).0,
            ) as *mut Statement,
        );
        let create_derived: *mut Statement = {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            CodeGen::stmt(
                cg,
                make(t, id(t, def_name) as *mut Expression, {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 0)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
            )
        };
        push(
            out,
            counted_loop(
                t,
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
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
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"i".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.CrossContextPrivateStore.loop_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to wrap in a loop".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_cross_context_private_store_access_checked_chance() {
    Tunable::construct(
        CROSS_CONTEXT_PRIVATE_STORE_ACCESS_CHECKED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.CrossContextPrivateStore.access_checked_chance".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to use access-checked receiver".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_cross_context_private_store(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let cls_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"PrivClass".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    );
    rt::scoped!(VectorNodePtrAllocator, members = VectorNodePtrAllocator::new());
    let num_fields = Random::range(r, 1, 4) as i32;
    rt::scoped!(VectorStringViewAllocator, private_names = VectorStringViewAllocator::new());
    // Class bodies are strict, and field initializers have no `arguments`.
    rt::object!(GenContext, field_ctx = class_field_context(ctx));
    let mut fcg = CodeGen::new(field_ctx);
    rt::object!(GenContext, method_ctx = class_method_context(ctx));
    let mut mcg = CodeGen::new(method_ctx);
    for _ in 0..num_fields {
        let p_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStringViewAllocator::push_back(&raw mut private_names, p_name);
        VectorNodePtrAllocator::push_back_move_move(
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
    rt::scoped!(VectorStringViewAllocator, method_names = VectorStringViewAllocator::new());
    for _ in 0..num_methods {
        let m_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"m".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStringViewAllocator::push_back(&raw mut method_names, m_name);
        let obj_param = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let val_param = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let p_name = *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut private_names);
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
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
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_4, VectorStatementPtrAllocator);
                    rt::temp!(t_3, VectorStatementPtrAllocator);
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [assign];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut body,
                        try_(
                            t,
                            t_4.live(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_3.p() = VectorStatementPtrAllocator::new();
                                t_3.live()
                            },
                            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                        ) as *mut Statement,
                    );
                }
            } else {
                VectorStatementPtrAllocator::push_back(&raw mut body, assign);
            }
        } else {
            let ret_ = return_(t, private_member(t, target_obj, p_name) as *mut Expression) as *mut Statement;
            if Random::chance(r, 0.5) {
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_4, VectorStatementPtrAllocator);
                    let mut t_3 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_5, VectorStatementPtrAllocator);
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [ret_];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut body,
                        try_(
                            t,
                            t_4.live(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                            {
                                VectorStatementPtrAllocator::construct_from_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin: {
                                            t_3 = [return_(t, CodeGen::value(&raw mut mcg, JsType::Unknown, 0))
                                                as *mut Statement];
                                            &raw const t_3
                                        } as *const *mut Statement,
                                        __size: 1,
                                    },
                                );
                                t_5.live()
                            },
                            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                        ) as *mut Statement,
                    );
                }
            } else {
                VectorStatementPtrAllocator::push_back(&raw mut body, ret_);
            }
        }
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_3, VectorStringViewAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut members,
                class_method(
                    t,
                    m_name,
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [obj_param, val_param];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 2,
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
                    ),
                    MethodKind::Method,
                    Random::chance(r, 0.5),
                ) as *mut Node,
            );
        }
    }
    let mut base_expr: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::chance(r, 0.5) {
        let base_name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Base".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        let base_o = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let base_ctor: *mut FunctionExpression = {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_3, VectorStringViewAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [base_o];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [if Random::chance(r, 0.5) {
                                    return_(t, id(t, base_o) as *mut Expression)
                                } else {
                                    return_(t, CodeGen::object_literal(&raw mut mcg, 0))
                                } as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
                false,
                false,
            )
        };
        let base_ctor_method = class_method(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
            base_ctor,
            MethodKind::Constructor,
            false,
        ) as *mut Node;
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [base_ctor_method];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            push(out, class_decl(t, base_name, std::ptr::null_mut::<Expression>(), t_3.live()) as *mut Statement);
        }
        base_expr = id(t, base_name) as *mut Expression;
    }
    push(
        out,
        class_decl(t, cls_name, base_expr, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut members)).0)
            as *mut Statement,
    );
    GenContext::declare(ctx, cls_name, JsType::Class, false);
    rt::scoped!(VectorStatementPtrAllocator, loop_body = VectorStatementPtrAllocator::new());
    let rec_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"rec".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    );
    let rec_type = Random::range(r, 0, 8) as i32;
    let mut receiver: *mut Expression;
    if rec_type == 0 {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            receiver = call_method(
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
                    __data: c"createAccessCheckedObject".as_ptr(),
                    __size: 25,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [bool_(t, Random::chance(r, 0.5)) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
    } else if rec_type == 1 {
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            receiver = make(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Proxy".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::object_literal(cg, 0), CodeGen::object_literal(cg, 0)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
    } else if rec_type == 2 {
        receiver = CodeGen::object_like(cg);
        if receiver.is_null() {
            receiver = CodeGen::object_literal(cg, 0);
        }
    } else if rec_type == 3 {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            receiver = make(t, id(t, cls_name) as *mut Expression, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [CodeGen::value(cg, JsType::Unknown, 0)];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            }) as *mut Expression;
        }
    } else if rec_type == 4 {
        receiver = CodeGen::array_literal(cg, 0);
    } else if rec_type == 5 {
        receiver = CodeGen::string(cg);
    } else if rec_type == 6 {
        receiver = CodeGen::number(cg);
    } else {
        receiver = CodeGen::value(cg, JsType::Unknown, 0);
    }
    VectorStatementPtrAllocator::push_back_move_move(&raw mut loop_body, let_(t, rec_name, receiver) as *mut Statement);
    if Random::chance(r, 0.5) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                CodeGen::stmt(
                    cg,
                    make(t, id(t, cls_name) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, rec_name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
    let num_calls = Random::range(r, 1, 4) as i32;
    for _ in 0..num_calls {
        let m = *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut method_names);
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut loop_body,
                CodeGen::stmt(
                    cg,
                    call_method(t, id(t, cls_name) as *mut Expression, m, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, rec_name) as *mut Expression, CodeGen::value(cg, JsType::Unknown, 0)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
    push(
        out,
        counted_loop(
            t,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"i".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            num(t, loop_count(r)) as *mut Expression,
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut loop_body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

/// `{ using x = <disposable, null or undefined>; ... }`: see
/// generators/values_generators.cc.
pub unsafe fn gen_using_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ false)
}

pub unsafe fn gen_await_using_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    gen_using_block(ctx, cg, out, /* is_await= */ true)
}

pub static RAW_THROW_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_condition_chance() {
    Tunable::construct(
        RAW_THROW_CONDITION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RawThrow.condition_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to wrap throw in an if statement".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RAW_THROW_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_raw_throw_runtime_condition_chance() {
    Tunable::construct(
        RAW_THROW_RUNTIME_CONDITION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.RawThrow.runtime_condition_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that the condition of a wrapped throw is a runtime value rather than a boolean literal"
                    .as_ptr(),
            __size: 98,
            _of: std::marker::PhantomData,
        },
    );
}

/// The condition of a wrapped throw is a runtime boolean or its negation, as
/// in Fuzzilli's ConditionalThrowGenerator (CodeGenerators.swift:3123).
pub unsafe fn gen_raw_throw(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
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
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let t = self::t(ctx);
    push(
        out,
        let_(
            t,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"nt".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ),
            new_target(t) as *mut Expression,
        ) as *mut Statement,
    );
    true
}

pub static WORKER_TERMINATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_worker_terminate_chance() {
    Tunable::construct(
        WORKER_TERMINATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.WorkerSpawn.terminate_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"chance to terminate the worker immediately".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn gen_worker_spawn(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let t = self::t(ctx);
    let r = GenContext::rng(ctx);
    let w_name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"w".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let worker_src = str_(
        t,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"onmessage = function(e) { postMessage(e.data); }".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    let worker_opts: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"type".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        str_(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"string".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    };
    {
        let mut t_2 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            let_(
                t,
                w_name,
                make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Worker".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [worker_src, worker_opts];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, w_name, JsType::Unknown, false);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, w_name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"postMessage".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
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
    if Random::chance(r, Tunable::call(WORKER_TERMINATE_CHANCE.p())) {
        push(
            out,
            CodeGen::stmt(
                cg,
                call_method(
                    t,
                    id(t, w_name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"terminate".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"getMessage".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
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
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"terminate".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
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
    pub unsafe fn create_default() -> UniquePtrGeneratorSet {
        rt::scoped!(UniquePtrGeneratorSet, set = make_unique::<Self>(Self::new()));
        let add = GeneratorSetCreateDefaultClosure { set: &raw mut set };
        // Values.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"IntegerDecl".as_ptr(),
            c"let v = <integer>".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_integer_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"FloatDecl".as_ptr(),
            c"let v = <number>".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_float_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"StringDecl".as_ptr(),
            c"let s = <string>".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BooleanDecl".as_ptr(),
            c"let b = <boolean>".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_boolean_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BigIntDecl".as_ptr(),
            c"let n = <bigint>".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_bigint_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"RegExpDecl".as_ptr(),
            c"let re = /.../".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_regexp_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"NullishDecl".as_ptr(),
            c"let v = null | undefined".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_nullish_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"UninitializedDecl".as_ptr(),
            c"let v; with a number type guess, maybe if (c) v = n".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_uninitialized_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"SymbolDecl".as_ptr(),
            c"let sym = Symbol(...)".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_symbol_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ArrayDecl".as_ptr(),
            c"let arr = [...]".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_array_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ObjectDecl".as_ptr(),
            c"let obj = {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_object_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ConstructDecl".as_ptr(),
            c"let o = new Builtin(...)".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TypedArrayDecl".as_ptr(),
            c"let ta = new XArray(...)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ComputedDecl".as_ptr(),
            c"let v = <expression>".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_computed_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TemplateDecl".as_ptr(),
            c"let s = `...${}...`".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_template_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Destructuring".as_ptr(),
            c"let {a, b} = obj / let [x, y] = arr".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_destructuring),
        );
        // Functions and classes.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"FunctionDecl".as_ptr(),
            c"function f(a, b) {...} f();".as_ptr(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_function_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ArrowDecl".as_ptr(),
            c"const f = (a) => {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_arrow_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ClassDecl".as_ptr(),
            c"class C extends ... {...}; new C()".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_class_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PrivateAccess".as_ptr(),
            c"o.#x / o.#x = v / o.#x op= v / o.#m() / #x in o".as_ptr(),
            8.0,
            GenRequirement::NeedsPrivate as u32,
            Some(gen_private_access),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"SuperAccess".as_ptr(),
            c"super.p / super[k] / super.p = v / super.p op= v / super.m(...)".as_ptr(),
            4.0,
            GenRequirement::NeedsMethod as u32,
            Some(gen_super_access),
        );
        // Member slots only: the CodeGen mutator inserts their output into an
        // existing class body or object literal.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ClassMember".as_ptr(),
            c"a field, method or accessor for an existing class".as_ptr(),
            1.0,
            GenRequirement::ClassSlot as u32,
            Some(gen_class_member),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"LiteralMember".as_ptr(),
            c"a property, method, accessor, spread or __proto__ for an existing object literal".as_ptr(),
            1.0,
            GenRequirement::LiteralSlot as u32,
            Some(gen_literal_member),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Iife".as_ptr(),
            c"(function() {...})()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_iife),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Closure".as_ptr(),
            c"captured variable mutated by an arrow, called repeatedly".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_closure),
        );
        // Operations.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BinaryOp".as_ptr(),
            c"let v = a <op> b".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_binary_op),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Compare".as_ptr(),
            c"let b = a <cmp> b".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_compare),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"UnaryOp".as_ptr(),
            c"let v = <op> a / a++ / delete o.p".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unary_op),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Update".as_ptr(),
            c"x++ / --o.p".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_update),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Assignment".as_ptr(),
            c"target (op)= value".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_assignment),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PropertyLoad".as_ptr(),
            c"let v = obj.p".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_load),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PropertyStore".as_ptr(),
            c"obj.p = v".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_store),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ElementLoad".as_ptr(),
            c"let v = arr[i]".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_load),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ElementStore".as_ptr(),
            c"arr[i] = v".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_element_store),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PropertyDelete".as_ptr(),
            c"delete obj.p".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_property_delete),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"MethodCall".as_ptr(),
            c"let v = obj.method(args)".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_method_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"FunctionCall".as_ptr(),
            c"let v = f(args) / f.call / f.apply".as_ptr(),
            4.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_function_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BuiltinCall".as_ptr(),
            c"let v = Math.max(...) / JSON.stringify(...) ...".as_ptr(),
            3.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_builtin_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Construct".as_ptr(),
            c"let o = new C(args)".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_construct),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TypeCheck".as_ptr(),
            c"typeof / instanceof / in".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_type_check),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"SpreadCall".as_ptr(),
            c"f(...arr) / o.m(...arr)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_spread_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"StringOps".as_ptr(),
            c"string concatenation, indexing, cons/flat strings".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_string_ops),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TypedArrayOps".as_ptr(),
            c"typed array element access, detach, views".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_typed_array_ops),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"MapSetOps".as_ptr(),
            c"Map/Set set/get/has/delete".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_map_set_ops),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"IntlOps".as_ptr(),
            c"Intl services with valid locales and options, locale-aware primitive methods".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_intl_ops),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"FrozenArrayOps".as_ptr(),
            c"sealed and frozen arrays with includes/indexOf/concat".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_frozen_array_ops),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TemporalOps".as_ptr(),
            c"Temporal with valid arguments and options".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_temporal_ops),
        );
        // Weight 0: the A/B experiment compares JavaScript-only runs (Fuzzilli runs
        // without --wasm). The `wasm` preset enables it.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"WasmModule".as_ptr(),
            c"WebAssembly module from building blocks, instantiated and called".as_ptr(),
            0.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wasm_module),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Iteration".as_ptr(),
            c"Array.from / [...x] / Object.keys".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_iteration),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"DiscoveredApi".as_ptr(),
            c"new X()/X.m()/ns.f() for builtins the target reported".as_ptr(),
            6.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_discovered_api),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PrototypeMethodCall".as_ptr(),
            c"Builtin.prototype.m.call(otherReceiver, ...)".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_method_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"UnboundMethodCall".as_ptr(),
            c"const m = obj.method; m.call/apply/bind(other, ...)".as_ptr(),
            1.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_unbound_method_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BuiltinOverwrite".as_ptr(),
            c"Builtin.prototype.m = function...; Math.max = ...; Array.prototype[i] = v".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_builtin_overwrite),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ConstructorFunction".as_ptr(),
            c"function C(a, b) { if (!new.target) ...; this.x = a; }; new C()".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_constructor_function),
        );
        // Control flow.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"CountedLoop".as_ptr(),
            c"for (let i = 0; i < N; i++) {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_counted_loop),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"WhileLoop".as_ptr(),
            c"bounded while / do-while".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_while_loop),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ForOf".as_ptr(),
            c"for (const e of iterable) {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_of),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ForIn".as_ptr(),
            c"for (let k in obj) {...}".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_for_in),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"IfElse".as_ptr(),
            c"if (cond) {...} else {...}".as_ptr(),
            3.0,
            GenRequirement::Recursive as u32,
            Some(gen_if_else),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Switch".as_ptr(),
            c"switch (v) { case ...: }".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_switch),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"TryCatch".as_ptr(),
            c"try {...} catch (e) {...} finally {...}".as_ptr(),
            2.0,
            GenRequirement::Recursive as u32,
            Some(gen_try_catch),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Throw".as_ptr(),
            c"try { throw ... } catch {}".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_throw),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"LabeledBlock".as_ptr(),
            c"L: { ... break L; }".as_ptr(),
            0.5,
            GenRequirement::Recursive as u32,
            Some(gen_labeled_block),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Return".as_ptr(),
            c"if (cond) return v;".as_ptr(),
            1.0,
            GenRequirement::NeedsFunction as u32,
            Some(gen_return),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"BreakContinue".as_ptr(),
            c"if (cond) break/continue;".as_ptr(),
            0.5,
            GenRequirement::NeedsBreak as u32,
            Some(gen_break_continue),
        );
        // JIT.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"JitOptimize".as_ptr(),
            c"%PrepareFunctionForOptimization(f); f(); %OptimizeFunctionOnNextCall(f); f();".as_ptr(),
            4.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_optimize),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"JitBaseline".as_ptr(),
            c"%CompileBaseline(f); f();".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_jit_baseline),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Deopt".as_ptr(),
            c"%DeoptimizeNow() / %DeoptimizeFunction(f)".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_deopt),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"OsrLoop".as_ptr(),
            c"loop with %OptimizeOsr()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_osr_loop),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"JitTricky".as_ptr(),
            c"function f(i, ...) { if (i === k) {...} } called in a loop of i, optimized, sometimes twice".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_jit_tricky),
        );
        GeneratorSetCreateDefaultClosure::call(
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
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"NativeCall".as_ptr(),
            c"%Native(...) from the environment table".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_native_call),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Gc".as_ptr(),
            c"gc() / %SimulateNewspaceFull()".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_gc),
        );
        // Object model.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PrototypeSet".as_ptr(),
            c"Object.setPrototypeOf / __proto__ =".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_prototype_set),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"DefineProperty".as_ptr(),
            c"Object.defineProperty(obj, k, {get/value...})".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_define_property),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ValueOfOverride".as_ptr(),
            c"obj.valueOf / toString / Symbol.toPrimitive = () => ...".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_value_of_override),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ElementsKind".as_ptr(),
            c"array elements kind transitions".as_ptr(),
            2.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_elements_kind),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"FreezeSeal".as_ptr(),
            c"Object.freeze/seal/preventExtensions".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_freeze_seal),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ProxyDecl".as_ptr(),
            c"let p = new Proxy(target, {traps})".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_proxy_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"With".as_ptr(),
            c"with (obj) {...}".as_ptr(),
            0.3,
            GenRequirement::NeedsSloppy as u32 | GenRequirement::Recursive as u32,
            Some(gen_with),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ShapeChange".as_ptr(),
            c"add/delete properties on an object".as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_shape_change),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Eval".as_ptr(),
            c"eval / indirect eval of a snippet".as_ptr(),
            0.3,
            GenRequirement::NoRequirement as u32,
            Some(gen_eval),
        );
        // Stress patterns.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Recursion".as_ptr(),
            c"f calls itself under try/catch, bounded or until a caught stack overflow".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_recursion),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"WrapperChain".as_ptr(),
            c"w = wrap(w) N times (bind, Object.create, [w], proxy, string), then consumed".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_wrapper_chain),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ManyProperties".as_ptr(),
            c"N distinct property names via stores, defineProperty or eval'd literals".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_many_properties),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ReturnOverride".as_ptr(),
            c"class B { constructor(o) { return o; } } class D extends B { #p; static get(o) {...} }; new D(x)"
                .as_ptr(),
            1.5,
            GenRequirement::Recursive as u32,
            Some(gen_return_override),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ArgumentsUse".as_ptr(),
            c"arguments.length / arguments[i] / [...arguments]".as_ptr(),
            0.5,
            GenRequirement::NeedsArguments as u32,
            Some(gen_arguments_use),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ThisUse".as_ptr(),
            c"this.p load/store".as_ptr(),
            1.0,
            GenRequirement::NeedsThis as u32,
            Some(gen_this_use),
        );
        // Async and generators.
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Await".as_ptr(),
            c"let v = await ...".as_ptr(),
            2.0,
            GenRequirement::NeedsAsync as u32,
            Some(gen_await),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"Yield".as_ptr(),
            c"let v = yield ...".as_ptr(),
            2.0,
            GenRequirement::NeedsGenerator as u32,
            Some(gen_yield),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"AsyncIife".as_ptr(),
            c"(async () => { ... await ... })()".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_async_iife),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"GeneratorIterate".as_ptr(),
            c"function* g(a) {...}; for (const x of g(v)) / it.next(), sometimes optimized".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_generator_iterate),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"PromiseThen".as_ptr(),
            c"promise.then(v => ..., e => ...)".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_promise_then),
        );
        // Typed builtin APIs that need several calls (api_generators.h).
        {
            rt::object!(VectorApiGenerator, range = api_generators());
            for g in rt::each(VectorApiGenerator::begin(range).__i, VectorApiGenerator::end(range).__i) {
                GeneratorSetCreateDefaultClosure::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"WorkerSpawn".as_ptr(),
            c"spawn a WebWorker".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_worker_spawn),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"ArrowStore".as_ptr(),
            c"store an object or smi to an arrow function".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_arrow_store),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"DynamicFunctionTransition".as_ptr(),
            c"dynamic function with map transition".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_dynamic_function_transition),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"CrossContextPrivateStore".as_ptr(),
            c"cross-context private field store".as_ptr(),
            1.0,
            GenRequirement::NoRequirement as u32,
            Some(gen_cross_context_private_store),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"UsingDecl".as_ptr(),
            c"{ using x = <disposable>; ... }".as_ptr(),
            1.0,
            GenRequirement::Recursive as u32,
            Some(gen_using_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"AwaitUsingDecl".as_ptr(),
            c"{ await using x = <disposable>; ... }".as_ptr(),
            1.0,
            GenRequirement::NeedsAsync as u32 | GenRequirement::Recursive as u32,
            Some(gen_await_using_decl),
        );
        GeneratorSetCreateDefaultClosure::call(
            &raw const add,
            c"RawThrow".as_ptr(),
            c"throw ...".as_ptr(),
            0.5,
            GenRequirement::NoRequirement as u32,
            Some(gen_raw_throw),
        );
        GeneratorSetCreateDefaultClosure::call(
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
            rt::object!(VectorShapesGenerator, range = shapes_generators());
            for g in rt::each(VectorShapesGenerator::begin(range).__i, VectorShapesGenerator::end(range).__i) {
                GeneratorSetCreateDefaultClosure::call(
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
            rt::object!(VectorShapesGenerator, range = template_generators());
            for g in rt::each(VectorShapesGenerator::begin(range).__i, VectorShapesGenerator::end(range).__i) {
                GeneratorSetCreateDefaultClosure::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !Self::set_selector(
            set.arrow(),
            UniquePtrGeneratorSelector::from_unique_ptr::<
                UniquePtrGeneratorWeightedSelector,
                WeightedSelectorVtable<Generator>,
            >(
                &mut rt::scoped(make_unique_with_args_string_pair_vector_move::<10, Generator>(
                    rt::literal(b"generator\0"),
                    &mut rt::scoped(VectorStringPairAllocatorF64::new()).0,
                ))
                .0,
            ),
            error,
        ) {
            redline_error!(
                c"generators".as_ptr(),
                c"default generator strategy: %s".as_ptr(),
                <basic_string<i8>>::c_str(error)
            );
            return UniquePtrGeneratorSet::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrGeneratorSet::new_move(&raw mut set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorSetCreateDefaultClosure {
    pub set: *mut UniquePtrGeneratorSet,
}

impl GeneratorSetCreateDefaultClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: *const i8,
        mut description: *const i8,
        mut weight: f64,
        mut requirements: u32,
        mut fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
    ) {
        VectorGeneratorUniquePtrAllocator::push_back_move(
            &raw mut (*(*(*this).set).arrow()).generators,
            &mut rt::scoped(UniquePtrGenerator::from_unique_ptr::<UniquePtrFnGenerator, FnGenerator>(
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
        VectorGeneratorPtrAllocator::push_back_move_move(
            &raw mut (*(*(*this).set).arrow()).candidates,
            (*VectorGeneratorUniquePtrAllocator::back(&raw mut (*(*(*this).set).arrow()).generators)).get(),
        );
    }
}

impl GeneratorSet {
    /// Installs a selection strategy and initializes it with the generators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(
        this: *mut Self,
        mut selector: UniquePtrGeneratorSelector,
        error: *mut basic_string<i8>,
    ) -> bool {
        let _selector = rt::guard(&raw mut selector);
        let object = selector.arrow();
        if !((**(object as *const *const Selector_2<Generator>)).initialize)(
            object,
            &raw const (*this).candidates,
            error,
        ) {
            return false;
        }
        UniquePtrGeneratorSelector::assign_move::<*mut Generator, ()>(&raw mut (*this).selector, &raw mut selector);
        true
    }

    pub unsafe fn find(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut Generator {
        for g in rt::each(
            VectorGeneratorUniquePtrAllocator::begin_const(&raw const (*this).generators).__i,
            VectorGeneratorUniquePtrAllocator::end_const(&raw const (*this).generators).__i,
        ) {
            if eq(name, <basic_string<i8>>::to_string_view(Component::name((*g).arrow() as *const Component))) {
                return (*g).get();
            }
        }
        std::ptr::null_mut::<Generator>()
    }

    pub unsafe fn names(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        VectorStringAllocator::reserve(ret, VectorGeneratorUniquePtrAllocator::size(&raw const (*this).generators));
        for g in rt::each(
            VectorGeneratorUniquePtrAllocator::begin_const(&raw const (*this).generators).__i,
            VectorGeneratorUniquePtrAllocator::end_const(&raw const (*this).generators).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(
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
            let object = (*this).selector.arrow();
            ((**(object as *const *const Selector_2<Generator>)).pick)(
                object,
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
            *VectorGeneratorPtrAllocator::index_const(&raw const (*this).candidates, index)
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

impl minimize_command::Call<*const Generator, bool, 0, (), 0> for GeneratorSetPickClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, g: *const Generator) -> bool { GeneratorSetPickClosure::call(this, g) }
}

// --- selection strategies for generators -----------------------------------
//
// To add one: derive from Selector<Generator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: *mut SelectorRegistry<Generator>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        let v = t.p();
        <basic_string<i8>>::construct_with_t(
            &raw mut (*v).name,
            *ADAPTIVE_SELECTOR_NAME.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"weighted draw whose weights follow each generator's recent yield".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelectorVtable::<Generator>::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure::to_fn(&raw const t_2);
        SelectorRegistry::<Generator>::register(registry, t.live());
    }
    {
        rt::temp!(t, SelectorRegistryEntry<Generator>);
        let v = t.p();
        <basic_string<i8>>::construct_with_t(
            &raw mut (*v).name,
            *WEIGHTED_SELECTOR_NAME.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            &raw mut (*v).doc,
            c"one weighted random draw among the applicable generators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelectorVtable::<Generator>::specs(&raw mut (*v).params);
        let t_2 = RegisterBuiltinSelectorsClosure_2 { _empty: 0 };
        (*v).factory = RegisterBuiltinSelectorsClosure_2::to_fn(&raw const t_2);
        SelectorRegistry::<Generator>::register(registry, t.live());
    }
    SelectorRegistry::<Generator>::set_default(registry, *WEIGHTED_SELECTOR_NAME.p());
}

impl RegisterBuiltinSelectors for *mut SelectorRegistry<Generator> {
    #[inline(always)]
    unsafe fn register_builtin_selectors(registry: Self) { register_builtin_selectors(registry) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrGeneratorSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrGeneratorSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrGeneratorSelector {
        rt::scoped!(VectorStringPairAllocatorF64, overrides = VectorStringPairAllocatorF64::new());
        if !read_weight_overrides(params, &raw mut overrides, error) {
            return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut p = AdaptiveSelectorVtable::<Generator>::read_params(params);
        if !AdaptiveSelectorVtable::<Generator>::validate(&raw const p, error) {
            return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        UniquePtrGeneratorSelector::from_unique_ptr::<
            UniquePtrGeneratorAdaptiveSelector,
            AdaptiveSelectorVtable<Generator>,
        >(
            &mut rt::scoped(make_unique_with_args_i8::<10, Generator>(
                rt::literal(b"generator\0"),
                &raw mut overrides,
                &raw mut p,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectorsClosure_2 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectorsClosure_2 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> UniquePtrGeneratorSelector {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> UniquePtrGeneratorSelector> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> UniquePtrGeneratorSelector {
        rt::scoped!(VectorStringPairAllocatorF64, overrides = VectorStringPairAllocatorF64::new());
        if !read_weight_overrides(params, &raw mut overrides, error) {
            return UniquePtrGeneratorSelector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Names are checked against the generators in
        // Initialize().
        UniquePtrGeneratorSelector::from_unique_ptr::<
            UniquePtrGeneratorWeightedSelector,
            WeightedSelectorVtable<Generator>,
        >(
            &mut rt::scoped(make_unique_with_args_string_pair_vector_move::<10, Generator>(
                rt::literal(b"generator\0"),
                &raw mut overrides,
            ))
            .0,
        )
    }
}

impl GeneratorSet {
    /// Generates roughly `count` statements at ctx.slot, appending them to
    /// `out`. Returns the number of generator invocations that produced code.
    pub unsafe fn generate(
        this: *const Self,
        ctx: *mut GenContext,
        count: i32,
        out: *mut VectorStatementPtrAllocator,
    ) -> i32 {
        let mut produced: i32 = 0;
        let saved_out = (*ctx).out;
        for _ in 0..count {
            let g = Self::pick(this, ctx);
            if g.is_null() {
                break;
            }
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).invocations.base, 0);
            let before = VectorStatementPtrAllocator::size(out);
            (*ctx).out = out;
            if FnGenerator::generate(g as *mut FnGenerator, ctx, out) && VectorStatementPtrAllocator::size(out) > before
            {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*Component::stats(g as *mut Component)).produced.base, 0);
                produced = produced.wrapping_add(1);
            } else {
                VectorStatementPtrAllocator::resize(out, before);
            }
        }
        (*ctx).out = saved_out;
        produced
    }

    pub unsafe fn components(ret: *mut VectorComponent, this: *const Self) {
        *ret = VectorComponent::new();
        let _components = rt::guard(ret);
        VectorComponent::reserve(ret, VectorGeneratorUniquePtrAllocator::size(&raw const (*this).generators));
        for g in rt::each(
            VectorGeneratorUniquePtrAllocator::begin_const(&raw const (*this).generators).__i,
            VectorGeneratorUniquePtrAllocator::end_const(&raw const (*this).generators).__i,
        ) {
            VectorComponent::push_back_move_move(ret, (*g).get() as *const Component);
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
        rt::temp!(t, VectorVariableAllocator);
        Builder::visible_at_slot(t.p(), builder, slot);
        VectorVariableAllocator::assign_move(&raw mut (*ret).visible, t.live());
    }
    core::mem::forget(_ctx);
}

/// One list for each thread. The list is never deleted, so that the thread has
/// no destructor to run when it exits.
pub unsafe fn used_generators() -> *mut VectorGeneratorPtrAllocator {
    if !*USED_GENERATORS_USED_GUARD.p() {
        *USED_GENERATORS_USED.p() = rt::new_at(
            rt::operator_new(size_of::<VectorGeneratorPtrAllocator>()) as *mut VectorGeneratorPtrAllocator,
            VectorGeneratorPtrAllocator::new(),
        );
        *USED_GENERATORS_USED_GUARD.p() = true;
    }
    *USED_GENERATORS_USED.p()
}

rt::thread_local! { pub static USED_GENERATORS_USED: *mut VectorGeneratorPtrAllocator; }

rt::thread_local! { pub static USED_GENERATORS_USED_GUARD: bool; }

/// The generators that produced output on this thread since the last
/// begin_generator_usage() (deduplicated). The engine credits them with the
/// execution of the mutation result and with its coverage, which feeds the
/// "adaptive" generator strategy.
pub unsafe fn begin_generator_usage() { VectorGeneratorPtrAllocator::clear(used_generators()); }

pub unsafe fn note_generator_used(g: *mut Generator) {
    let used = used_generators();
    if eq_wrap_iter::<*mut Generator>(
        find_ptr___wrap_iter_2::<*mut *mut Generator, *mut Generator, *mut Generator>(
            VectorGeneratorPtrAllocator::begin(used),
            VectorGeneratorPtrAllocator::end(used),
            &raw const g,
        ),
        VectorGeneratorPtrAllocator::end(used),
    ) {
        VectorGeneratorPtrAllocator::push_back(used, g);
    }
}

pub unsafe fn generators_used(ret: *mut VectorGeneratorPtrAllocator) {
    VectorGeneratorPtrAllocator::construct_copy(ret, used_generators());
}
