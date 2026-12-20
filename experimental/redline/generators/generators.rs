// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/generators.cc

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__functional::function::function_fn;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_7a94, make_unique_FnGenerator_36db, make_unique_c558,
};
use crate::experimental::redline::core_::adaptive_selector::{AdaptiveSelector, AdaptiveSelector_kName};
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, ArrowExpr, Assign, Await, BigInt, Binary, Block, Bool, Break, Call, CallMethod, Case, Chain, Class,
    ClassDecl, ClassField, ClassField_Expression_ptr, ClassMethod, ClassMethod_Expression_ptr, Const, Continue,
    CountedLoop, DoWhile, ExprStmt, ForIn, ForOf, Function, FunctionDecl, Id, If, Index, Labeled, Let, Logical, Member,
    Method, Native, New, NewTarget, Null, Num, Object, PrivateId, PrivateMember, Prop, Prop_Expression_ptr, Return,
    Seq, Spread, Str, Switch, Template, This, Throw, Try, Unary, Undefined, Update, While, Yield,
};
use crate::experimental::redline::core_::builder::{
    Builder, Builder_Context, Builder_Slot, JsType, KnownKey, Variable, js_type,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    BuiltinFunction, BuiltinGlobal, DiscoveredApi, DiscoveredMember, Environment, NativeFunction, discovered_api_kind,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    ReadWeightOverrides, SelectorRegistry, SelectorRegistry_Entry, Selector_vtable, kNoChoice,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::core_::weighted_selector::{WeightedSelector, WeightedSelector_kName};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, AssignOp, CallExpression, ClassBody, Expression, FunctionDeclaration, FunctionExpression,
    Identifier, MemberExpression, MethodDefinition, Node, NumericLiteral, ObjectExpression, RestElement, SpreadElement,
    Statement, StringLiteral, SwitchCase, TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration,
    assign_op, binary_op, logical_op, method_kind, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::api_generators::ApiGenerators;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{
    GenContext, Generator, GeneratorSet, kClassSlot, kLiteralSlot, kNeedsArguments, kNeedsAsync, kNeedsBreak,
    kNeedsFunction, kNeedsGenerator, kNeedsLoop, kNeedsMethod, kNeedsPrivate, kNeedsSloppy, kNeedsThis, kNoRequirement,
};
use crate::experimental::redline::generators::members::{
    BuildClassMembers, ClassMemberPlan, ClassMemberSettings, GenClassMember, GenLiteralMember, GenPrivateAccess,
    GenSuperAccess, KnownKeyOf, PlanClassMembers, RecordClassKeys, RecordStore, ScopedPrivateNames,
};
use crate::experimental::redline::generators::shapes_generators::{AnyIterable, ShapesGenerators};
use crate::experimental::redline::generators::template_generators::TemplateGenerators;
use crate::experimental::redline::generators::typing_generators::{ArgumentLists, IterableSource, RegisterTypingGenerators};
use crate::experimental::redline::generators::values_generators::{
    AddValueGenerators, GenUsingBlock, MaybeInsertGcNative, NativeArgumentsFor,
};
use crate::experimental::redline::generators::wasm_module::{RandomWasmModule, WasmModule, wasm_type};
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__algorithm::min::min_f64;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_8eaa9};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_Generator, unique_ptr_GeneratorSet, unique_ptr_Selector_Generator,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_KnownKey};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_view_i32, pair_string_view_Expression_ptr,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77, vector_Accessor,
    vector_ApiGenerator, vector_BuiltinFunction, vector_BuiltinGlobal, vector_DiscoveredApi, vector_DiscoveredMember,
    vector_Generator_ptr, vector_JsType, vector_PrivateName, vector_Receiver, vector_ShapesGenerator,
    vector_SwitchCase_ptr, vector_Variable, vector_VariableDeclarator_ptr, vector_WasmSignature,
    vector_const_BuiltinGlobal_ptr, vector_const_Component_ptr, vector_const_Variable_ptr, vector_const_i8_ptr,
    vector_pair_string_f64, vector_pair_string_view_Expression_ptr, vector_pair_string_view_i32, vector_string,
    vector_string_view, vector_unique_ptr_Generator,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize, to_string_usize};

impl Generator {
    pub unsafe fn Applicable(this: *const Self, ctx: *const GenContext) -> bool {
        let s = &raw const (*ctx).syntax;
        if ((*this).requirements_ & kNeedsFunction) != 0
            && (!(*s).in_function || (*s).in_static_block || (*s).in_class_field)
        {
            return false;
        }
        if ((*this).requirements_ & kNeedsAsync) != 0 && (!(*s).in_async || (*s).in_static_block) {
            return false;
        }
        if ((*this).requirements_ & kNeedsGenerator) != 0 && !(*s).in_generator {
            return false;
        }
        if ((*this).requirements_ & kNeedsLoop) != 0 && !(*s).in_loop {
            return false;
        }
        if ((*this).requirements_ & kNeedsBreak) != 0 && !Builder_Context::break_allowed(s) {
            return false;
        }
        if ((*this).requirements_ & kNeedsSloppy) != 0 && (*s).strict {
            return false;
        }
        if ((*this).requirements_ & kNeedsArguments) != 0 && !(*s).has_arguments {
            return false;
        }
        if ((*this).requirements_ & kNeedsThis) != 0 && !(*s).has_this {
            return false;
        }
        if ((*this).requirements_ & crate::experimental::redline::generators::generator::kRecursive) != 0
            && (*ctx).depth >= (*ctx).max_depth
        {
            return false;
        }
        if ((*this).requirements_ & kNeedsMethod) != 0 && !(*s).in_method {
            return false;
        }
        if ((*this).requirements_ & kNeedsPrivate) != 0 && vector_PrivateName::empty(&raw const (*s).private_names) {
            return false;
        }
        // Member generators run only at a member slot of their kind, and only
        // they run at member slots.
        let class_slot = !(*ctx).member_owner.is_null() && (*(*ctx).member_owner).Is::<{ ClassBody::kKind }>();
        let literal_slot = !(*ctx).member_owner.is_null() && !class_slot;
        if (((*this).requirements_ & kClassSlot) != 0) != class_slot
            || (((*this).requirements_ & kLiteralSlot) != 0) != literal_slot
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
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FnGenerator_vtable {
    pub destroy: unsafe fn(*mut FnGenerator),
    pub delete: unsafe fn(*mut FnGenerator),
    pub description: unsafe fn(*const FnGenerator) -> basic_string_view<i8, char_traits_i8>,
    pub Generate: unsafe fn(*mut FnGenerator, *mut GenContext, *mut __Cr_vector_Statement_ptr_35b77) -> bool,
}

pub static FnGenerator_VTABLE: rt::Const<(rt::VTable<FnGenerator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FnGenerator_vtable {
        destroy: FnGenerator::dtor,
        delete: |p0| unsafe {
            FnGenerator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Generator::description(p0 as *const Generator) },
        Generate: FnGenerator::Generate,
    },
},));

impl FnGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Generator::dtor(this as *mut Generator); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, char_traits_i8>,
        weight: f64,
        requirements: u32,
        fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            Generator::ctor(this as *mut Generator, t_1.live(), description, weight, requirements);
        }
        (*this).base.base.vptr = &raw const FnGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).fn_ = fn_;
    }

    #[inline]
    pub unsafe fn Generate(this: *mut Self, ctx: *mut GenContext, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
        let mut cg = CodeGen::new(ctx);
        rt::known((*this).fn_)(ctx, &raw mut cg, out)
    }
}

/// Shorthands.
pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn Push(out: *mut __Cr_vector_Statement_ptr_35b77, s: *mut Statement) -> *mut Statement {
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, s);
    s
}

/// The name declared by the last cg.Declare() (it registers the variable at
/// the front of the visible list).
pub unsafe fn LastDeclared(ctx: *mut GenContext) -> basic_string_view<i8, char_traits_i8> {
    (*vector_Variable::front(&raw mut (*ctx).visible)).name
}

/// A loop counter bound that is small most of the time.
pub unsafe fn LoopCount(r: *mut Random) -> f64 {
    // Mostly small: a handful of iterations is enough to warm up feedback,
    // and %OptimizeOsr()/%OptimizeFunctionOnNextCall() replace long warm-up
    // loops (which only cost time and timeouts).
    *(LoopCount_kCounts.p() as *const f64).add(Random::Index(r, size_of::<[f64; 15]>() / size_of::<f64>()))
}

/// Mostly small: a handful of iterations is enough to warm up feedback,
/// and %OptimizeOsr()/%OptimizeFunctionOnNextCall() replace long warm-up
/// loops (which only cost time and timeouts).
pub static LoopCount_kCounts: rt::Const<[f64; 15]> =
    rt::Const::new([1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 8.0, 1e01, 1e01, 16.0, 2e01, 32.0, 1e02, 1e03]);

pub static kInnerBodyMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kInnerBodyMaxStatements() {
    Tunable::ctor(
        kInnerBodyMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.InnerBody.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in a nested if/try body unless the generator asks for another bound".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

/// A nested body for a loop/if/try at this position.
pub unsafe fn InnerBody(
    ret: *mut __Cr_vector_Statement_ptr_35b77,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    in_loop: bool,
    in_switch: bool,
    max_statements: i32,
) {
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, in_loop, in_switch);
    let _inner = rt::guard(inner);
    CodeGen::Body(
        ret,
        cg,
        inner,
        1i32.wrapping_add(Random::SmallCount(GenContext::rng(ctx), max_statements.wrapping_sub(1), 0.5)),
    );
}

/// The context of a class field initializer at this position: strict code
/// with `this`, but without `arguments`.
pub unsafe fn ClassFieldContext(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::Nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    core::mem::forget(_nested);
}

/// The context of the body of a plain class method at this position.
pub unsafe fn ClassMethodContext(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::Nested(ret, ctx, true, false, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_method = true;
    core::mem::forget(_nested);
}

// --- value declarations
// ---------------------------------------------------------

pub unsafe fn GenWasmModule(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    rt::local!(m, WasmModule);
    RandomWasmModule(m, GenContext::rng(ctx));
    let _m = rt::guard(m);
    // Create Uint8Array with the bytes
    let mut byte_exprs = __Cr_vector_Expression_ptr_1a37f::new();
    let _byte_exprs = rt::guard(&raw mut byte_exprs);
    __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(
        &raw mut byte_exprs,
        vector_JsType::size(&raw const (*m).bytes),
    );
    for b in rt::values(vector_JsType::begin(&raw mut (*m).bytes).__i_, vector_JsType::end(&raw mut (*m).bytes).__i_) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
            &raw mut byte_exprs,
            Num(T(ctx), b as f64) as *mut Expression,
        );
    }
    let arr: *mut Expression = {
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        Array(T(ctx), {
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_1.p(), &raw const byte_exprs);
            t_1.live()
        }) as *mut Expression
    };
    let typed_arr: *mut Expression = {
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
        New(
            T(ctx),
            Id(
                T(ctx),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Uint8Array".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_2.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_3 = [arr];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_2.live()
            },
        ) as *mut Expression
    };
    let bytes_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"bytes".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    let bytes_decl = Const(T(ctx), bytes_name, typed_arr) as *mut Statement;
    Push(out, bytes_decl);
    GenContext::Declare(ctx, bytes_name, js_type::kObject, true);
    // Create import object {m: {f0: ..., f1: ...}}
    let mut m_props = __Cr_vector_Node_ptr_bfb49::new();
    let _m_props = rt::guard(&raw mut m_props);
    let mut i: usize = 0;
    while i < vector_WasmSignature::size(&raw const (*m).imports) {
        {
            let mut func_expr = CodeGen::Callable(cg);
            if func_expr.is_null() {
                func_expr = ArrowExpr(
                    T(ctx),
                    &mut rt::scoped(vector_string_view::new()).0,
                    Num(T(ctx), 0.0) as *mut Expression,
                    false,
                ) as *mut Expression;
            }
            let mut fname = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut fname, c"f".as_ptr(), {
                    to_string_usize(t_4.p(), i);
                    t_4.live()
                });
            }
            let _fname = rt::guard(&raw mut fname);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut m_props,
                Prop(T(ctx), <basic_string<i8>>::to_string_view(&raw const fname), func_expr) as *mut Node,
            );
        }
        i = i.wrapping_add(1);
    }
    let m_obj: *mut Expression = {
        rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
        Object(T(ctx), {
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_b7b0f(t_5.p(), &raw const m_props);
            t_5.live()
        }) as *mut Expression
    };
    let import_obj: *mut Expression = {
        let mut t_7 = rt::room!([*mut Node; 1]);
        rt::temp!(t_6, __Cr_vector_Node_ptr_bfb49);
        Object(T(ctx), {
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_6.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_7 = [Prop(
                            T(ctx),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"m".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                            m_obj,
                        ) as *mut Node];
                        &raw const t_7
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            t_6.live()
        }) as *mut Expression
    };
    // new WebAssembly.Module(bytes)
    let module_expr: *mut Expression = {
        let mut t_9 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
        New(
            T(ctx),
            Member(
                T(ctx),
                Id(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WebAssembly".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Module".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_8.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_9 = [Id(T(ctx), bytes_name) as *mut Expression];
                            &raw const t_9
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_8.live()
            },
        ) as *mut Expression
    };
    let module_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"module".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    let module_decl = Const(T(ctx), module_name, module_expr) as *mut Statement;
    Push(out, module_decl);
    GenContext::Declare(ctx, module_name, js_type::kObject, true);
    // new WebAssembly.Instance(module, import_obj)
    let instance_expr: *mut Expression = {
        let mut t_11 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_10, __Cr_vector_Expression_ptr_1a37f);
        New(
            T(ctx),
            Member(
                T(ctx),
                Id(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WebAssembly".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Instance".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_10.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_11 = [Id(T(ctx), module_name) as *mut Expression, import_obj];
                            &raw const t_11
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_10.live()
            },
        ) as *mut Expression
    };
    let instance_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"instance".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    );
    let instance_decl = Const(T(ctx), instance_name, instance_expr) as *mut Statement;
    Push(out, instance_decl);
    GenContext::Declare(ctx, instance_name, js_type::kObject, true);
    // exports = instance.exports
    let exports_expr = Member(
        T(ctx),
        Id(T(ctx), instance_name) as *mut Expression,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"exports".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    let exports_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"exports".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    );
    let exports_decl = Const(T(ctx), exports_name, exports_expr) as *mut Statement;
    Push(out, exports_decl);
    GenContext::Declare(ctx, exports_name, js_type::kObject, true);
    // exported functions
    let mut i: usize = 0;
    while i < vector_WasmSignature::size(&raw const (*m).functions) {
        {
            let mut ename = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_12, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut ename, c"e".as_ptr(), {
                    to_string_usize(t_12.p(), i);
                    t_12.live()
                });
            }
            let _ename = rt::guard(&raw mut ename);
            let func_load = Member(
                T(ctx),
                Id(T(ctx), exports_name) as *mut Expression,
                <basic_string<i8>>::to_string_view(&raw const ename),
            ) as *mut Expression;
            let func_name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"f".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let func_decl = Const(T(ctx), func_name, func_load) as *mut Statement;
            Push(out, func_decl);
            GenContext::Declare(ctx, func_name, js_type::kFunction, true);
            // Call it 1-3 times
            let calls: i32 = 1i32.wrapping_add(Random::Index(GenContext::rng(ctx), 3) as i32);
            for _ in 0..calls {
                let mut args = __Cr_vector_Expression_ptr_1a37f::new();
                let _args = rt::guard(&raw mut args);
                let range_2 = &raw mut (*vector_WasmSignature::op_index(&raw mut (*m).functions, i)).params;
                for t in rt::values(vector_JsType::begin(range_2).__i_, vector_JsType::end(range_2).__i_) {
                    if t == wasm_type::kI64 {
                        {
                            rt::temp!(t_13, basic_string<i8>);
                            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                                &raw mut args,
                                BigInt(
                                    T(ctx),
                                    <basic_string<i8>>::to_string_view({
                                        to_string_isize(t_13.p(), Random::Range(GenContext::rng(ctx), 0, 100));
                                        t_13.live()
                                    }),
                                ) as *mut Expression,
                            );
                        }
                    } else {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                            &raw mut args,
                            Num(T(ctx), Random::Double(GenContext::rng(ctx)) * 1e02) as *mut Expression,
                        );
                    }
                }
                let call_expr: *mut Expression = {
                    rt::temp!(t_14, __Cr_vector_Expression_ptr_1a37f);
                    Call(T(ctx), Id(T(ctx), func_name) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_14.p(), &raw const args);
                        t_14.live()
                    }) as *mut Expression
                };
                Push(out, CodeGen::Stmt(cg, call_expr));
            }
        }
        i = i.wrapping_add(1);
    }
    if (*m).memory {
        let mem_load = Member(
            T(ctx),
            Id(T(ctx), exports_name) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mem".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        let mem_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"mem".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        let mem_decl = Const(T(ctx), mem_name, mem_load) as *mut Statement;
        Push(out, mem_decl);
        GenContext::Declare(ctx, mem_name, js_type::kObject, true);
        if Random::Coin(GenContext::rng(ctx)) {
            let buf_load = Member(
                T(ctx),
                Id(T(ctx), mem_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"buffer".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            let view_expr: *mut Expression = {
                let mut t_16 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
                New(
                    T(ctx),
                    Id(
                        T(ctx),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Uint8Array".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_15.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_16 = [buf_load];
                                    &raw const t_16
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_15.live()
                    },
                ) as *mut Expression
            };
            let view_name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"view".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            let view_decl = Const(T(ctx), view_name, view_expr) as *mut Statement;
            Push(out, view_decl);
            GenContext::Declare(ctx, view_name, js_type::kTypedArray, true);
        } else {
            let grow_call: *mut Expression = {
                let mut t_18 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    T(ctx),
                    Id(T(ctx), mem_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"grow".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_17.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_18 = [Num(T(ctx), 1.0) as *mut Expression];
                                    &raw const t_18
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_17.live()
                    },
                ) as *mut Expression
            };
            Push(out, CodeGen::Stmt(cg, grow_call));
        }
    }
    if (*m).table {
        let tab_load = Member(
            T(ctx),
            Id(T(ctx), exports_name) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"tab".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        let tab_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"tab".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        let tab_decl = Const(T(ctx), tab_name, tab_load) as *mut Statement;
        Push(out, tab_decl);
        GenContext::Declare(ctx, tab_name, js_type::kObject, true);
        if Random::Coin(GenContext::rng(ctx)) {
            let get_call: *mut Expression = {
                let mut t_20 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_19, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    T(ctx),
                    Id(T(ctx), tab_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"get".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_19.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_20 = [Num(T(ctx), 0.0) as *mut Expression];
                                    &raw const t_20
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_19.live()
                    },
                ) as *mut Expression
            };
            Push(out, CodeGen::Stmt(cg, get_call));
        } else {
            let len_load = Member(
                T(ctx),
                Id(T(ctx), tab_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"length".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            Push(out, CodeGen::Stmt(cg, len_load));
        }
    }
    let mut g_idx: i32 = 0;
    for t in
        rt::values(vector_JsType::begin(&raw mut (*m).globals).__i_, vector_JsType::end(&raw mut (*m).globals).__i_)
    {
        let mut gname = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_21, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut gname, c"g".as_ptr(), {
                to_string_i32(t_21.p(), g_idx);
                t_21.live()
            });
        }
        let _gname = rt::guard(&raw mut gname);
        g_idx = g_idx.wrapping_add(1);
        let glob_load = Member(
            T(ctx),
            Id(T(ctx), exports_name) as *mut Expression,
            <basic_string<i8>>::to_string_view(&raw const gname),
        ) as *mut Expression;
        let glob_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"g".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let glob_decl = Const(T(ctx), glob_name, glob_load) as *mut Statement;
        Push(out, glob_decl);
        GenContext::Declare(ctx, glob_name, js_type::kObject, true);
        if Random::Coin(GenContext::rng(ctx)) {
            let val_load = Member(
                T(ctx),
                Id(T(ctx), glob_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"value".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            Push(out, CodeGen::Stmt(cg, val_load));
        } else {
            let val_store = Assign(
                T(ctx),
                Member(
                    T(ctx),
                    Id(T(ctx), glob_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"value".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if t == wasm_type::kI64 {
                    BigInt(
                        T(ctx),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"42".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression
                } else {
                    Num(T(ctx), 42.0) as *mut Expression
                },
                assign_op::kAssign,
            ) as *mut Expression;
            Push(out, CodeGen::Stmt(cg, val_store));
        }
    }
    true
}

pub unsafe fn GenIntegerDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::Integer(cg),
            js_type::kNumber,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kFloatDeclInterestingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFloatDeclInterestingChance() {
    Tunable::ctor(kFloatDeclInterestingChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.FloatDecl.interesting_chance".as_ptr(), __size_: 39, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the number is one of the environment's interesting values rather than a fresh literal".as_ptr(), __size_: 102, _of: std::marker::PhantomData });
}

pub unsafe fn GenFloatDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::Chance(r, Tunable::call(kFloatDeclInterestingChance.p())) {
        Num(T(ctx), *Random::Pick::<f64>(r, Environment::numbers((*ctx).env))) as *mut Expression
    } else {
        CodeGen::Number(cg)
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kNumber,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenStringDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::String_(cg),
            js_type::kString,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"s".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenBooleanDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::Boolean(cg),
            js_type::kBoolean,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"b".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenBigIntDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::BigInt(cg),
            js_type::kBigInt,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"n".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenRegExpDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::RegExp(cg),
            js_type::kRegExp,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"re".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenNullishDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::Nullish(cg),
            js_type::kNullish,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kUninitializedDeclBranchChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUninitializedDeclBranchChance() {
    Tunable::ctor(
        kUninitializedDeclBranchChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UninitializedDecl.branch_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an if statement right after the declaration assigns a number to the variable"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

/// `let v;`: the variable is undefined until code assigns to it. Its type
/// guess is a number, so later generators assign numbers to it and compute
/// with it. Thus it is undefined on some paths and a number on others.
pub unsafe fn GenUninitializedDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"v".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    Push(out, Let(t, name, std::ptr::null_mut::<Expression>()) as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kNumber, false);
    if Random::Chance(GenContext::rng(ctx), Tunable::call(kUninitializedDeclBranchChance.p())) {
        let test = CodeGen::Condition(cg, 0);
        let value = CodeGen::Value(cg, js_type::kNumber, 0);
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Statement> {
                    __begin_: {
                        t_2 = [CodeGen::Stmt(
                            cg,
                            Assign(t, Id(t, name) as *mut Expression, value, assign_op::kAssign) as *mut Expression,
                        )];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Push(
                out,
                If(t, test, Block(t, t_1.live()) as *mut Statement, std::ptr::null_mut::<Statement>())
                    as *mut Statement,
            );
        }
    }
    true
}

pub unsafe fn GenSymbolDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = if Random::Coin(r) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Call(
                T(ctx),
                Id(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Symbol".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::String_(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
    } else {
        Member(
            T(ctx),
            Id(
                T(ctx),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Symbol".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"iterator".as_ptr(),
                        c"toPrimitive".as_ptr(),
                        c"hasInstance".as_ptr(),
                        c"species".as_ptr(),
                        c"toStringTag".as_ptr(),
                        c"asyncIterator".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size_: 6,
                },
            )),
        ) as *mut Expression
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kSymbol,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"sym".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenArrayDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::ArrayLiteral(cg, 0),
            js_type::kArray,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arr".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenObjectDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::ObjectLiteral(cg, 0),
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"obj".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenConstructDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut ctors = vector_const_BuiltinGlobal_ptr::new();
    let _ctors = rt::guard(&raw mut ctors);
    let range_1 = Environment::globals((*ctx).env);
    for g in rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_) {
        if (*g).constructible {
            vector_const_BuiltinGlobal_ptr::__Cr_push_back_T_780bf(&raw mut ctors, g);
        }
    }
    if vector_const_BuiltinGlobal_ptr::empty(&raw const ctors) {
        return false;
    }
    let g = *Random::Pick_83::<*const BuiltinGlobal>(r, &raw mut ctors);
    let v = CodeGen::Construct(cg, (*g).instance_type);
    if v.is_null() {
        return false;
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            (*g).instance_type,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kTypedArrayDeclSafeMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTypedArrayDeclSafeMaxLength() {
    Tunable::ctor(
        kTypedArrayDeclSafeMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TypedArrayDecl.safe_max_length".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"largest length of a typed array in code that must not throw (Fuzzilli: randomSize(upTo: 0x1000))"
                    .as_ptr(),
            __size_: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenTypedArrayDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    if (*ctx).cannot_throw {
        // A negative or huge length, a misaligned buffer or a BigInt element
        // throws: `new X(n)` with a valid length only.
        rt::local!(kinds, vector_const_BuiltinGlobal_ptr);
        Environment::ConstructorsOf(kinds, (*ctx).env, js_type::kTypedArray);
        let _kinds = rt::guard(kinds);
        if vector_const_BuiltinGlobal_ptr::empty(kinds) {
            return false;
        }
        let length = Num(
            T(ctx),
            Random::Range(GenContext::rng(ctx), 0, Tunable::AsInt(kTypedArrayDeclSafeMaxLength.p()) as isize) as f64,
        ) as *mut Expression;
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    New(
                        T(ctx),
                        Id(T(ctx), (**Random::Pick_83::<*const BuiltinGlobal>(GenContext::rng(ctx), kinds)).name)
                            as *mut Expression,
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [length];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                    js_type::kTypedArray,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"ta".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        return true;
    }
    let v = CodeGen::Construct(cg, js_type::kTypedArray);
    if v.is_null() {
        return false;
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kTypedArray,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ta".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenComputedDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let v = CodeGen::Expression(cg, 0);
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            Builder::GuessType_Expression_ptr(v),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kTemplateDeclMinSubstitutions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTemplateDeclMinSubstitutions() {
    Tunable::ctor(
        kTemplateDeclMinSubstitutions.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TemplateDecl.min_substitutions".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest ${...} substitutions in the template literal".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTemplateDeclMaxSubstitutions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTemplateDeclMaxSubstitutions() {
    Tunable::ctor(
        kTemplateDeclMaxSubstitutions.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TemplateDecl.max_substitutions".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most ${...} substitutions in the template literal".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTemplateDeclTaggedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTemplateDeclTaggedChance() {
    Tunable::ctor(
        kTemplateDeclTaggedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TemplateDecl.tagged_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the template is tagged (tag`...`) with a function variable or String.raw"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenTemplateDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut strings = vector_string_view::new();
    let _strings = rt::guard(&raw mut strings);
    let mut expressions = __Cr_vector_Expression_ptr_1a37f::new();
    let _expressions = rt::guard(&raw mut expressions);
    let n = Random::Range(
        r,
        Tunable::AsInt(kTemplateDeclMinSubstitutions.p()) as isize,
        Tunable::AsInt(kTemplateDeclMaxSubstitutions.p()) as isize,
    ) as i32;
    for _ in 0..n {
        vector_string_view::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_ae7ba(
            &raw mut strings,
            *(GenTemplateDecl_kParts.p() as *const *const i8)
                .add(Random::Index(r, size_of::<[*const i8; 8]>() / size_of::<*const i8>())),
        );
        if (*ctx).cannot_throw {
            // The conversion of a symbol, or of an object with a generated
            // toString, can throw: only primitives.
            let type_ = Random::Pick_87::<JsType>(
                r,
                initializer_list::<u8> {
                    __begin_: &[
                        js_type::kNumber,
                        js_type::kString,
                        js_type::kBoolean,
                        js_type::kBigInt,
                        js_type::kNullish,
                    ] as *const [JsType; 5] as *const JsType,
                    __size_: 5,
                },
            );
            let mut value =
                if Random::Coin(r) { CodeGen::Variable(cg, type_) } else { std::ptr::null_mut::<Identifier>() }
                    as *mut Expression;
            if {
                rt::temp!(t_1, vector_Variable);
                !value.is_null()
                    && vector_Variable::empty({
                        Builder::OfType(t_1.p(), &raw const (*ctx).visible, type_);
                        t_1.live()
                    })
            } {
                value = std::ptr::null_mut::<Expression>(); // a fallback to a variable of unknown type
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut expressions,
                if !value.is_null() { value } else { CodeGen::Literal(cg, type_) },
            );
            continue;
        }
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
            &raw mut expressions,
            CodeGen::Value(cg, js_type::kUnknown, 1),
        );
    }
    vector_string_view::__Cr_emplace_back_i8_ptr_ref_i8_ptr_ref_1091_ae7ba(
        &raw mut strings,
        *(GenTemplateDecl_kParts.p() as *const *const i8)
            .add(Random::Index(r, size_of::<[*const i8; 8]>() / size_of::<*const i8>())),
    );
    let literal = Template(
        T(ctx),
        &mut rt::scoped(vector_string_view::__Cr_new_T_8c437(&raw mut strings)).0,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut expressions)).0,
    );
    if Random::Chance(r, Tunable::call(kTemplateDeclTaggedChance.p())) {
        // The tag gets the array of strings and the substituted values. A
        // generated function can throw: String.raw only, where that matters.
        let mut tag = if (*ctx).cannot_throw {
            std::ptr::null_mut::<Identifier>()
        } else {
            CodeGen::Variable(cg, js_type::kFunction)
        } as *mut Expression;
        if tag.is_null() {
            tag = Member(
                T(ctx),
                Id(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"String".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"raw".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
        }
        let tagged = Tree::New_TaggedTemplateExpression(T(ctx), -1, -1);
        (*tagged).tag = tag;
        (*tagged).quasi = literal;
        Push(
            out,
            CodeGen::Declare(
                cg,
                tagged as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"s".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        return true;
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            literal as *mut Expression,
            js_type::kString,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"s".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static GenTemplateDecl_kParts: rt::Const<[*const i8; 8]> = rt::Const::new([
    rt::EMPTY.as_ptr(),
    c"a".as_ptr(),
    c"b".as_ptr(),
    c" ".as_ptr(),
    c"foo".as_ptr(),
    c"x=".as_ptr(),
    c", ".as_ptr(),
    c"!".as_ptr(),
]);

pub static kDestructuringMinProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringMinProperties() {
    Tunable::ctor(
        kDestructuringMinProperties.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.min_properties".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest properties in an object destructuring pattern".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringMaxProperties() {
    Tunable::ctor(
        kDestructuringMaxProperties.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.max_properties".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties in an object destructuring pattern".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringMinElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringMinElements() {
    Tunable::ctor(
        kDestructuringMinElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.min_elements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest elements in an array destructuring pattern".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringMaxElements() {
    Tunable::ctor(
        kDestructuringMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.max_elements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements in an array destructuring pattern".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringDefaultChance() {
    Tunable::ctor(
        kDestructuringDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.default_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a destructured binding gets a default value".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringRestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringRestChance() {
    Tunable::ctor(
        kDestructuringRestChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.rest_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the pattern ends with a ...rest element".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringHoleChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringHoleChance() {
    Tunable::ctor(
        kDestructuringHoleChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Destructuring.hole_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an array pattern element is a hole".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDestructuringIterableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDestructuringIterableChance() {
    Tunable::ctor(kDestructuringIterableChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.Destructuring.iterable_chance".as_ptr(), __size_: 40, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that an array pattern destructures an iterable of any kind (Map, Set, generator, custom iterable) rather than an array or a string".as_ptr(), __size_: 142, _of: std::marker::PhantomData });
}

pub unsafe fn GenDestructuring(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Coin(r) {
        // let {a, b: v1, ...rest} = obj;
        let source = CodeGen::ObjectLike(cg);
        let pattern = Tree::New_ObjectPattern(t, -1, -1);
        let n = Random::Range(
            r,
            Tunable::AsInt(kDestructuringMinProperties.p()) as isize,
            Tunable::AsInt(kDestructuringMaxProperties.p()) as isize,
        ) as i32;
        for _ in 0..n {
            let mut key = CodeGen::PropertyName(cg);
            if !IsIdentifierName(key) {
                key = basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                };
            }
            let name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let p = Prop(t, key, Id(t, name) as *mut Expression);
            if Random::Chance(r, Tunable::call(kDestructuringDefaultChance.p())) {
                let ap = Tree::New_AssignmentPattern(t, -1, -1);
                (*ap).left = Id(t, name) as *mut Expression;
                (*ap).right = CodeGen::Value(cg, js_type::kUnknown, 1);
                (*p).value = ap as *mut Expression;
            }
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(&raw mut (*pattern).properties, p as *mut Node);
            GenContext::Declare(ctx, name, js_type::kUnknown, false);
        }
        if Random::Chance(r, Tunable::call(kDestructuringRestChance.p())) {
            let rest = Tree::New_RestElement(t, -1, -1);
            let name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rest".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            (*rest).argument = Id(t, name) as *mut Expression;
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut (*pattern).properties,
                &raw mut (*rest).base.base,
            );
            GenContext::Declare(ctx, name, js_type::kObject, false);
        }
        let decl = Let(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            source,
        );
        (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).target =
            pattern as *mut Expression;
        Push(out, decl as *mut Statement);
    } else {
        // let [a, , b = 1, ...rest] = iterable
        let source: *mut Expression = if Random::Chance(r, Tunable::call(kDestructuringIterableChance.p())) {
            // Any iterable kind (Fuzzilli's DestructArrayGenerator takes any
            // iterable, CodeGenerators.swift:2487).
            IterableSource(ctx, cg)
        } else {
            let id = CodeGen::Variable(cg, js_type::kArray);
            if !id.is_null() {
                id as *mut Expression
            } else {
                let id2 = CodeGen::Variable(cg, js_type::kString);
                if !id2.is_null() { id2 as *mut Expression } else { CodeGen::ArrayLiteral(cg, 1) }
            }
        };
        let pattern = Tree::New_ArrayPattern(t, -1, -1);
        let n = Random::Range(
            r,
            Tunable::AsInt(kDestructuringMinElements.p()) as isize,
            Tunable::AsInt(kDestructuringMaxElements.p()) as isize,
        ) as i32;
        for _ in 0..n {
            if Random::Chance(r, Tunable::call(kDestructuringHoleChance.p())) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*pattern).elements,
                    std::ptr::null_mut::<Expression>(),
                );
                continue;
            }
            let name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            if Random::Chance(r, Tunable::call(kDestructuringDefaultChance.p())) {
                let ap = Tree::New_AssignmentPattern(t, -1, -1);
                (*ap).left = Id(t, name) as *mut Expression;
                (*ap).right = CodeGen::Value(cg, js_type::kUnknown, 1);
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*pattern).elements,
                    ap as *mut Expression,
                );
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*pattern).elements,
                    Id(t, name) as *mut Expression,
                );
            }
            GenContext::Declare(ctx, name, js_type::kUnknown, false);
        }
        if Random::Chance(r, Tunable::call(kDestructuringRestChance.p())) {
            let rest = Tree::New_RestElement(t, -1, -1);
            let name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rest".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            (*rest).argument = Id(t, name) as *mut Expression;
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut (*pattern).elements,
                rest as *mut Expression,
            );
            GenContext::Declare(ctx, name, js_type::kArray, false);
        }
        let decl = Let(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            source,
        );
        (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).target =
            pattern as *mut Expression;
        Push(out, decl as *mut Statement);
    }
    true
}

// --- functions and classes
// ------------------------------------------------------

pub static kFunctionDeclMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclMaxParams() {
    Tunable::ctor(
        kFunctionDeclMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.max_params".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the function".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclAsyncChance() {
    Tunable::ctor(
        kFunctionDeclAsyncChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.async_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the function is async".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclGeneratorChance() {
    Tunable::ctor(
        kFunctionDeclGeneratorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.generator_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.08,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the function is a generator".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclMaxStatements() {
    Tunable::ctor(
        kFunctionDeclMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.max_statements".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the function body before the optional return".as_ptr(),
            __size_: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclReturnChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclReturnChance() {
    Tunable::ctor(
        kFunctionDeclReturnChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.return_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the body ends with a return of a value".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclCallChance() {
    Tunable::ctor(
        kFunctionDeclCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.call_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the function is called right after its declaration".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclMaxCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclMaxCalls() {
    Tunable::ctor(
        kFunctionDeclMaxCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.max_calls".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most calls emitted right after the declaration".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionDeclStrictChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionDeclStrictChance() {
    Tunable::ctor(
        kFunctionDeclStrictChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionDecl.strict_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a function with simple parameters starts with a 'use strict' directive"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenFunctionDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let n = Random::Range(r, 0, Tunable::AsInt(kFunctionDeclMaxParams.p()) as isize) as i32;
    let is_async = Random::Chance(r, Tunable::call(kFunctionDeclAsyncChance.p()));
    let is_generator = Random::Chance(r, Tunable::call(kFunctionDeclGeneratorChance.p()));
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, is_async, is_generator);
    let _nested = rt::guard(nested);
    // The function may call itself.
    GenContext::Declare(nested, name, js_type::kFunction, false);
    // Typed parameters (Fuzzilli's randomParameters()): the body uses them as
    // values of their types, and the calls pass values of these types.
    let mut types = vector_JsType::new();
    let _types = rt::guard(&raw mut types);
    rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        params,
        cg,
        nested,
        n,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        &raw mut types,
    );
    let _params = rt::guard(params);
    vector_JsType::__Cr_op_assign_T_d372b(
        &raw mut (*Builder::RecordInfo((*ctx).builder, name)).parameters,
        &raw const types,
    );
    // A "use strict" directive (Fuzzilli's StrictModeFunctionGenerator,
    // CodeGenerators.swift:1703) needs a simple parameter list.
    let strict = !(*ctx).syntax.strict
        && CodeGen::SimpleParameters(params)
        && Random::Chance(r, Tunable::call(kFunctionDeclStrictChance.p()));
    if strict {
        (*nested).syntax.strict = true;
    }
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut inner,
        nested,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kFunctionDeclMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    if Random::Chance(r, Tunable::call(kFunctionDeclReturnChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            body,
            Return(T(ctx), CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement,
        );
    }
    if strict {
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::begin(body)),
            &mut CodeGen::UseStrict(cg),
        );
    }
    let fn_ = FunctionDecl(
        T(ctx),
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        is_async,
        is_generator,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
    (*fn_).base_FunctionData.strict = strict;
    Push(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kFunction, false);
    // Use it right away most of the time.
    if Random::Chance(r, Tunable::call(kFunctionDeclCallChance.p())) {
        let calls: i32 =
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kFunctionDeclMaxCalls.p()).wrapping_sub(1), 0.5));
        for _ in 0..calls {
            let mut call = CodeGen::CallWithArguments(cg, Id(T(ctx), name) as *mut Expression, n.wrapping_add(1))
                as *mut Expression;
            if is_generator {
                // The call only makes the generator object. next() runs the body.
                call = CallMethod(
                    T(ctx),
                    call,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"next".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression;
            }
            Push(out, CodeGen::Stmt(cg, call));
        }
    }
    true
}

pub unsafe fn GenArrowDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let mut types = vector_JsType::new();
    let _types = rt::guard(&raw mut types);
    let fn_ = CodeGen::FunctionValue(cg, (*ctx).depth, &raw mut types);
    Push(
        out,
        CodeGen::Declare(
            cg,
            fn_,
            js_type::kFunction,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    vector_JsType::__Cr_op_assign_T_d372b(
        &raw mut (*Builder::RecordInfo((*ctx).builder, LastDeclared(ctx))).parameters,
        &raw const types,
    );
    true
}

pub static kClassDeclSuperClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclSuperClassChance() {
    Tunable::ctor(
        kClassDeclSuperClassChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.super_class_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the class extends a visible class or a builtin".as_ptr(),
            __size_: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclConstructorMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclConstructorMaxParams() {
    Tunable::ctor(
        kClassDeclConstructorMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.constructor_max_params".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the constructor".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclConstructorMaxFields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclConstructorMaxFields() {
    Tunable::ctor(
        kClassDeclConstructorMaxFields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.constructor_max_fields".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most this.x = ... initializations in the constructor".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclConstructorMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclConstructorMaxStatements() {
    Tunable::ctor(
        kClassDeclConstructorMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.constructor_max_statements".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most extra statements in the constructor after the field initializations".as_ptr(),
            __size_: 72,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclManyMembersChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclManyMembersChance() {
    Tunable::ctor(
        kClassDeclManyMembersChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.many_members_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a class has many members".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclManyMembersCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclManyMembersCount() {
    Tunable::ctor(
        kClassDeclManyMembersCount.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.many_members_count".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        5e01,
        1e01,
        2e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most members when the class has many".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMaxMembers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMaxMembers() {
    Tunable::ctor(
        kClassDeclMaxMembers.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.max_members".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most methods, accessors and fields besides the constructor".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclStaticChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclStaticChance() {
    Tunable::ctor(
        kClassDeclStaticChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.static_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a member is static".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMethodAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMethodAsyncChance() {
    Tunable::ctor(
        kClassDeclMethodAsyncChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.method_async_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a method is async".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMethodGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMethodGeneratorChance() {
    Tunable::ctor(
        kClassDeclMethodGeneratorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.method_generator_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a method is a generator".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMethodMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMethodMaxParams() {
    Tunable::ctor(
        kClassDeclMethodMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.method_max_params".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of a method".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMethodMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMethodMaxStatements() {
    Tunable::ctor(
        kClassDeclMethodMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.method_max_statements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in a method body before its return".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclMethodThisStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclMethodThisStoreChance() {
    Tunable::ctor(
        kClassDeclMethodThisStoreChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.method_this_store_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a method stores to this.x".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclSuperCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclSuperCallChance() {
    Tunable::ctor(
        kClassDeclSuperCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.super_call_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a method of a derived class calls a super method".as_ptr(),
            __size_: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclInstantiateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclInstantiateChance() {
    Tunable::ctor(
        kClassDeclInstantiateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.instantiate_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the class is instantiated right after its declaration".as_ptr(),
            __size_: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclInstantiateMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclInstantiateMaxArgs() {
    Tunable::ctor(
        kClassDeclInstantiateMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.instantiate_max_args".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments passed to new C(...)".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclExpressionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclExpressionChance() {
    Tunable::ctor(
        kClassDeclExpressionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.expression_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the class is a class expression bound to a const (const C = class {...})"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclStaticBlockChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclStaticBlockChance() {
    Tunable::ctor(
        kClassDeclStaticBlockChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.static_block_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the class gets a static { ... } block".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClassDeclStaticBlockMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassDeclStaticBlockMaxStatements() {
    Tunable::ctor(
        kClassDeclStaticBlockMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ClassDecl.static_block_max_statements".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the static block".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenClassDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"C".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let mut super_class: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kClassDeclSuperClassChance.p())) {
        let id = CodeGen::Variable(cg, js_type::kClass);
        if !id.is_null() {
            super_class = id as *mut Expression;
        } else if Random::Coin(r) {
            super_class = Id(
                t,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[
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
                        __size_: 10,
                    },
                )),
            ) as *mut Expression;
        }
    }
    let mut members = __Cr_vector_Node_ptr_bfb49::new();
    let _members = rt::guard(&raw mut members);
    // Plan the members first: their private names are visible in the whole
    // class body, the constructor and the static block included.
    let mut settings = ClassMemberSettings::new();
    settings.count =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kClassDeclMaxMembers.p()).wrapping_sub(1), 0.5));
    if Random::Chance(r, Tunable::call(kClassDeclManyMembersChance.p())) {
        settings.count = Random::Range(r, 10, Tunable::AsInt(kClassDeclManyMembersCount.p()) as isize) as i32;
    }
    settings.has_super_class = !super_class.is_null();
    settings.static_chance = Tunable::call(kClassDeclStaticChance.p());
    settings.method_async_chance = Tunable::call(kClassDeclMethodAsyncChance.p());
    settings.method_generator_chance = Tunable::call(kClassDeclMethodGeneratorChance.p());
    settings.method_max_params = Tunable::AsInt(kClassDeclMethodMaxParams.p());
    settings.method_max_statements = Tunable::AsInt(kClassDeclMethodMaxStatements.p());
    settings.method_this_store_chance = Tunable::call(kClassDeclMethodThisStoreChance.p());
    settings.super_call_chance = Tunable::call(kClassDeclSuperCallChance.p());
    rt::local!(plan, ClassMemberPlan);
    PlanClassMembers(plan, ctx, cg, &raw const settings);
    let _plan = rt::guard(plan);
    rt::local!(private_names, ScopedPrivateNames);
    ScopedPrivateNames::ctor(private_names, ctx, &raw const (*plan).private_names);
    let _private_names = rt::guard(private_names);
    // Constructor.
    let mut constructor_types = vector_JsType::new();
    let _constructor_types = rt::guard(&raw mut constructor_types);
    {
        rt::local!(nested, GenContext);
        GenContext::Nested(nested, ctx, true, false, false, false);
        let _nested = rt::guard(nested);
        (*nested).syntax.strict = true;
        (*nested).syntax.in_method = true;
        (*nested).syntax.in_constructor = true;
        (*nested).syntax.has_super_class = !super_class.is_null();
        (*nested).syntax.class_this = true;
        let n = Random::Range(r, 0, Tunable::AsInt(kClassDeclConstructorMaxParams.p()) as isize) as i32;
        let mut names = vector_string_view::new();
        let _names = rt::guard(&raw mut names);
        rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Parameters(
            params,
            cg,
            nested,
            n,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            &raw mut names,
            &raw mut constructor_types,
        );
        let _params = rt::guard(params);
        let mut inner = CodeGen::new(nested);
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        if !super_class.is_null() {
            // Forward the parameters, a rest parameter as a spread.
            let mut args = __Cr_vector_Expression_ptr_1a37f::new();
            let _args = rt::guard(&raw mut args);
            __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(
                &raw mut args,
                vector_string_view::size(&raw const names),
            );
            let mut i: usize = 0;
            while i < vector_string_view::size(&raw const names) {
                let mut arg = Id(t, *vector_string_view::op_index(&raw mut names, i)) as *mut Expression;
                if (**__Cr_vector_Expression_ptr_1a37f::op_index(params, i)).base.Is::<{ RestElement::kKind }>() {
                    arg = Spread(t, arg) as *mut Expression;
                }
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut args, arg);
                i = i.wrapping_add(1);
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    &raw mut inner,
                    Call(
                        t,
                        Tree::New_Super(t, -1, -1) as *mut Expression,
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
                    ) as *mut Expression,
                ),
            );
        }
        let fields: i32 = 1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kClassDeclConstructorMaxFields.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..fields {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    &raw mut inner,
                    Assign(
                        t,
                        CodeGen::Property_string_view(
                            &raw mut inner,
                            This(t) as *mut Expression,
                            CodeGen::PropertyName(&raw mut inner),
                        ),
                        CodeGen::Value(&raw mut inner, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        rt::local!(more, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            more,
            &raw mut inner,
            nested,
            Random::SmallCount(r, Tunable::AsInt(kClassDeclConstructorMaxStatements.p()), 0.5),
        );
        let _more = rt::guard(more);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(&raw mut body)),
            __Cr_vector_Statement_ptr_35b77::begin(more),
            __Cr_vector_Statement_ptr_35b77::end(more),
        );
        let constructor = Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
            false,
            false,
        );
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
            &raw mut (*constructor).base_FunctionData.params,
            params,
        );
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut members,
            ClassMethod(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"constructor".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                constructor,
                method_kind::kConstructor,
                false,
            ) as *mut Node,
        );
    }
    // Methods, accessors, fields.
    BuildClassMembers(ctx, cg, &raw const settings, plan, &raw mut members);
    if Random::Chance(r, Tunable::call(kClassDeclStaticBlockChance.p())) {
        // static { ... }: runs once when the class is defined; `this` is the
        // class. The same context as the builder computes for a static block
        // of an imported program (Builder::ContextAtSlot).
        rt::local!(nested, GenContext);
        GenContext::Nested(nested, ctx, false, false, false, false);
        let _nested_2 = rt::guard(nested);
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
        vector_string_view::__Cr_clear_b473f(&raw mut (*nested).syntax.labels);
        vector_string_view::__Cr_clear_b473f(&raw mut (*nested).syntax.loop_labels);
        let mut inner = CodeGen::new(nested);
        let block = Tree::New_StaticBlock(t, -1, -1);
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(
                t_1.p(),
                &raw mut inner,
                nested,
                1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kClassDeclStaticBlockMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut (*block).body, t_1.live());
        }
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(&raw mut members, block as *mut Node);
    }
    // Code after the class body cannot use its private names.
    ScopedPrivateNames::Restore(private_names);
    if Random::Chance(r, Tunable::call(kClassDeclExpressionChance.p())) {
        Push(
            out,
            Const(
                t,
                name,
                Class(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    super_class,
                    &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    } else {
        Push(
            out,
            ClassDecl(
                t,
                name,
                super_class,
                &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, name, js_type::kClass, true);
    vector_JsType::__Cr_op_assign_T_d372b(
        &raw mut (*Builder::RecordInfo((*ctx).builder, name)).parameters,
        &raw const constructor_types,
    );
    RecordClassKeys(ctx, name, *__Cr_vector_Statement_ptr_35b77::back(out));
    // Instantiate it, with arguments of the constructor's parameter types.
    if Random::Chance(r, Tunable::call(kClassDeclInstantiateChance.p())) {
        {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    New(t, Id(t, name) as *mut Expression, {
                        if vector_JsType::empty(&raw const constructor_types) {
                            CodeGen::Arguments_i32(t_2.p(), cg, 0, Tunable::AsInt(kClassDeclInstantiateMaxArgs.p()));
                        } else {
                            CodeGen::ArgumentsFor(t_2.p(), cg, &raw const constructor_types);
                        }
                        t_2.live()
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
    }
    true
}

pub static kIifeAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIifeAsyncChance() {
    Tunable::ctor(
        kIifeAsyncChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Iife.async_chance".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the IIFE is async".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIifeMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIifeMaxStatements() {
    Tunable::ctor(
        kIifeMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Iife.max_statements".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the IIFE body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenIife(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let is_async = Random::Chance(r, Tunable::call(kIifeAsyncChance.p()));
    let is_arrow = Random::Coin(r);
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, is_arrow, is_async, false);
    let _nested = rt::guard(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut inner,
        nested,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIifeMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    let fn_: *mut Expression = if is_arrow {
        Arrow(
            T(ctx),
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            is_async,
        ) as *mut Expression
    } else {
        Function(
            T(ctx),
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            is_async,
            false,
        ) as *mut Expression
    };
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Call(T(ctx), fn_, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression,
        ),
    );
    true
}

// --- operations
// -----------------------------------------------------------------

pub unsafe fn GenBinaryOp(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let v = CodeGen::BinaryOperation(cg, 0);
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            Builder::GuessType_Expression_ptr(v),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenCompare(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(
        out,
        CodeGen::Declare(
            cg,
            CodeGen::Comparison(cg, 0),
            js_type::kBoolean,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"b".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenUnaryOp(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let v = CodeGen::UnaryOperation(cg, 0);
    if (*v).base.Is::<{ UpdateExpression::kKind }>()
        || ((*v).base.Is::<{ UnaryExpression::kKind }>()
            && (*Node::Cast::<UnaryExpression>(v as *mut Node)).op == unary_op::kDelete)
    {
        Push(out, CodeGen::Stmt(cg, v));
        return true;
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            Builder::GuessType_Expression_ptr(v),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenUpdate(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let mut target = CodeGen::MutableVariable(cg, js_type::kNumber) as *mut Expression;
    if target.is_null() {
        target = CodeGen::Target(cg);
    }
    if (*target).base.Is::<{ Identifier::kKind }>()
        && op_eq_i8_char_traits_i8_1(
            (*Node::Cast::<Identifier>(target as *mut Node)).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arguments".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        )
    {
        return false;
    }
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Update(
                T(ctx),
                if Random::Coin(r) { update_op::kIncrement } else { update_op::kDecrement },
                Random::Coin(r),
                target,
            ) as *mut Expression,
        ),
    );
    true
}

pub static kAssignmentPlainChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAssignmentPlainChance() {
    Tunable::ctor(
        kAssignmentPlainChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Assignment.plain_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a plain = rather than a compound assignment operator".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kAssignmentNumberHintChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAssignmentNumberHintChance() {
    Tunable::ctor(
        kAssignmentNumberHintChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Assignment.number_hint_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the right-hand side of a compound assignment is generated as a number".as_ptr(),
            __size_: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenAssignment(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let target = CodeGen::Target(cg);
    let op: AssignOp = if Random::Chance(r, Tunable::call(kAssignmentPlainChance.p())) {
        assign_op::kAssign
    } else {
        CodeGen::RandomCompoundAssignOp(r)
    };
    let mut hint = js_type::kUnknown;
    if (*target).base.Is::<{ Identifier::kKind }>() {
        for v in rt::each(
            vector_Variable::begin(&raw mut (*ctx).visible).__i_,
            vector_Variable::end(&raw mut (*ctx).visible).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*v).name, (*Node::Cast::<Identifier>(target as *mut Node)).name) {
                hint = (*v).type_;
            }
        }
    }
    if op != assign_op::kAssign && Random::Chance(r, Tunable::call(kAssignmentNumberHintChance.p())) {
        hint = js_type::kNumber;
    }
    Push(out, CodeGen::Stmt(cg, Assign(T(ctx), target, CodeGen::Value(cg, hint, 0), op) as *mut Expression));
    true
}

/// `object?.name` or `object?.[key]` from a property load.
pub unsafe fn OptionalChain(t: *mut Tree, load: *mut Expression) -> *mut Expression {
    if !(*load).base.Is::<{ MemberExpression::kKind }>() {
        return load;
    }
    (*Node::Cast::<MemberExpression>(load as *mut Node)).optional = true;
    Chain(t, load) as *mut Expression
}

pub static kPropertyLoadOptionalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyLoadOptionalChance() {
    Tunable::ctor(
        kPropertyLoadOptionalChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PropertyLoad.optional_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the load is an optional chain (o?.p)".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenPropertyLoad(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let mut v = CodeGen::Property(cg, CodeGen::ObjectLike(cg));
    if Random::Chance(GenContext::rng(ctx), Tunable::call(kPropertyLoadOptionalChance.p())) {
        v = OptionalChain(T(ctx), v);
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kPropertyStoreWritableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyStoreWritableChance() {
    Tunable::ctor(kPropertyStoreWritableChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.PropertyStore.writable_chance".as_ptr(), __size_: 40, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a store to a value of known type uses a property that a store changes, for example lastIndex of a regexp or length of an array".as_ptr(), __size_: 143, _of: std::marker::PhantomData });
}

pub static kPropertyStoreKeepTypeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPropertyStoreKeepTypeChance() {
    Tunable::ctor(
        kPropertyStoreKeepTypeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PropertyStore.keep_type_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a store to a known key stores a value of the type that the key had".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenPropertyStore(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut object = CodeGen::ObjectLike(cg);
    if (*object).base.Is::<{ ObjectExpression::kKind }>() || (*object).base.Is::<{ ArrayExpression::kKind }>() {
        // Bind literals first so that the store is observable.
        let decl = CodeGen::Declare(
            cg,
            object,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"obj".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, decl);
        object = Id(
            T(ctx),
            (*Node::Cast::<Identifier>(
                (**vector_VariableDeclarator_ptr::op_index(
                    &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        ) as *mut Expression;
    }
    let mut target: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kPropertyStoreWritableChance.p())) {
        // Most properties of a builtin type are getters of its prototype.
        let mut type_ = Builder::GuessType_Expression_ptr(object);
        let id = Node::As::<Identifier, { Identifier::kKind }>(object as *mut Node);
        if !id.is_null() {
            for v in rt::each(
                vector_Variable::begin(&raw mut (*ctx).visible).__i_,
                vector_Variable::end(&raw mut (*ctx).visible).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*v).name, (*id).name) {
                    type_ = (*v).type_;
                    break;
                }
            }
        }
        let bt = Environment::ForType((*ctx).env, type_);
        if !bt.is_null() && !vector_string_view::empty(&raw const (*bt).writable) {
            target = CodeGen::Property_string_view(
                cg,
                object,
                *Random::Pick::<basic_string_view<i8, char_traits_i8>>(r, &raw const (*bt).writable),
            );
        }
    }
    if target.is_null() {
        target = CodeGen::Property(cg, object);
    }
    // A store to a known key mostly keeps the type of its value, so that the
    // field keeps its representation. Other stores generalize the field.
    // Fuzzilli: PropertyAssignmentGenerator, CodeGenerators.swift:1955.
    let mut type_ = js_type::kUnknown;
    let mut key = KnownKeyOf(ctx, target);
    if __optional_storage_base_KnownKey::__Cr_has_value_const_8f61d(&raw const key.base.base.base.base.base)
        && Random::Chance(r, Tunable::call(kPropertyStoreKeepTypeChance.p()))
    {
        type_ = (*__Cr_optional_15d95::<KnownKey>::__Cr_op_arrow_35013(&raw mut key)).type_;
    }
    let value = CodeGen::Value(cg, type_, 0);
    RecordStore(ctx, target, value);
    Push(out, CodeGen::Stmt(cg, Assign(T(ctx), target, value, assign_op::kAssign) as *mut Expression));
    true
}

pub static kElementLoadVariableKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kElementLoadVariableKeyChance() {
    Tunable::ctor(
        kElementLoadVariableKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ElementLoad.variable_key_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the index is a visible number variable rather than a generated key".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kElementLoadOptionalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kElementLoadOptionalChance() {
    Tunable::ctor(
        kElementLoadOptionalChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ElementLoad.optional_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the load is an optional chain (a?.[i])".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenElementLoad(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let id = CodeGen::Variable(cg, if Random::Coin(r) { js_type::kArray } else { js_type::kTypedArray });
    let object: *mut Expression = if !id.is_null() { id as *mut Expression } else { CodeGen::ObjectLike(cg) };
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kElementLoadVariableKeyChance.p())) {
        let id = CodeGen::Variable(cg, js_type::kNumber);
        if !id.is_null() {
            key = id as *mut Expression;
        }
    }
    if key.is_null() {
        key = CodeGen::Key(cg);
    }
    let mut load = Index(T(ctx), object, key) as *mut Expression;
    if Random::Chance(r, Tunable::call(kElementLoadOptionalChance.p())) {
        load = OptionalChain(T(ctx), load);
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            load,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kElementStoreVariableKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kElementStoreVariableKeyChance() {
    Tunable::ctor(
        kElementStoreVariableKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ElementStore.variable_key_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the index is a visible number variable rather than a generated key".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenElementStore(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let id = CodeGen::Variable(cg, if Random::Coin(r) { js_type::kArray } else { js_type::kTypedArray });
    let object: *mut Expression = if !id.is_null() {
        id as *mut Expression
    } else {
        let id2 = CodeGen::Variable(cg, js_type::kObject);
        if !id2.is_null() { id2 as *mut Expression } else { return false }
    };
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kElementStoreVariableKeyChance.p())) {
        let id = CodeGen::Variable(cg, js_type::kNumber);
        if !id.is_null() {
            key = id as *mut Expression;
        }
    }
    if key.is_null() {
        key = CodeGen::Key(cg);
    }
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Assign(
                T(ctx),
                Index(T(ctx), object, key) as *mut Expression,
                CodeGen::Value(cg, js_type::kUnknown, 0),
                assign_op::kAssign,
            ) as *mut Expression,
        ),
    );
    true
}

pub unsafe fn GenPropertyDelete(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let mut object = CodeGen::Variable(cg, js_type::kObject);
    if object.is_null() {
        object = CodeGen::Variable(cg, js_type::kArray);
    }
    if object.is_null() {
        return false;
    }
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Unary(T(ctx), unary_op::kDelete, CodeGen::Property(cg, object as *mut Expression)) as *mut Expression,
        ),
    );
    true
}

pub static kMethodCallDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallDeclareChance() {
    Tunable::ctor(
        kMethodCallDeclareChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MethodCall.declare_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size_: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kMethodCallKeyVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallKeyVariableChance() {
    Tunable::ctor(kMethodCallKeyVariableChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.MethodCall.key_variable_chance".as_ptr(), __size_: 41, _of: std::marker::PhantomData }, 0.1, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the method name goes to a const first and the call reads the method with it (o[k](...))".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kMethodCallTypedReceiverChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMethodCallTypedReceiverChance() {
    Tunable::ctor(kMethodCallTypedReceiverChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.MethodCall.typed_receiver_chance".as_ptr(), __size_: 43, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the receiver is a visible variable of a builtin type with its own methods, if there is one (Fuzzilli's MethodCallGenerator calls the methods of the receiver's type)".as_ptr(), __size_: 181, _of: std::marker::PhantomData });
}

/// The result type of `object.name(...)` in the model, or kUnknown.
pub unsafe fn MethodResultType(
    ctx: *mut GenContext,
    object: *mut Expression,
    name: basic_string_view<i8, char_traits_i8>,
) -> JsType {
    let id = Node::As::<Identifier, { Identifier::kKind }>(object as *mut Node);
    if id.is_null() {
        return js_type::kUnknown;
    }
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if !op_eq_i8_char_traits_i8_1((*v).name, (*id).name) {
            continue;
        }
        let bt = Environment::ForType((*ctx).env, (*v).type_);
        if !bt.is_null() {
            for m in rt::each(
                vector_BuiltinFunction::begin_const(&raw const (*bt).methods).__i_,
                vector_BuiltinFunction::end_const(&raw const (*bt).methods).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*m).name, name) {
                    return (*m).result;
                }
            }
        }
        break;
    }
    js_type::kUnknown
}

/// CodeGenerators.swift:2262 (MethodCallGenerator).
pub unsafe fn GenMethodCall(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut object: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kMethodCallTypedReceiverChance.p())) {
        object = CodeGen::TypedReceiver(cg) as *mut Expression;
    }
    if object.is_null() {
        object = CodeGen::ObjectLike(cg);
    }
    let call = CodeGen::MethodCall(cg, object, Builder::GuessType_Expression_ptr(object));
    let callee = Node::As::<MemberExpression, { MemberExpression::kKind }>(
        (*Node::Cast::<CallExpression>(call as *mut Node)).callee as *mut Node,
    );
    let mut result = js_type::kUnknown;
    if !callee.is_null() && !(*callee).computed {
        let id = Node::As::<Identifier, { Identifier::kKind }>((*callee).property as *mut Node);
        if !id.is_null() {
            result = MethodResultType(ctx, object, (*id).name);
        }
    }
    if !callee.is_null() && Random::Chance(r, Tunable::call(kMethodCallKeyVariableChance.p())) {
        // The name goes to a const k, and the call reads the method with o[k].
        let mut name = basic_string_view::<i8, char_traits_i8>::new();
        if !(*callee).computed {
            let id = Node::As::<Identifier, { Identifier::kKind }>((*callee).property as *mut Node);
            if !id.is_null() {
                name = (*id).name;
            }
        } else {
            let key = Node::As::<StringLiteral, { StringLiteral::kKind }>((*callee).property as *mut Node);
            if !key.is_null() {
                name = Tree::Intern(t, <basic_string<i8>>::to_string_view(&raw const (*key).value));
            }
        }
        if !name.empty() {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    Str(t, name) as *mut Expression,
                    js_type::kString,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"k".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            (*callee).property = Id(t, LastDeclared(ctx)) as *mut Expression;
            (*callee).computed = true;
        }
    }
    if Random::Chance(r, Tunable::call(kMethodCallDeclareChance.p())) {
        // The result type lets later calls use the result (an iterator of
        // m.keys(), the Temporal.Duration of d.until(x)).
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                result,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub static kFunctionCallUntypedCalleeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionCallUntypedCalleeChance() {
    Tunable::ctor(
        kFunctionCallUntypedCalleeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionCall.untyped_callee_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of calling an untyped variable when no function variable is visible".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionCallCallApplyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionCallCallApplyChance() {
    Tunable::ctor(
        kFunctionCallCallApplyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionCall.call_apply_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of f.call(thisArg, ...)/f.apply(thisArg, [...]) rather than a direct call".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kFunctionCallDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFunctionCallDeclareChance() {
    Tunable::ctor(
        kFunctionCallDeclareChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FunctionCall.declare_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size_: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenFunctionCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut callee = CodeGen::Variable(cg, js_type::kFunction);
    if callee.is_null() && Random::Chance(r, Tunable::call(kFunctionCallUntypedCalleeChance.p())) {
        callee = CodeGen::Variable(cg, js_type::kUnknown);
    }
    if callee.is_null() {
        return false;
    }
    let mut call = CodeGen::CallWithArguments(cg, callee as *mut Expression, 3) as *mut Expression;
    if Random::Chance(r, Tunable::call(kFunctionCallCallApplyChance.p())) {
        // f.call(thisArg, ...) / f.apply(thisArg, [...]), with arguments of the
        // parameter types if they are known.
        let info = Builder::InfoOf((*ctx).builder, (*callee).name);
        let mut typed = __Cr_vector_Expression_ptr_1a37f::new();
        let _typed = rt::guard(&raw mut typed);
        if !info.is_null() && !vector_JsType::empty(&raw const (*info).parameters) {
            {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                CodeGen::ArgumentsFor(t_1.p(), cg, &raw const (*info).parameters);
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut typed, t_1.live());
            }
        }
        if Random::Coin(r) {
            rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                args,
                initializer_list::<*mut Expression> {
                    __begin_: &[CodeGen::ObjectLike(cg)] as *const [*mut Expression; 1] as *const *mut Expression,
                    __size_: 1,
                },
            );
            let _args = rt::guard(args);
            if __Cr_vector_Expression_ptr_1a37f::empty(&raw const typed) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    args,
                    CodeGen::Value(cg, js_type::kUnknown, 1),
                );
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_T_542_c4e87(
                args,
                __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::end(args)),
                __Cr_vector_Expression_ptr_1a37f::begin(&raw mut typed),
                __Cr_vector_Expression_ptr_1a37f::end(&raw mut typed),
            );
            call = CallMethod(
                T(ctx),
                callee as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"call".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
            ) as *mut Expression;
        } else {
            let list: *mut Expression = {
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                if __Cr_vector_Expression_ptr_1a37f::empty(&raw const typed) {
                    CodeGen::ArrayLiteral(cg, 1)
                } else {
                    Array(T(ctx), {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_2.p(), &raw const typed);
                        t_2.live()
                    }) as *mut Expression
                }
            };
            {
                let mut t_4 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                call = CallMethod(
                    T(ctx),
                    callee as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"apply".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [CodeGen::ObjectLike(cg), list];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
    }
    if Random::Chance(r, Tunable::call(kFunctionCallDeclareChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub static kBuiltinCallDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinCallDeclareChance() {
    Tunable::ctor(
        kBuiltinCallDeclareChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinCall.declare_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the call result is bound to a variable rather than discarded".as_ptr(),
            __size_: 77,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenBuiltinCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let call = CodeGen::BuiltinCall(cg);
    if Random::Chance(r, Tunable::call(kBuiltinCallDeclareChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                Builder::GuessType_Expression_ptr(call),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub static kConstructMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructMaxArgs() {
    Tunable::ctor(
        kConstructMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Construct.max_args".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments passed to new on a visible class or function".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenConstruct(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let mut v: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Coin(r) {
        let id = CodeGen::Variable(cg, js_type::kClass);
        if !id.is_null() {
            {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                v = New(T(ctx), id as *mut Expression, {
                    CodeGen::Arguments_i32(t_1.p(), cg, 0, Tunable::AsInt(kConstructMaxArgs.p()));
                    t_1.live()
                }) as *mut Expression;
            }
        }
    }
    if v.is_null() && Random::Coin(r) {
        let id = CodeGen::Variable(cg, js_type::kFunction);
        if !id.is_null() {
            {
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                v = New(T(ctx), id as *mut Expression, {
                    CodeGen::Arguments_i32(t_2.p(), cg, 0, Tunable::AsInt(kConstructMaxArgs.p()));
                    t_2.live()
                }) as *mut Expression;
            }
        }
    }
    if v.is_null() {
        v = CodeGen::Construct(cg, js_type::kUnknown);
    }
    if v.is_null() {
        return false;
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            Builder::GuessType_Expression_ptr(v),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenTypeCheck(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let v: *mut Expression = match Random::Index(r, 4) {
        0 => Unary(T(ctx), unary_op::kTypeof, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression,
        1 => {
            let mut ctor = CodeGen::Variable(cg, js_type::kClass) as *mut Expression;
            if ctor.is_null() {
                ctor = Id(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"Object".as_ptr(),
                                c"Array".as_ptr(),
                                c"Function".as_ptr(),
                                c"Error".as_ptr(),
                                c"Map".as_ptr(),
                                c"Set".as_ptr(),
                            ] as *const [*const i8; 6] as *const *const i8,
                            __size_: 6,
                        },
                    )),
                ) as *mut Expression;
            }
            Binary(T(ctx), binary_op::kInstanceof, CodeGen::Value(cg, js_type::kUnknown, 1), ctor) as *mut Expression
        }
        2 => Binary(
            T(ctx),
            binary_op::kIn,
            if Random::Coin(r) { CodeGen::Key(cg) } else { Str(T(ctx), CodeGen::PropertyName(cg)) as *mut Expression },
            CodeGen::ObjectLike(cg),
        ) as *mut Expression,
        _ => {
            let type_str = Str(
                T(ctx),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"undefined".as_ptr(),
                            c"object".as_ptr(),
                            c"boolean".as_ptr(),
                            c"number".as_ptr(),
                            c"bigint".as_ptr(),
                            c"string".as_ptr(),
                            c"symbol".as_ptr(),
                            c"function".as_ptr(),
                        ] as *const [*const i8; 8] as *const *const i8,
                        __size_: 8,
                    },
                )),
            ) as *mut Expression;
            Binary(
                T(ctx),
                CodeGen::RandomComparisonOp(r),
                Unary(T(ctx), unary_op::kTypeof, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression,
                type_str,
            ) as *mut Expression
        }
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            Builder::GuessType_Expression_ptr(v),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"b".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kSpreadCallMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpreadCallMethodChance() {
    Tunable::ctor(kSpreadCallMethodChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.SpreadCall.method_chance".as_ptr(), __size_: 35, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the spread goes to a method call on an object (o.m(...arr), o[\"m\"](...arr)) rather than to a function call".as_ptr(), __size_: 123, _of: std::marker::PhantomData });
}

pub static kSpreadCallConstructChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpreadCallConstructChance() {
    Tunable::ctor(
        kSpreadCallConstructChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpreadCall.construct_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a function call spread is a new C(...it) of a visible class instead".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpreadCallMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpreadCallMaxArgs() {
    Tunable::ctor(
        kSpreadCallMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpreadCall.max_args".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments of a function call with spreads".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpreadCallSpreadChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpreadCallSpreadChance() {
    Tunable::ctor(
        kSpreadCallSpreadChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpreadCall.spread_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that each further argument is a spread too".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
    );
}

/// Spreads take any iterable kind: strings, Maps, Sets, typed arrays,
/// iterators and generator objects (AnyIterable), several times in one call,
/// as in Fuzzilli's *CallWithSpreadGenerator (CodeGenerators.swift:2283-2373).
pub unsafe fn GenSpreadCall(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    if Random::Chance(r, Tunable::call(kSpreadCallMethodChance.p())) {
        let object = CodeGen::ObjectLike(cg);
        let call =
            Node::Cast::<CallExpression>(
                CodeGen::MethodCall(cg, object, Builder::GuessType_Expression_ptr(object)) as *mut Node
            );
        if __Cr_vector_Expression_ptr_1a37f::empty(&raw const (*call).arguments)
            || !(**__Cr_vector_Expression_ptr_1a37f::back(&raw mut (*call).arguments))
                .base
                .Is::<{ SpreadElement::kKind }>()
        {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut (*call).arguments,
                Spread(T(ctx), AnyIterable(cg)) as *mut Expression,
            );
        }
        Push(
            out,
            CodeGen::Declare(
                cg,
                call as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        return true;
    }
    // The first spread is at a random position, the other arguments are
    // spreads or values.
    let n: i32 = 1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kSpreadCallMaxArgs.p()) as usize) as i32);
    let first = Random::Index(r, n as usize);
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    for i in 0..n {
        if i as usize == first || Random::Chance(r, Tunable::call(kSpreadCallSpreadChance.p())) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                Spread(T(ctx), AnyIterable(cg)) as *mut Expression,
            );
        } else {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                CodeGen::Value(cg, js_type::kUnknown, 1),
            );
        }
    }
    if Random::Chance(r, Tunable::call(kSpreadCallConstructChance.p())) {
        let cls = CodeGen::Variable(cg, js_type::kClass);
        if !cls.is_null() {
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                New(
                    T(ctx),
                    cls as *mut Expression,
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
                ) as *mut Expression,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"o".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                1.0,
            );
            return true;
        }
    }
    let callee = CodeGen::Callable(cg);
    Push(
        out,
        CodeGen::Declare(
            cg,
            Call(T(ctx), callee, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0)
                as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- control flow
// ---------------------------------------------------------------

pub static kCountedLoopMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCountedLoopMaxStatements() {
    Tunable::ctor(
        kCountedLoopMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.CountedLoop.max_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the loop body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCountedLoopLiteralCountChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCountedLoopLiteralCountChance() {
    Tunable::ctor(
        kCountedLoopLiteralCountChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.CountedLoop.literal_count_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the loop bound is a literal count rather than a computed number".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCountedLoopLengthChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCountedLoopLengthChance() {
    Tunable::ctor(kCountedLoopLengthChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.CountedLoop.length_chance".as_ptr(), __size_: 36, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the loop bound is the length of a visible variable (no iteration if the value has no length)".as_ptr(), __size_: 109, _of: std::marker::PhantomData });
}

pub static kCountedLoopZeroChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCountedLoopZeroChance() {
    Tunable::ctor(
        kCountedLoopZeroChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.CountedLoop.zero_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the loop bound is 0, so that the body never runs and its feedback stays empty"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

/// `v.length` for a visible variable that is not null or undefined, or
/// nullptr. An untyped variable gets `v?.length`, because it can be
/// undefined, for example a parameter without an argument.
pub unsafe fn LengthOfVariable(ctx: *mut GenContext) -> *mut Expression {
    let mut candidates = vector_const_Variable_ptr::new();
    let _candidates = rt::guard(&raw mut candidates);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if (*v).type_ == js_type::kNullish
            || (op_eq_i8_char_traits_i8_1(
                (*v).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) && !(*ctx).syntax.has_arguments)
        {
            continue;
        }
        vector_const_Variable_ptr::__Cr_push_back_T_780bf(&raw mut candidates, v);
    }
    if vector_const_Variable_ptr::empty(&raw const candidates) {
        return std::ptr::null_mut::<Expression>();
    }
    let v = *Random::Pick_83::<*const Variable>(GenContext::rng(ctx), &raw mut candidates);
    let length = Member(
        T(ctx),
        Id(T(ctx), (*v).name) as *mut Expression,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"length".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    if (*v).type_ == js_type::kUnknown { OptionalChain(T(ctx), length) } else { length }
}

pub unsafe fn GenCountedLoop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, counter, js_type::kNumber, false);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kCountedLoopMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    let mut count: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kCountedLoopLengthChance.p())) {
        count = LengthOfVariable(ctx);
    }
    if count.is_null() && Random::Chance(r, Tunable::call(kCountedLoopZeroChance.p())) {
        count = Num(T(ctx), 0.0) as *mut Expression;
    }
    if count.is_null() {
        count = if Random::Chance(r, Tunable::call(kCountedLoopLiteralCountChance.p())) {
            Num(T(ctx), LoopCount(r)) as *mut Expression
        } else {
            CodeGen::Value(cg, js_type::kNumber, 1)
        };
    }
    Push(
        out,
        CountedLoop(
            T(ctx),
            counter,
            count,
            Block(T(ctx), &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static kWhileLoopMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWhileLoopMaxStatements() {
    Tunable::ctor(
        kWhileLoopMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WhileLoop.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the loop body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWhileLoopDoWhileChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWhileLoopDoWhileChance() {
    Tunable::ctor(
        kWhileLoopDoWhileChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WhileLoop.do_while_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of do-while rather than while".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenWhileLoop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // Bounded: let n = 0; while (cond && n++ < N) { ... }
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"n".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    Push(out, Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement);
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, counter, js_type::kNumber, false);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kWhileLoopMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    let bound = Binary(
        t,
        binary_op::kLessThan,
        Update(t, update_op::kIncrement, false, Id(t, counter) as *mut Expression) as *mut Expression,
        Num(t, LoopCount(r)) as *mut Expression,
    ) as *mut Expression;
    let test: *mut Expression = if Random::Coin(r) {
        bound
    } else {
        Logical(t, logical_op::kAnd, CodeGen::Condition(cg, 1), bound) as *mut Expression
    };
    if Random::Chance(r, Tunable::call(kWhileLoopDoWhileChance.p())) {
        Push(
            out,
            DoWhile(
                t,
                Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
                test,
            ) as *mut Statement,
        );
    } else {
        Push(
            out,
            While(
                t,
                test,
                Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
            ) as *mut Statement,
        );
    }
    true
}

pub static kForOfMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfMaxStatements() {
    Tunable::ctor(
        kForOfMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOf.max_statements".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the loop body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfAwaitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfAwaitChance() {
    Tunable::ctor(
        kForOfAwaitChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOf.await_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of for await when in an async context".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfConstChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfConstChance() {
    Tunable::ctor(
        kForOfConstChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOf.const_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the loop variable is const rather than let".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenForOf(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut iterable: *mut Expression = std::ptr::null_mut::<Expression>();
    match Random::Index(r, 6) {
        0 => {
            iterable = CodeGen::Variable(cg, js_type::kArray) as *mut Expression;
        }
        1 => {
            iterable = CodeGen::Variable(cg, js_type::kString) as *mut Expression;
        }
        2 => {
            iterable =
                CodeGen::Variable(cg, if Random::Coin(r) { js_type::kMap } else { js_type::kSet }) as *mut Expression;
        }
        3 => {
            iterable = CodeGen::Variable(cg, js_type::kTypedArray) as *mut Expression;
        }
        4 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            iterable = CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Object".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::Coin(r) {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"keys".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"entries".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    }
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::ObjectLike(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression;
        }
        _ => {}
    }
    if iterable.is_null() {
        iterable = CodeGen::ArrayLiteral(cg, 1);
    }
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"e".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kUnknown, false);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kForOfMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    let is_await = (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::Chance(r, Tunable::call(kForOfAwaitChance.p()));
    Push(
        out,
        ForOf(
            t,
            if Random::Chance(r, Tunable::call(kForOfConstChance.p())) {
                variable_kind::kConst
            } else {
                variable_kind::kLet
            },
            name,
            iterable,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
            is_await,
        ) as *mut Statement,
    );
    true
}

pub static kForInMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForInMaxStatements() {
    Tunable::ctor(
        kForInMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForIn.max_statements".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the loop body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForInTouchPropertyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForInTouchPropertyChance() {
    Tunable::ctor(
        kForInTouchPropertyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForIn.touch_property_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the body starts by loading obj[k] when the object is a variable".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenForIn(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"k".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let object = CodeGen::ObjectLike(cg);
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kString, false);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kForInMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    if Random::Chance(r, Tunable::call(kForInTouchPropertyChance.p())) && (*object).base.Is::<{ Identifier::kKind }>() {
        // Touch the property inside the loop.
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::begin(body)),
            &mut CodeGen::Declare(
                &raw mut icg,
                Index(
                    t,
                    Id(t, (*Node::Cast::<Identifier>(object as *mut Node)).name) as *mut Expression,
                    Id(t, name) as *mut Expression,
                ) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    Push(
        out,
        ForIn(
            t,
            variable_kind::kLet,
            name,
            object,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static kIfElseElseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIfElseElseChance() {
    Tunable::ctor(
        kIfElseElseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IfElse.else_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the if has an else branch".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenIfElse(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    rt::local!(consequent, __Cr_vector_Statement_ptr_35b77);
    InnerBody(consequent, ctx, cg, false, false, Tunable::AsInt(kInnerBodyMaxStatements.p()));
    let _consequent = rt::guard(consequent);
    let mut alternate: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::Chance(r, Tunable::call(kIfElseElseChance.p())) {
        rt::local!(alt, __Cr_vector_Statement_ptr_35b77);
        InnerBody(alt, ctx, cg, false, false, Tunable::AsInt(kInnerBodyMaxStatements.p()));
        let _alt = rt::guard(alt);
        alternate =
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(alt)).0) as *mut Statement;
    }
    Push(
        out,
        If(
            t,
            CodeGen::Condition(cg, 0),
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(consequent)).0)
                as *mut Statement,
            alternate,
        ) as *mut Statement,
    );
    true
}

pub static kSwitchMaxCases: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSwitchMaxCases() {
    Tunable::ctor(
        kSwitchMaxCases.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Switch.max_cases".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most case clauses, not counting default".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSwitchCaseMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSwitchCaseMaxStatements() {
    Tunable::ctor(
        kSwitchCaseMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Switch.case_max_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in a case or default body".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSwitchBreakChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSwitchBreakChance() {
    Tunable::ctor(
        kSwitchBreakChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Switch.break_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a case ends with break".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSwitchIntegerLabelChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSwitchIntegerLabelChance() {
    Tunable::ctor(
        kSwitchIntegerLabelChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Switch.integer_label_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a case label is an integer literal rather than an arbitrary value".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSwitchDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSwitchDefaultChance() {
    Tunable::ctor(
        kSwitchDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Switch.default_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the switch has a default clause".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenSwitch(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let discriminant = CodeGen::Value(cg, if Random::Coin(r) { js_type::kNumber } else { js_type::kUnknown }, 0);
    let mut cases = vector_SwitchCase_ptr::new();
    let _cases = rt::guard(&raw mut cases);
    let n: i32 = 1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kSwitchMaxCases.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        rt::local!(inner, GenContext);
        GenContext::Inner(inner, ctx, false, true);
        let _inner = rt::guard(inner);
        let mut icg = CodeGen::new(inner);
        rt::local!(body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            body,
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kSwitchCaseMaxStatements.p()).wrapping_sub(1), 0.5)),
        );
        let _body = rt::guard(body);
        if Random::Chance(r, Tunable::call(kSwitchBreakChance.p())) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                body,
                Break(t, basic_string_view::<i8, char_traits_i8>::new()) as *mut Statement,
            );
        }
        vector_SwitchCase_ptr::__Cr_push_back_T_780bf(
            &raw mut cases,
            Case(
                t,
                if Random::Chance(r, Tunable::call(kSwitchIntegerLabelChance.p())) {
                    CodeGen::Integer(cg)
                } else {
                    CodeGen::Value(cg, js_type::kUnknown, 1)
                },
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            ),
        );
    }
    if Random::Chance(r, Tunable::call(kSwitchDefaultChance.p())) {
        rt::local!(inner, GenContext);
        GenContext::Inner(inner, ctx, false, true);
        let _inner_2 = rt::guard(inner);
        let mut icg = CodeGen::new(inner);
        rt::local!(body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            body,
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kSwitchCaseMaxStatements.p()).wrapping_sub(1), 0.5)),
        );
        let _body_2 = rt::guard(body);
        vector_SwitchCase_ptr::__Cr_insert_T_T_500a3(
            &raw mut cases,
            __wrap_iter::<*const *mut SwitchCase>::new_T_56(
                vector_SwitchCase_ptr::begin(&raw mut cases).__Cr_op_add_isize_const_972f5(Random::Index(
                    r,
                    vector_SwitchCase_ptr::size(&raw const cases).wrapping_add(1),
                ) as isize),
            ),
            &mut Case(
                t,
                std::ptr::null_mut::<Expression>(),
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            ),
        );
    }
    Push(
        out,
        Switch(t, discriminant, &mut rt::scoped(vector_SwitchCase_ptr::__Cr_new_T_8c437(&raw mut cases)).0)
            as *mut Statement,
    );
    true
}

pub static kTryCatchThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchThrowChance() {
    Tunable::ctor(
        kTryCatchThrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.throw_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the try block ends with a throw".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTryCatchParamChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchParamChance() {
    Tunable::ctor(
        kTryCatchParamChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.param_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the catch clause binds the exception".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTryCatchHandlerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchHandlerMaxStatements() {
    Tunable::ctor(
        kTryCatchHandlerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.handler_max_statements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the catch handler".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTryCatchFinallyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchFinallyChance() {
    Tunable::ctor(
        kTryCatchFinallyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.finally_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a finally block".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTryCatchFinallyMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchFinallyMaxStatements() {
    Tunable::ctor(
        kTryCatchFinallyMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.finally_max_statements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the finally block".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTryCatchRichHandlerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchRichHandlerChance() {
    Tunable::ctor(kTryCatchRichHandlerChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.TryCatch.rich_handler_chance".as_ptr(), __size_: 39, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the catch handler gets a full nested body (loops, and await or yield where the function allows them)".as_ptr(), __size_: 117, _of: std::marker::PhantomData });
}

pub static kTryCatchRichHandlerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryCatchRichHandlerMaxStatements() {
    Tunable::ctor(
        kTryCatchRichHandlerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TryCatch.rich_handler_max_statements".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in such a catch handler".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenTryCatch(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    rt::local!(block, __Cr_vector_Statement_ptr_35b77);
    InnerBody(block, ctx, cg, false, false, Tunable::AsInt(kInnerBodyMaxStatements.p()));
    let _block = rt::guard(block);
    if Random::Chance(r, Tunable::call(kTryCatchThrowChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            block,
            Throw(t, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Statement,
        );
    }
    let param: basic_string_view<i8, char_traits_i8> = if Random::Chance(r, Tunable::call(kTryCatchParamChance.p())) {
        Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"e".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )
    } else {
        basic_string_view::<i8, char_traits_i8>::new()
    };
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    if !param.empty() {
        GenContext::Declare(inner, param, js_type::kError, false);
    }
    let mut icg = CodeGen::new(inner);
    // The handler is a merge point of the exception edges of the try block.
    let handler_statements: i32 = if Random::Chance(r, Tunable::call(kTryCatchRichHandlerChance.p())) {
        1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kTryCatchRichHandlerMaxStatements.p()).wrapping_sub(1),
            0.5,
        ))
    } else {
        Random::SmallCount(r, Tunable::AsInt(kTryCatchHandlerMaxStatements.p()), 0.5)
    };
    rt::local!(handler, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(handler, &raw mut icg, inner, handler_statements);
    let _handler = rt::guard(handler);
    if Random::Chance(r, Tunable::call(kTryCatchFinallyChance.p())) {
        rt::local!(finalizer, __Cr_vector_Statement_ptr_35b77);
        InnerBody(finalizer, ctx, cg, false, false, Tunable::AsInt(kTryCatchFinallyMaxStatements.p()));
        let _finalizer = rt::guard(finalizer);
        Push(
            out,
            Try(
                t,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(block)).0,
                param,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(handler)).0,
                finalizer,
            ) as *mut Statement,
        );
    } else {
        Push(
            out,
            Try(
                t,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(block)).0,
                param,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(handler)).0,
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement,
        );
    }
    true
}

pub static kThrowHandlerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kThrowHandlerChance() {
    Tunable::ctor(
        kThrowHandlerChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Throw.handler_chance".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the catch handler gets statements, which can use the exception".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kThrowHandlerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kThrowHandlerMaxStatements() {
    Tunable::ctor(
        kThrowHandlerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Throw.handler_max_statements".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in such a catch handler".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenThrow(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let error = Random::Coin(r);
    let value: *mut Expression = if error {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            New(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
                                c"Error".as_ptr(),
                                c"TypeError".as_ptr(),
                                c"RangeError".as_ptr(),
                                c"SyntaxError".as_ptr(),
                            ] as *const [*const i8; 4] as *const *const i8,
                            __size_: 4,
                        },
                    )),
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::String_(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
    } else {
        CodeGen::Value(cg, js_type::kUnknown, 1)
    };
    // Only inside a try so that execution continues.
    rt::local!(block, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        block,
        initializer_list::<*mut Statement> {
            __begin_: &[Throw(t, value) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _block = rt::guard(block);
    let param = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"e".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let mut handler = __Cr_vector_Statement_ptr_35b77::new();
    let _handler = rt::guard(&raw mut handler);
    if Random::Chance(r, Tunable::call(kThrowHandlerChance.p())) {
        rt::local!(inner, GenContext);
        GenContext::Inner(inner, ctx, false, false);
        let _inner = rt::guard(inner);
        GenContext::Declare(inner, param, if error { js_type::kError } else { js_type::kUnknown }, false);
        let mut icg = CodeGen::new(inner);
        {
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(
                t_3.p(),
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kThrowHandlerMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut handler, t_3.live());
        }
    }
    Push(
        out,
        Try(
            t,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(block)).0,
            param,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut handler)).0,
            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
        ) as *mut Statement,
    );
    true
}

pub static kLabeledBlockMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledBlockMaxStatements() {
    Tunable::ctor(
        kLabeledBlockMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LabeledBlock.max_statements".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the labeled block".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenLabeledBlock(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let label = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"L".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    vector_string_view::__Cr_push_back_T_7444b(&raw mut (*inner).syntax.labels, label);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kLabeledBlockMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    if Random::Coin(r) {
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin(body).__Cr_op_add_isize_const_972f5(Random::Index(
                    r,
                    __Cr_vector_Statement_ptr_35b77::size(body).wrapping_add(1),
                ) as isize),
            ),
            &mut (If(
                t,
                CodeGen::Condition(&raw mut icg, 1),
                Break(t, label) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    } else {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(body, Break(t, label) as *mut Statement);
    }
    Push(
        out,
        Labeled(
            t,
            label,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static kReturnValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnValueChance() {
    Tunable::ctor(
        kReturnValueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Return.value_chance".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the return has a value".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kReturnConditionalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnConditionalChance() {
    Tunable::ctor(
        kReturnConditionalChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Return.conditional_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the return is guarded by an if (keeping the rest of the function reachable)"
                .as_ptr(),
            __size_: 92,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenReturn(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    // Conditional returns keep the rest of the function reachable.
    let ret_ = Return(
        T(ctx),
        if Random::Chance(r, Tunable::call(kReturnValueChance.p())) {
            CodeGen::Value(cg, js_type::kUnknown, 0)
        } else {
            std::ptr::null_mut::<Expression>()
        },
    ) as *mut Statement;
    if Random::Chance(r, Tunable::call(kReturnConditionalChance.p())) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            Push(
                out,
                If(
                    T(ctx),
                    CodeGen::Condition(cg, 0),
                    Block(T(ctx), {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_2 = [ret_];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    }) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
        }
    } else {
        Push(out, ret_);
    }
    true
}

pub static kBreakContinueLabelChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBreakContinueLabelChance() {
    Tunable::ctor(
        kBreakContinueLabelChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BreakContinue.label_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the break or continue names an enclosing label (a loop label for continue)"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) also name a label.
pub unsafe fn GenBreakContinue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // The loop labels that are still in reach.
    let mut loop_labels = vector_string_view::new();
    let _loop_labels = rt::guard(&raw mut loop_labels);
    for label in rt::values(
        vector_string_view::begin(&raw mut (*ctx).syntax.loop_labels).__i_,
        vector_string_view::end(&raw mut (*ctx).syntax.loop_labels).__i_,
    ) {
        if !__Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
            find_d83f(
                vector_string_view::begin(&raw mut (*ctx).syntax.labels),
                vector_string_view::end(&raw mut (*ctx).syntax.labels),
                &raw const label,
            ),
            vector_string_view::end(&raw mut (*ctx).syntax.labels),
        ) {
            vector_string_view::__Cr_push_back_T_7444b(&raw mut loop_labels, label);
        }
    }
    let labeled = Random::Chance(r, Tunable::call(kBreakContinueLabelChance.p()));
    let s: *mut Statement = if (*ctx).syntax.in_loop && Random::Coin(r) {
        Continue(
            t,
            if labeled && !vector_string_view::empty(&raw const loop_labels) {
                *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut loop_labels)
            } else {
                basic_string_view::<i8, char_traits_i8>::new()
            },
        ) as *mut Statement
    } else {
        Break(
            t,
            if labeled && !vector_string_view::empty(&raw const (*ctx).syntax.labels) {
                *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut (*ctx).syntax.labels)
            } else {
                basic_string_view::<i8, char_traits_i8>::new()
            },
        ) as *mut Statement
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        Push(
            out,
            If(
                t,
                CodeGen::Condition(cg, 0),
                Block(t, {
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
pub unsafe fn FunctionForJit(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    is_generator: *mut bool,
) -> *mut Identifier {
    if !is_generator.is_null() {
        *is_generator = false;
    }
    let f = CodeGen::Variable(cg, js_type::kFunction);
    if !f.is_null() {
        return f;
    }
    let mut decl = __Cr_vector_Statement_ptr_35b77::new();
    let _decl = rt::guard(&raw mut decl);
    if !GenFunctionDecl(ctx, cg, &raw mut decl) {
        return std::ptr::null_mut::<Identifier>();
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        out,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(out)),
        __Cr_vector_Statement_ptr_35b77::begin(&raw mut decl),
        __Cr_vector_Statement_ptr_35b77::end(&raw mut decl),
    );
    if !is_generator.is_null() {
        *is_generator =
            (*Node::Cast::<FunctionDeclaration>(*__Cr_vector_Statement_ptr_35b77::front(&raw mut decl) as *mut Node))
                .base_FunctionData
                .is_generator;
    }
    // The declaration registered the name as the newest visible function.
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if (*v).type_ == js_type::kFunction {
            return Id(T(ctx), (*v).name);
        }
    }
    std::ptr::null_mut::<Identifier>()
}

pub static kJitOptimizeMaxWarmupCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeMaxWarmupCalls() {
    Tunable::ctor(
        kJitOptimizeMaxWarmupCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.max_warmup_calls".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most calls between %PrepareFunctionForOptimization and the optimization request".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeTurbofanChance() {
    Tunable::ctor(
        kJitOptimizeTurbofanChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.turbofan_chance".as_ptr(),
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

pub static kJitOptimizeExtraCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeExtraCallChance() {
    Tunable::ctor(
        kJitOptimizeExtraCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.extra_call_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a second call of the optimized function".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeDeoptChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeDeoptChance() {
    Tunable::ctor(
        kJitOptimizeDeoptChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.deopt_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a %DeoptimizeFunction followed by another call".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeConstantCallerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeConstantCallerChance() {
    Tunable::ctor(kJitOptimizeConstantCallerChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitOptimize.constant_caller_chance".as_ptr(), __size_: 45, _of: std::marker::PhantomData }, 0.2, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the optimized function is a new caller passing literal arguments to the warmed-up function".as_ptr(), __size_: 107, _of: std::marker::PhantomData });
}

pub static kJitOptimizeOutlineCalleeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeOutlineCalleeChance() {
    Tunable::ctor(kJitOptimizeOutlineCalleeChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitOptimize.outline_callee_chance".as_ptr(), __size_: 44, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the optimized function is a new caller and the callee gets %NeverOptimizeFunction or %DisableEagerInlining".as_ptr(), __size_: 123, _of: std::marker::PhantomData });
}

pub static kJitOptimizeNeverOptimizeCalleeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeNeverOptimizeCalleeChance() {
    Tunable::ctor(
        kJitOptimizeNeverOptimizeCalleeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.never_optimize_callee_chance".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that an outlined callee gets %NeverOptimizeFunction rather than %DisableEagerInlining"
                    .as_ptr(),
            __size_: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeCallerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeCallerMaxStatements() {
    Tunable::ctor(
        kJitOptimizeCallerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.caller_max_statements".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the caller of an outlined callee".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeCallerPostCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeCallerPostCallChance() {
    Tunable::ctor(
        kJitOptimizeCallerPostCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.caller_post_call_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a generated caller runs statements after the inner call before returning"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizePrepareHelperChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizePrepareHelperChance() {
    Tunable::ctor(
        kJitOptimizePrepareHelperChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.prepare_helper_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that another visible function is prepared for inlining before the warm-up calls"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeArrayWarmupChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeArrayWarmupChance() {
    Tunable::ctor(kJitOptimizeArrayWarmupChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitOptimize.array_warmup_chance".as_ptr(), __size_: 42, _of: std::marker::PhantomData }, 0.2, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that each warm-up call passes a new array literal first, so that the calls see arrays of different elements kinds".as_ptr(), __size_: 125, _of: std::marker::PhantomData });
}

pub static kJitOptimizeMaxArgumentLists: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeMaxArgumentLists() {
    Tunable::ctor(
        kJitOptimizeMaxArgumentLists.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.max_argument_lists".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most different argument lists among the calls of the function to optimize".as_ptr(),
            __size_: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeWarmupReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeWarmupReuseChance() {
    Tunable::ctor(
        kJitOptimizeWarmupReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.warmup_reuse_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a warm-up call after the first one reuses an earlier argument list".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeOptimizedReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeOptimizedReuseChance() {
    Tunable::ctor(
        kJitOptimizeOptimizedReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitOptimize.optimized_reuse_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a call of the optimized function reuses an earlier argument list".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitOptimizeOtherTypesChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitOptimizeOtherTypesChance() {
    Tunable::ctor(kJitOptimizeOtherTypesChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitOptimize.other_types_chance".as_ptr(), __size_: 41, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the first call of the optimized function passes arguments of other types than the warm-up, to force a deoptimization".as_ptr(), __size_: 133, _of: std::marker::PhantomData });
}

pub unsafe fn GenJitOptimize(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let mut is_generator = false;
    let f = FunctionForJit(ctx, cg, out, &raw mut is_generator);
    if f.is_null() {
        return false;
    }
    if !__Cr_vector_Statement_ptr_35b77::empty(out) {
        // A function that FunctionForJit just declared: maybe a GC inside it.
        let decl = Node::As::<FunctionDeclaration, { FunctionDeclaration::kKind }>(
            *__Cr_vector_Statement_ptr_35b77::back(out) as *mut Node,
        );
        if !decl.is_null()
            && !(*decl).base_FunctionData.name.is_null()
            && op_eq_i8_char_traits_i8_1((*(*decl).base_FunctionData.name).name, (*f).name)
            && !(*decl).base_FunctionData.body.is_null()
        {
            MaybeInsertGcNative(ctx, cg, &raw mut (*(*decl).base_FunctionData.body).body);
        }
    }
    let mut name = (*f).name;
    let mut target_name = name;
    let constant_caller = Random::Chance(r, Tunable::call(kJitOptimizeConstantCallerChance.p()));
    let outline_callee = Random::Chance(r, Tunable::call(kJitOptimizeOutlineCalleeChance.p()));
    let wrapped_caller = constant_caller || outline_callee;
    if wrapped_caller {
        target_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"caller".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(caller_ctx, GenContext);
        GenContext::Nested(caller_ctx, ctx, true, false, false, false);
        let _caller_ctx = rt::guard(caller_ctx);
        let mut caller_cg = CodeGen::new(caller_ctx);
        let mut caller_body = __Cr_vector_Statement_ptr_35b77::new();
        let _caller_body = rt::guard(&raw mut caller_body);
        let mut inner_call: *mut Expression = if constant_caller {
            // Literal arguments, of the parameter types if they are known.
            let mut types = vector_JsType::new();
            let _types = rt::guard(&raw mut types);
            let info = Builder::InfoOf((*ctx).builder, name);
            if !info.is_null() {
                vector_JsType::__Cr_op_assign_T_d372b(&raw mut types, &raw const (*info).parameters);
            }
            if vector_JsType::empty(&raw const types) {
                vector_JsType::assign_usize_T(
                    &raw mut types,
                    1usize.wrapping_add(Random::Index(r, 3)),
                    &js_type::kUnknown,
                );
            }
            let mut args = __Cr_vector_Expression_ptr_1a37f::new();
            let _args = rt::guard(&raw mut args);
            __Cr_vector_Expression_ptr_1a37f::__Cr_reserve_usize_4df19(
                &raw mut args,
                vector_JsType::size(&raw const types),
            );
            for type_ in rt::values(vector_JsType::begin(&raw mut types).__i_, vector_JsType::end(&raw mut types).__i_)
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, CodeGen::Literal(cg, type_));
            }
            Call(
                t,
                Id(t, name) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression
        } else {
            {
                rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                CodeGen::Body(
                    t_1.p(),
                    &raw mut caller_cg,
                    caller_ctx,
                    1i32.wrapping_add(Random::SmallCount(
                        r,
                        Tunable::AsInt(kJitOptimizeCallerMaxStatements.p()).wrapping_sub(1),
                        0.5,
                    )),
                );
                __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut caller_body, t_1.live());
            }
            CodeGen::CallWithArguments(&raw mut caller_cg, Id(t, name) as *mut Expression, 3) as *mut Expression
        };
        if is_generator {
            // Without next(), the body of the generator does not run.
            inner_call = CallMethod(
                t,
                inner_call,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"next".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression;
        }
        if Random::Chance(r, Tunable::call(kJitOptimizeCallerPostCallChance.p())) {
            let res = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut caller_body,
                Let(t, res, inner_call) as *mut Statement,
            );
            GenContext::Declare(caller_ctx, res, js_type::kUnknown, false);
            rt::local!(post_body, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(
                post_body,
                &raw mut caller_cg,
                caller_ctx,
                1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kJitOptimizeCallerMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            let _post_body = rt::guard(post_body);
            for stmt in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(post_body).__i_,
                __Cr_vector_Statement_ptr_35b77::end(post_body).__i_,
            ) {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut caller_body, stmt);
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut caller_body,
                Return(t, Id(t, res) as *mut Expression) as *mut Statement,
            );
        } else {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut caller_body,
                Return(t, inner_call) as *mut Statement,
            );
        }
        MaybeInsertGcNative(ctx, cg, &raw mut caller_body);
        Push(
            out,
            FunctionDecl(
                t,
                target_name,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut caller_body)).0,
                false,
                false,
            ) as *mut Statement,
        );
        GenContext::Declare(ctx, target_name, js_type::kFunction, false);
        if outline_callee {
            // Mark the callee so that the optimized caller emits a non-inlined or
            // non-eagerly-inlined call.
            if Random::Chance(r, Tunable::call(kJitOptimizeNeverOptimizeCalleeChance.p())) {
                {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            Native(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"NeverOptimizeFunction".as_ptr(),
                                    __size_: 21,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_2.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_3 = [Id(t, name) as *mut Expression];
                                                &raw const t_3
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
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
                    let mut t_5 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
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
                                        t_4.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_5 = [Id(t, name) as *mut Expression];
                                                &raw const t_5
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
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
                                    __data_: c"DisableEagerInlining".as_ptr(),
                                    __size_: 20,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_6.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_7 = [Id(t, name) as *mut Expression];
                                                &raw const t_7
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
            }
        } else {
            // The callee gets feedback too, so that the caller can inline it.
            {
                let mut t_9 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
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
                                    t_8.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_9 = [Id(t, name) as *mut Expression];
                                            &raw const t_9
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_8.live()
                            },
                        ) as *mut Expression,
                    ),
                );
            }
        }
    } else if Random::Chance(r, Tunable::call(kJitOptimizePrepareHelperChance.p())) {
        let mut helpers = vector_string_view::new();
        let _helpers = rt::guard(&raw mut helpers);
        for v in rt::each(
            vector_Variable::begin(&raw mut (*ctx).visible).__i_,
            vector_Variable::end(&raw mut (*ctx).visible).__i_,
        ) {
            if (*v).type_ == js_type::kFunction && !op_eq_i8_char_traits_i8_1((*v).name, name) {
                vector_string_view::__Cr_push_back_T_7444b(&raw mut helpers, (*v).name);
            }
        }
        if !vector_string_view::empty(&raw const helpers) {
            let helper = *vector_string_view::op_index(
                &raw mut helpers,
                Random::Index(r, vector_string_view::size(&raw const helpers)),
            );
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
                                __data_: c"PrepareFunctionForOptimization".as_ptr(),
                                __size_: 30,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_10.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_11 = [Id(t, helper) as *mut Expression];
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
            if Random::Chance(r, Tunable::call(kJitOptimizeOutlineCalleeChance.p())) {
                {
                    let mut t_13 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            Native(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"DisableEagerInlining".as_ptr(),
                                    __size_: 20,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_12.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_13 = [Id(t, helper) as *mut Expression];
                                                &raw const t_13
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
            }
        }
    }
    {
        let mut t_15 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_14, __Cr_vector_Expression_ptr_1a37f);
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
                            t_14.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_15 = [Id(t, target_name) as *mut Expression];
                                    &raw const t_15
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_14.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    let array_warmup = Random::Chance(r, Tunable::call(kJitOptimizeArrayWarmupChance.p()));
    // A call of the function to optimize. A call of a generator function also
    // runs the body up to the first yield. The calls share at most a few
    // argument lists, with the reuse probabilities of Fuzzilli's
    // chooseArgumentLists() (V8CommonProfile.swift:155-194). The optimized
    // code then sees the types of the warm-up. Sometimes only the optimized
    // call gets arguments of other types, to force a deoptimization. A new
    // list has the arguments of CallWithArguments().
    rt::local!(lists, ArgumentLists);
    {
        rt::temp!(t_16, __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f>);
        <__Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f>>::__Cr_ctor_Lambda_void_Lambda_647_ec09f(
            t_16.p(),
            GenJitOptimize_Lambda_2037 { cg, t: &raw mut t, name: &raw mut name },
        );
        ArgumentLists::ctor(lists, cg, t_16.live(), Tunable::AsInt(kJitOptimizeMaxArgumentLists.p()));
    }
    let _lists = rt::guard(lists);
    let other_types = Random::Chance(r, Tunable::call(kJitOptimizeOtherTypesChance.p()));
    let call_target = GenJitOptimize_Lambda_2040 {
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
    let warmup: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kJitOptimizeMaxWarmupCalls.p()).wrapping_sub(1), 0.5));
    for i in 0..warmup {
        Push(out, GenJitOptimize_Lambda_2040::call(&raw const call_target, true, i));
    }
    let tier: *const i8 = if Random::Chance(r, Tunable::call(kJitOptimizeTurbofanChance.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    {
        let mut t_18 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(tier), {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_18 = [Id(t, target_name) as *mut Expression];
                                &raw const t_18
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_17.live()
                }) as *mut Expression,
            ),
        );
    }
    Push(out, GenJitOptimize_Lambda_2040::call(&raw const call_target, false, 0));
    if Random::Chance(r, Tunable::call(kJitOptimizeExtraCallChance.p())) {
        Push(out, GenJitOptimize_Lambda_2040::call(&raw const call_target, false, 1));
    }
    if Random::Chance(r, Tunable::call(kJitOptimizeDeoptChance.p())) {
        {
            let mut t_20 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_19, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Native(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"DeoptimizeFunction".as_ptr(),
                            __size_: 18,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_19.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_20 = [Id(t, target_name) as *mut Expression];
                                        &raw const t_20
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_19.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
        Push(out, GenJitOptimize_Lambda_2040::call(&raw const call_target, false, 2));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitOptimize_Lambda_2037 {
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, char_traits_i8>,
}

impl GenJitOptimize_Lambda_2037 {
    #[inline]
    pub unsafe fn call(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *const Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(
            ret,
            &raw const (*CodeGen::CallWithArguments((*this).cg, Id(*(*this).t, *(*this).name) as *mut Expression, 3))
                .arguments,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitOptimize_Lambda_2040 {
    pub wrapped_caller: *const bool,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub target_name: *mut basic_string_view<i8, char_traits_i8>,
    pub lists: *mut ArgumentLists,
    pub other_types: *const bool,
    pub name: *mut basic_string_view<i8, char_traits_i8>,
    pub array_warmup: *const bool,
    pub is_generator: *mut bool,
}

impl GenJitOptimize_Lambda_2040 {
    #[inline]
    pub unsafe fn call(this: *const Self, warmup: bool, call_idx: i32) -> *mut Statement {
        if *(*this).wrapped_caller {
            return CodeGen::Stmt(
                (*this).cg,
                Call(
                    *(*this).t,
                    Id(*(*this).t, *(*this).target_name) as *mut Expression,
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression,
            );
        }
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        if warmup {
            {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                ArgumentLists::Next(
                    t_1.p(),
                    (*this).lists,
                    if call_idx == 0 { 1.0 } else { Tunable::call(kJitOptimizeWarmupReuseChance.p()) },
                );
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut args, t_1.live());
            }
        } else if call_idx == 0 && *(*this).other_types {
            {
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                ArgumentLists::OtherTypes(t_2.p(), (*this).lists);
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut args, t_2.live());
            }
        }
        if !warmup && __Cr_vector_Expression_ptr_1a37f::empty(&raw const args) {
            {
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                ArgumentLists::Next(t_3.p(), (*this).lists, Tunable::call(kJitOptimizeOptimizedReuseChance.p()));
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut args, t_3.live());
            }
        }
        let call = Call(
            *(*this).t,
            Id(*(*this).t, *(*this).name) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
        );
        if warmup && *(*this).array_warmup {
            __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
                &raw mut (*call).arguments,
                __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(
                    &raw mut (*call).arguments,
                )),
                &mut CodeGen::ArrayLiteral((*this).cg, 1),
            );
        }
        if *(*this).is_generator {
            return CodeGen::Stmt(
                (*this).cg,
                CallMethod(
                    *(*this).t,
                    call as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"next".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression,
            );
        }
        CodeGen::Stmt((*this).cg, call as *mut Expression)
    }
}

pub unsafe fn GenJitBaseline(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let f = FunctionForJit(ctx, cg, out, std::ptr::null_mut::<bool>());
    if f.is_null() {
        return false;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"CompileBaseline".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [f as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    Push(
        out,
        CodeGen::Stmt(cg, CodeGen::CallWithArguments(cg, Id(t, (*f).name) as *mut Expression, 3) as *mut Expression),
    );
    true
}

pub static kDeoptDeoptimizeFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDeoptDeoptimizeFunctionChance() {
    Tunable::ctor(
        kDeoptDeoptimizeFunctionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Deopt.deoptimize_function_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of %DeoptimizeFunction(f) rather than %NeverOptimizeFunction(f)".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenDeopt(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DeoptimizeNow".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression,
            ),
        );
        return true;
    }
    let f = CodeGen::Variable(cg, js_type::kFunction);
    if f.is_null() {
        return false;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    if Random::Chance(r, Tunable::call(kDeoptDeoptimizeFunctionChance.p())) {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"DeoptimizeFunction".as_ptr(),
                            __size_: 18,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"NeverOptimizeFunction".as_ptr(),
                            __size_: 21,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [f as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static kOsrLoopMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOsrLoopMaxStatements() {
    Tunable::ctor(
        kOsrLoopMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.OsrLoop.max_statements".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the OSR loop body".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOsrLoopMinTriggerIteration: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOsrLoopMinTriggerIteration() {
    Tunable::ctor(
        kOsrLoopMinTriggerIteration.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.OsrLoop.min_trigger_iteration".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        256.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"earliest loop iteration at which %OptimizeOsr/%BaselineOsr is requested".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOsrLoopMaxTriggerIteration: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOsrLoopMaxTriggerIteration() {
    Tunable::ctor(
        kOsrLoopMaxTriggerIteration.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.OsrLoop.max_trigger_iteration".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        5e01,
        1.0,
        256.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"latest loop iteration at which %OptimizeOsr/%BaselineOsr is requested".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kOsrLoopFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kOsrLoopFunctionChance() {
    Tunable::ctor(kOsrLoopFunctionChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.OsrLoop.function_chance".as_ptr(), __size_: 34, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the loop is in a new function that gets %PrepareFunctionForOptimization before its call".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub unsafe fn GenOsrLoop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // The loop runs here, or in a new function that gets
    // %PrepareFunctionForOptimization before its call. Then the OSR request
    // finds a function with feedback.
    let in_function = Random::Chance(r, Tunable::call(kOsrLoopFunctionChance.p()));
    rt::local!(function_ctx, GenContext);
    GenContext::Nested(function_ctx, ctx, true, false, false, false);
    let _function_ctx = rt::guard(function_ctx);
    let at: *mut GenContext = if in_function { function_ctx } else { ctx };
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, at, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, counter, js_type::kNumber, false);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kOsrLoopMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    let osr = CodeGen::Stmt(
        &raw mut icg,
        Native(
            t,
            if Random::Coin(r) {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"OptimizeOsr".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"BaselineOsr".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                }
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression,
    );
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::begin(body)),
            &mut (If(
                t,
                Binary(
                    t,
                    binary_op::kStrictEq,
                    Id(t, counter) as *mut Expression,
                    Num(
                        t,
                        Random::Range(
                            r,
                            Tunable::AsInt(kOsrLoopMinTriggerIteration.p()) as isize,
                            Tunable::AsInt(kOsrLoopMaxTriggerIteration.p()) as isize,
                        ) as f64,
                    ) as *mut Expression,
                ) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_2 = [osr];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    }
    let loop_ = CountedLoop(
        t,
        counter,
        Num(
            t,
            Random::Pick_87::<f64>(
                r,
                initializer_list::<f64> {
                    __begin_: &[5.0f64, 7.0, 10.0, 20.0, 100.0] as *const [f64; 5] as *const f64,
                    __size_: 5,
                },
            ),
        ) as *mut Expression,
        Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
    ) as *mut Statement;
    if !in_function {
        Push(out, loop_);
        return true;
    }
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_4, vector_string_view);
        let mut t_5 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        *t_4.p() = vector_string_view::new();
        Push(
            out,
            FunctionDecl(
                t,
                name,
                t_4.live(),
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_5 = [loop_];
                                &raw const t_5
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, name, js_type::kFunction, false);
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
                        __data_: c"PrepareFunctionForOptimization".as_ptr(),
                        __size_: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_7 = [Id(t, name) as *mut Expression];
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
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Call(t, Id(t, name) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                as *mut Expression,
        ),
    );
    true
}

pub static kJitTrickyIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyIterations() {
    Tunable::ctor(
        kJitTrickyIterations.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.iterations".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        5e01,
        1e01,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"iterations of each loop that calls the function".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyMaxParams() {
    Tunable::ctor(
        kJitTrickyMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.max_params".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters after the iteration count".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyMaxStatements() {
    Tunable::ctor(
        kJitTrickyMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in each part of the function body and in a gated block".as_ptr(),
            __size_: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyOneIterationChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyOneIterationChance() {
    Tunable::ctor(
        kJitTrickyOneIterationChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.one_iteration_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that gated code runs in one iteration (i === k) rather than in every m-th iteration"
                .as_ptr(),
            __size_: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyLateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyLateChance() {
    Tunable::ctor(
        kJitTrickyLateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.late_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the one iteration is among the last ones".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyLateIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyLateIterations() {
    Tunable::ctor(
        kJitTrickyLateIterations.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.late_iterations".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"number of last iterations that a late gate picks from".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyMaxModulus: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyMaxModulus() {
    Tunable::ctor(
        kJitTrickyMaxModulus.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.max_modulus".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        25.0,
        2.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest m of a gate that runs in every m-th iteration".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyCallerGateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyCallerGateChance() {
    Tunable::ctor(
        kJitTrickyCallerGateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.caller_gate_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a calling loop runs gated code too".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyOptimizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyOptimizeChance() {
    Tunable::ctor(
        kJitTrickyOptimizeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.optimize_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of an optimization request in the calling loop".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyMaxOptimizeIteration: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyMaxOptimizeIteration() {
    Tunable::ctor(
        kJitTrickyMaxOptimizeIteration.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.max_optimize_iteration".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        25.0,
        0.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"latest iteration of the optimization request".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyTurbofanChance() {
    Tunable::ctor(
        kJitTrickyTurbofanChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.turbofan_chance".as_ptr(),
            __size_: 36,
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

pub static kJitTrickyRepeatChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyRepeatChance() {
    Tunable::ctor(kJitTrickyRepeatChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitTricky.repeat_chance".as_ptr(), __size_: 34, _of: std::marker::PhantomData }, 0.7, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the calling loop runs more than once, so that a deoptimized function is optimized again".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kJitTrickyMaxRounds: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyMaxRounds() {
    Tunable::ctor(
        kJitTrickyMaxRounds.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.max_rounds".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        2.0,
        2.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most runs of a repeated calling loop".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyFinalLoopChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyFinalLoopChance() {
    Tunable::ctor(
        kJitTrickyFinalLoopChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.JitTricky.final_loop_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a last calling loop with other arguments".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kJitTrickyGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kJitTrickyGuardChance() {
    Tunable::ctor(kJitTrickyGuardChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.JitTricky.guard_chance".as_ptr(), __size_: 33, _of: std::marker::PhantomData }, 0.8, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the call in a calling loop is in a try block whose handler ends the loop, so that an exception does not end the program".as_ptr(), __size_: 136, _of: std::marker::PhantomData });
}

/// Fuzzilli's JITTrickyFunction template. A function gets the iteration count
/// of a calling loop as its first parameter, and it runs some code only in
/// some iterations. The function gets feedback without that code, and the
/// loop requests its optimization. Then the gated code runs in optimized code.
/// A repeated loop can optimize the function again after a deopt.
pub unsafe fn GenJitTricky(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let iterations = Tunable::AsInt(kJitTrickyIterations.p());
    let max_statements = Tunable::AsInt(kJitTrickyMaxStatements.p());
    let mut statements = GenJitTricky_Lambda_2232 { r, max_statements: &raw const max_statements };
    // `if (gate) { ... }`: code that runs in one iteration of `counter`
    // (often a late one) or in every m-th iteration.
    let mut gated = GenJitTricky_Lambda_2235 {
        r,
        iterations: &raw const iterations,
        t: &raw mut t,
        statements: &raw mut statements,
    };
    // The function: its parameters are the iteration count and the generated
    // parameters. Its body has generated code, a gated block, more generated
    // code and a return.
    let mut name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    GenContext::Declare(nested, counter, js_type::kNumber, false);
    let params_count = Random::Range(r, 0, Tunable::AsInt(kJitTrickyMaxParams.p()) as isize) as i32;
    let mut param_types = vector_JsType::new();
    let _param_types = rt::guard(&raw mut param_types);
    rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        params,
        cg,
        nested,
        params_count,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        &raw mut param_types,
    );
    let _params = rt::guard(params);
    __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
        params,
        __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(params)),
        &mut (Id(t, counter) as *mut Expression),
    );
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, GenJitTricky_Lambda_2232::call(&raw const statements));
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        GenJitTricky_Lambda_2235::call(&raw const gated, nested, counter),
    );
    rt::local!(rest, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(rest, &raw mut inner, nested, GenJitTricky_Lambda_2232::call(&raw const statements));
    let _rest = rt::guard(rest);
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        body,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(body)),
        __Cr_vector_Statement_ptr_35b77::begin(rest),
        __Cr_vector_Statement_ptr_35b77::end(rest),
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement,
    );
    let fn_ = FunctionDecl(
        t,
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        false,
        false,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
    Push(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kFunction, false);
    // The signature: the iteration count, then the generated parameters.
    let signature = &raw mut (*Builder::RecordInfo((*ctx).builder, name)).parameters;
    vector_JsType::__Cr_op_assign_T_fb119(
        signature,
        initializer_list::<u8> { __begin_: &[js_type::kNumber] as *const [JsType; 1] as *const JsType, __size_: 1 },
    );
    vector_JsType::__Cr_insert_T_T_T_542_c4e87(
        signature,
        __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(signature)),
        vector_JsType::begin(&raw mut param_types),
        vector_JsType::end(&raw mut param_types),
    );
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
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
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Id(t, name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    // A calling loop over the iteration count j. Its body has an optional
    // gated block, the call f(j, ...) and an optional optimization request in
    // iteration k.
    let calling_loop = GenJitTricky_Lambda_2292 {
        ctx,
        r,
        gated: &raw mut gated,
        t: &raw mut t,
        name: &raw mut name,
        param_types: &raw mut param_types,
        iterations: &raw const iterations,
    };
    let mut loop_ = GenJitTricky_Lambda_2292::call(
        &raw const calling_loop,
        Random::Chance(r, Tunable::call(kJitTrickyOptimizeChance.p())),
    );
    if Random::Chance(r, Tunable::call(kJitTrickyRepeatChance.p())) {
        let rounds = Random::Range(r, 2, Tunable::AsInt(kJitTrickyMaxRounds.p()) as isize) as i32;
        {
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            loop_ = CountedLoop(
                t,
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                Num(t, rounds as f64) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_4 = [loop_];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
            ) as *mut Statement;
        }
    }
    Push(out, loop_);
    // A last loop passes other arguments to the optimized function.
    if Random::Chance(r, Tunable::call(kJitTrickyFinalLoopChance.p())) {
        Push(out, GenJitTricky_Lambda_2292::call(&raw const calling_loop, false));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTricky_Lambda_2232 {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenJitTricky_Lambda_2232 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        1i32.wrapping_add(Random::SmallCount((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTricky_Lambda_2235 {
    pub r: *mut Random,
    pub iterations: *const i32,
    pub t: *mut *mut Tree,
    pub statements: *mut GenJitTricky_Lambda_2232,
}

impl GenJitTricky_Lambda_2235 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        at: *mut GenContext,
        counter: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Statement {
        let test: *mut Expression = if Random::Chance((*this).r, Tunable::call(kJitTrickyOneIterationChance.p())) {
            let late = Tunable::AsInt(kJitTrickyLateIterations.p()).min(*(*this).iterations);
            let k: isize = if Random::Chance((*this).r, Tunable::call(kJitTrickyLateChance.p())) {
                Random::Range(
                    (*this).r,
                    (*(*this).iterations).wrapping_sub(late) as isize,
                    (*(*this).iterations).wrapping_sub(1) as isize,
                )
            } else {
                Random::Range((*this).r, 0, (*(*this).iterations).wrapping_sub(1) as isize)
            };
            Binary(
                *(*this).t,
                binary_op::kStrictEq,
                Id(*(*this).t, counter) as *mut Expression,
                Num(*(*this).t, k as f64) as *mut Expression,
            ) as *mut Expression
        } else {
            let m = Random::Range((*this).r, 2, Tunable::AsInt(kJitTrickyMaxModulus.p()) as isize);
            Binary(
                *(*this).t,
                binary_op::kStrictEq,
                Binary(
                    *(*this).t,
                    binary_op::kMod,
                    Id(*(*this).t, counter) as *mut Expression,
                    Num(*(*this).t, m as f64) as *mut Expression,
                ) as *mut Expression,
                Num(*(*this).t, 0.0) as *mut Expression,
            ) as *mut Expression
        };
        rt::local!(block, GenContext);
        GenContext::Inner(block, at, false, false);
        let _block = rt::guard(block);
        let mut bcg = CodeGen::new(block);
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            If(
                *(*this).t,
                test,
                Block(*(*this).t, {
                    CodeGen::Body(t_1.p(), &raw mut bcg, block, GenJitTricky_Lambda_2232::call((*this).statements));
                    t_1.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenJitTricky_Lambda_2292 {
    pub ctx: *mut GenContext,
    pub r: *mut Random,
    pub gated: *mut GenJitTricky_Lambda_2235,
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, char_traits_i8>,
    pub param_types: *mut vector_JsType,
    pub iterations: *const i32,
}

impl GenJitTricky_Lambda_2292 {
    #[inline]
    pub unsafe fn call(this: *const Self, optimize: bool) -> *mut Statement {
        let loop_counter = Builder::FreshName(
            (*(*this).ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"i".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(loop_, GenContext);
        GenContext::Inner(loop_, (*this).ctx, true, false);
        let _loop = rt::guard(loop_);
        GenContext::Declare(loop_, loop_counter, js_type::kNumber, false);
        let mut lcg = CodeGen::new(loop_);
        let mut loop_body = __Cr_vector_Statement_ptr_35b77::new();
        let _loop_body = rt::guard(&raw mut loop_body);
        if Random::Chance((*this).r, Tunable::call(kJitTrickyCallerGateChance.p())) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                GenJitTricky_Lambda_2235::call((*this).gated, loop_, loop_counter),
            );
        }
        // Arguments of the parameter types: the same types in each iteration.
        let call: *mut CallExpression = {
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Call(*(*this).t, Id(*(*this).t, *(*this).name) as *mut Expression, {
                CodeGen::ArgumentsFor(t_1.p(), &raw mut lcg, (*this).param_types);
                t_1.live()
            })
        };
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(
                &raw mut (*call).arguments,
            )),
            &mut (Id(*(*this).t, loop_counter) as *mut Expression),
        );
        if Random::Chance((*this).r, Tunable::call(kJitTrickyGuardChance.p())) {
            // A function that throws once usually throws in each iteration, so
            // the handler ends the loop.
            {
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
                let mut t_5 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut loop_body,
                    Try(
                        *(*this).t,
                        {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_2.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_4 = [CodeGen::Stmt(&raw mut lcg, call as *mut Expression)];
                                        &raw const t_4
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_2.live()
                        },
                        Builder::FreshName(
                            (*(*this).ctx).builder,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"e".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_5 = [Break(*(*this).t, basic_string_view::<i8, char_traits_i8>::new())
                                            as *mut Statement];
                                        &raw const t_5
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_3.live()
                        },
                        std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                    ) as *mut Statement,
                );
            }
        } else {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                CodeGen::Stmt(&raw mut lcg, call as *mut Expression),
            );
        }
        if optimize {
            let at = Random::Range(
                (*this).r,
                0,
                Tunable::AsInt(kJitTrickyMaxOptimizeIteration.p()).min((*(*this).iterations).wrapping_sub(1)) as isize,
            );
            let tier: *const i8 = if Random::Chance((*this).r, Tunable::call(kJitTrickyTurbofanChance.p())) {
                c"OptimizeFunctionOnNextCall".as_ptr()
            } else {
                c"OptimizeMaglevOnNextCall".as_ptr()
            };
            {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                let mut t_9 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut loop_body,
                    If(
                        *(*this).t,
                        Binary(
                            *(*this).t,
                            binary_op::kStrictEq,
                            Id(*(*this).t, loop_counter) as *mut Expression,
                            Num(*(*this).t, at as f64) as *mut Expression,
                        ) as *mut Expression,
                        Block(*(*this).t, {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_6.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_9 = [CodeGen::Stmt(
                                            &raw mut lcg,
                                            Native(
                                                *(*this).t,
                                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(tier),
                                                {
                                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                        t_7.p(),
                                                        initializer_list::<*mut Expression> {
                                                            __begin_: {
                                                                t_8 =
                                                                    [Id(*(*this).t, *(*this).name) as *mut Expression];
                                                                &raw const t_8
                                                            }
                                                                as *const *mut Expression,
                                                            __size_: 1,
                                                        },
                                                    );
                                                    t_7.live()
                                                },
                                            ) as *mut Expression,
                                        )];
                                        &raw const t_9
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_6.live()
                        }) as *mut Statement,
                        std::ptr::null_mut::<Statement>(),
                    ) as *mut Statement,
                );
            }
        }
        CountedLoop(
            *(*this).t,
            loop_counter,
            Num(*(*this).t, *(*this).iterations as f64) as *mut Expression,
            Block(*(*this).t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut loop_body)).0)
                as *mut Statement,
        ) as *mut Statement
    }
}

pub static kLazyDeoptMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptMaxParams() {
    Tunable::ctor(
        kLazyDeoptMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.max_params".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters after the first parameter of the function".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptMaxStatements() {
    Tunable::ctor(
        kLazyDeoptMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements before and after the deoptimization point".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptTriggerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptTriggerMaxStatements() {
    Tunable::ctor(
        kLazyDeoptTriggerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.trigger_max_statements".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the callback or coercion hook".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptMaxWarmupCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptMaxWarmupCalls() {
    Tunable::ctor(
        kLazyDeoptMaxWarmupCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.max_warmup_calls".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most warm-up calls before the optimization request".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptMaxDepth() {
    Tunable::ctor(
        kLazyDeoptMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.max_depth".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest depth of the bounded recursion".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptDeoptimizeFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptDeoptimizeFunctionChance() {
    Tunable::ctor(
        kLazyDeoptDeoptimizeFunctionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.deoptimize_function_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of %DeoptimizeFunction rather than %DeoptimizeNow".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptGateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptGateChance() {
    Tunable::ctor(
        kLazyDeoptGateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.gate_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a counter gates the deoptimization until the optimized call".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptOutlineTriggerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptOutlineTriggerChance() {
    Tunable::ctor(
        kLazyDeoptOutlineTriggerChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.outline_trigger_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the callback gets %NeverOptimizeFunction or %DisableEagerInlining".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptArrayCallbackChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptArrayCallbackChance() {
    Tunable::ctor(
        kLazyDeoptArrayCallbackChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.array_callback_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an array method calls the callback".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptTurbofanChance() {
    Tunable::ctor(
        kLazyDeoptTurbofanChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.turbofan_chance".as_ptr(),
            __size_: 36,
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

pub static kLazyDeoptGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptGuardChance() {
    Tunable::ctor(
        kLazyDeoptGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.guard_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a top-level call is in a try statement".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptExtraCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptExtraCallChance() {
    Tunable::ctor(
        kLazyDeoptExtraCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.extra_call_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of one more call after the deoptimization".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptMaxArgumentLists: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptMaxArgumentLists() {
    Tunable::ctor(
        kLazyDeoptMaxArgumentLists.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.max_argument_lists".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most different lists of the arguments after the first one among the calls of the function"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptWarmupReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptWarmupReuseChance() {
    Tunable::ctor(
        kLazyDeoptWarmupReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.warmup_reuse_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a warm-up call after the first one reuses an earlier argument list".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kLazyDeoptOptimizedReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLazyDeoptOptimizedReuseChance() {
    Tunable::ctor(
        kLazyDeoptOptimizedReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.LazyDeopt.optimized_reuse_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a call of the optimized function reuses an earlier argument list".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's IndirectLazyDeoptFuzzer and RecursiveLazyDeoptFuzzer templates.
/// An optimized function is on the call stack when a callback, a coercion
/// hook or a bounded recursive call requests a deoptimization. The function
/// then continues in the interpreter after the call or coercion.
pub unsafe fn GenLazyDeopt(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let mut fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let warmup: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kLazyDeoptMaxWarmupCalls.p()).wrapping_sub(1), 0.5));
    let max_statements = Tunable::AsInt(kLazyDeoptMaxStatements.p());
    let statements = GenLazyDeopt_Lambda_2406 { r, max_statements: &raw const max_statements };
    let mut deopt_stmt = GenLazyDeopt_Lambda_2407 { r, t: &raw mut t, fn_name: &raw mut fn_name };
    let mode = Random::Index(r, 3) as GenLazyDeopt_Mode;
    let gated = Random::Chance(r, Tunable::call(kLazyDeoptGateChance.p()));
    let mut counter = basic_string_view::<i8, char_traits_i8>::new();
    if mode == kRecursive || gated {
        counter = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"c".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement);
        // Mark the counter constant so that generated statements do not change it.
        GenContext::Declare(ctx, counter, js_type::kNumber, true);
    }
    let gated_deopt = GenLazyDeopt_Lambda_2425 {
        deopt_stmt: &raw mut deopt_stmt,
        gated: &raw const gated,
        t: &raw mut t,
        counter: &raw mut counter,
        warmup: &raw const warmup,
    };
    let mut trig_name = basic_string_view::<i8, char_traits_i8>::new();
    let mut trig_params_count: i32 = 0;
    let mut obj_name = basic_string_view::<i8, char_traits_i8>::new();
    let mut string_coercion = false;
    let mut max_depth: isize = 0;
    if mode == kCallback {
        // A callback function that requests a deoptimization of the outer frame.
        trig_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"trig".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(trig_ctx, GenContext);
        GenContext::Nested(trig_ctx, ctx, true, false, false, false);
        let _trig_ctx = rt::guard(trig_ctx);
        trig_params_count = Random::Range(r, 0, Tunable::AsInt(kLazyDeoptMaxParams.p()) as isize) as i32;
        rt::local!(trig_params, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Parameters(
            trig_params,
            cg,
            trig_ctx,
            trig_params_count,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            std::ptr::null_mut::<vector_string_view>(),
            std::ptr::null_mut::<vector_JsType>(),
        );
        let _trig_params = rt::guard(trig_params);
        let mut trig_cg = CodeGen::new(trig_ctx);
        rt::local!(trig_body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            trig_body,
            &raw mut trig_cg,
            trig_ctx,
            Random::SmallCount(r, Tunable::AsInt(kLazyDeoptTriggerMaxStatements.p()), 0.5),
        );
        let _trig_body = rt::guard(trig_body);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            trig_body,
            GenLazyDeopt_Lambda_2425::call(&raw const gated_deopt),
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            trig_body,
            Return(t, CodeGen::Value(&raw mut trig_cg, js_type::kUnknown, 1)) as *mut Statement,
        );
        let trig_fn = FunctionDecl(
            t,
            trig_name,
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(trig_body)).0,
            false,
            false,
        );
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
            &raw mut (*trig_fn).base_FunctionData.params,
            trig_params,
        );
        Push(out, trig_fn as *mut Statement);
        GenContext::Declare(ctx, trig_name, js_type::kFunction, false);
        if Random::Chance(r, Tunable::call(kLazyDeoptOutlineTriggerChance.p())) {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Native(
                            t,
                            if Random::Coin(r) {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"NeverOptimizeFunction".as_ptr(),
                                    __size_: 21,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"DisableEagerInlining".as_ptr(),
                                    __size_: 20,
                                    _of: std::marker::PhantomData,
                                }
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_2 = [Id(t, trig_name) as *mut Expression];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                        ) as *mut Expression,
                    ),
                );
            }
        } else {
            {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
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
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_4 = [Id(t, trig_name) as *mut Expression];
                                            &raw const t_4
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_3.live()
                            },
                        ) as *mut Expression,
                    ),
                );
            }
        }
    } else if mode == kCoercion {
        // An object whose coercion method requests a deoptimization of the caller.
        obj_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, Let(t, obj_name, CodeGen::ObjectLiteral(cg, 1)) as *mut Statement);
        GenContext::Declare(ctx, obj_name, js_type::kObject, false);
        rt::local!(hook_ctx, GenContext);
        GenContext::Nested(hook_ctx, ctx, true, false, false, false);
        let _hook_ctx = rt::guard(hook_ctx);
        let mut hook_cg = CodeGen::new(hook_ctx);
        rt::local!(hook_body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            hook_body,
            &raw mut hook_cg,
            hook_ctx,
            Random::SmallCount(r, Tunable::AsInt(kLazyDeoptTriggerMaxStatements.p()), 0.5),
        );
        let _hook_body = rt::guard(hook_body);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            hook_body,
            GenLazyDeopt_Lambda_2425::call(&raw const gated_deopt),
        );
        let hook_kind = Random::Index(r, 3);
        string_coercion = hook_kind == 1;
        // Return a primitive value so that the conversion succeeds.
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            hook_body,
            Return(
                t,
                if string_coercion { CodeGen::String_(&raw mut hook_cg) } else { CodeGen::Number(&raw mut hook_cg) },
            ) as *mut Statement,
        );
        let target: *mut Expression = if hook_kind == 0 {
            Member(
                t,
                Id(t, obj_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"valueOf".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression
        } else if hook_kind == 1 {
            Member(
                t,
                Id(t, obj_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"toString".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression
        } else {
            Index(
                t,
                Id(t, obj_name) as *mut Expression,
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"toPrimitive".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
            ) as *mut Expression
        };
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    target,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(hook_body)).0,
                        false,
                        false,
                    ) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    } else {
        max_depth = Random::Range(r, 2, Tunable::AsInt(kLazyDeoptMaxDepth.p()) as isize);
    }
    // The target function: code before the trigger, the trigger, code after
    // the trigger, and a return.
    rt::local!(f_ctx, GenContext);
    GenContext::Nested(f_ctx, ctx, true, false, false, false);
    let _f_ctx = rt::guard(f_ctx);
    let mut first_param = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    GenContext::Declare(
        f_ctx,
        first_param,
        if mode == kCallback { js_type::kFunction } else { js_type::kUnknown },
        false,
    );
    let extra_params = Random::Range(r, 0, Tunable::AsInt(kLazyDeoptMaxParams.p()) as isize) as i32;
    let mut param_types = vector_JsType::new();
    let _param_types = rt::guard(&raw mut param_types);
    rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        params,
        cg,
        f_ctx,
        extra_params,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        &raw mut param_types,
    );
    let _params = rt::guard(params);
    __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
        params,
        __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(params)),
        &mut (Id(t, first_param) as *mut Expression),
    );
    let mut f_cg = CodeGen::new(f_ctx);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut f_cg, f_ctx, GenLazyDeopt_Lambda_2406::call(&raw const statements));
    let _body = rt::guard(body);
    if mode == kCallback {
        let callee = Id(t, *if !gated || Random::Coin(r) { &raw mut first_param } else { &raw mut trig_name })
            as *mut Expression;
        let call: *mut Expression = if Random::Chance(r, Tunable::call(kLazyDeoptArrayCallbackChance.p())) {
            let method = Random::Pick_87::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"map".as_ptr(),
                        c"forEach".as_ptr(),
                        c"filter".as_ptr(),
                        c"some".as_ptr(),
                        c"every".as_ptr(),
                        c"find".as_ptr(),
                        c"findIndex".as_ptr(),
                        c"flatMap".as_ptr(),
                    ] as *const [*const i8; 8] as *const *const i8,
                    __size_: 8,
                },
            );
            let arr: *mut Expression = {
                let mut t_6 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                Array(t, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_6 = [
                                    CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1),
                                    CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1),
                                ];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_5.live()
                }) as *mut Expression
            };
            {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(t, arr, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method), {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_8 = [callee];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                }) as *mut Expression
            }
        } else {
            CodeGen::CallWithArguments(&raw mut f_cg, callee, trig_params_count) as *mut Expression
        };
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            body,
            CodeGen::Declare(
                &raw mut f_cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else if mode == kCoercion {
        let operand = Id(t, first_param) as *mut Expression;
        let coerced: *mut Expression = if string_coercion {
            {
                let mut t_11 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
                rt::temp!(t_9, vector_string_view);
                let mut t_12 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_10, __Cr_vector_Expression_ptr_1a37f);
                if Random::Coin(r) {
                    Binary(t, binary_op::kAdd, operand, CodeGen::String_(&raw mut f_cg)) as *mut Expression
                } else {
                    Template(
                        t,
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_9.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_11 = [
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: rt::EMPTY.as_ptr(),
                                                __size_: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: rt::EMPTY.as_ptr(),
                                                __size_: 0,
                                                _of: std::marker::PhantomData,
                                            },
                                        ];
                                        &raw const t_11
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 2,
                                },
                            );
                            t_9.live()
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_10.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_12 = [operand];
                                        &raw const t_12
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_10.live()
                        },
                    ) as *mut Expression
                }
            }
        } else {
            match Random::Index(r, 3) {
                0 => Binary(t, CodeGen::RandomArithmeticOp(r), operand, CodeGen::Number(&raw mut f_cg))
                    as *mut Expression,
                1 => Unary(t, unary_op::kPlus, operand) as *mut Expression,
                _ => Binary(t, binary_op::kEq, operand, CodeGen::Integer(&raw mut f_cg)) as *mut Expression,
            }
        };
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            body,
            CodeGen::Declare(
                &raw mut f_cg,
                coerced,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        // Recurse while counter < max_depth, then deoptimize all active frames.
        let cond = Binary(
            t,
            binary_op::kLessThan,
            Id(t, counter) as *mut Expression,
            Num(t, max_depth as f64) as *mut Expression,
        ) as *mut Expression;
        let inc = CodeGen::Stmt(
            &raw mut f_cg,
            Assign(
                t,
                Id(t, counter) as *mut Expression,
                Binary(t, binary_op::kAdd, Id(t, counter) as *mut Expression, Num(t, 1.0) as *mut Expression)
                    as *mut Expression,
                assign_op::kAssign,
            ) as *mut Expression,
        );
        let rec_call: *mut CallExpression = {
            rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
            Call(t, Id(t, fn_name) as *mut Expression, {
                CodeGen::ArgumentsFor(t_13.p(), &raw mut f_cg, &raw const param_types);
                t_13.live()
            })
        };
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_500a3(
            &raw mut (*rec_call).arguments,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(
                &raw mut (*rec_call).arguments,
            )),
            &mut CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1),
        );
        let rec_stmt = CodeGen::Declare(
            &raw mut f_cg,
            rec_call as *mut Expression,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        if gated {
            let else_block: *mut Statement = {
                let mut t_15 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_14, __Cr_vector_Statement_ptr_35b77);
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_14.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_15 = [GenLazyDeopt_Lambda_2407::call(&raw const deopt_stmt)];
                                &raw const t_15
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_14.live()
                }) as *mut Statement
            };
            {
                let mut t_17 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_16, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    body,
                    If(
                        t,
                        cond,
                        Block(t, {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_16.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_17 = [inc, rec_stmt];
                                        &raw const t_17
                                    } as *const *mut Statement,
                                    __size_: 2,
                                },
                            );
                            t_16.live()
                        }) as *mut Statement,
                        else_block,
                    ) as *mut Statement,
                );
            }
        } else {
            {
                let mut t_19 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_18, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    body,
                    If(
                        t,
                        cond,
                        Block(t, {
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_18.p(),
                                initializer_list::<*mut Statement> {
                                    __begin_: {
                                        t_19 = [inc, rec_stmt];
                                        &raw const t_19
                                    } as *const *mut Statement,
                                    __size_: 2,
                                },
                            );
                            t_18.live()
                        }) as *mut Statement,
                        std::ptr::null_mut::<Statement>(),
                    ) as *mut Statement,
                );
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                body,
                GenLazyDeopt_Lambda_2407::call(&raw const deopt_stmt),
            );
        }
    }
    rt::local!(after, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(after, &raw mut f_cg, f_ctx, GenLazyDeopt_Lambda_2406::call(&raw const statements));
    let _after = rt::guard(after);
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        body,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(body)),
        __Cr_vector_Statement_ptr_35b77::begin(after),
        __Cr_vector_Statement_ptr_35b77::end(after),
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1)) as *mut Statement,
    );
    MaybeInsertGcNative(ctx, cg, body);
    let fn_ = FunctionDecl(
        t,
        fn_name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        false,
        false,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
    Push(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
    // The signature: the trigger (a callback or any value), then the
    // generated parameters.
    let signature = &raw mut (*Builder::RecordInfo((*ctx).builder, fn_name)).parameters;
    vector_JsType::__Cr_op_assign_T_fb119(
        signature,
        initializer_list::<u8> {
            __begin_: &[if mode == kCallback { js_type::kFunction } else { js_type::kUnknown }] as *const [JsType; 1]
                as *const JsType,
            __size_: 1,
        },
    );
    vector_JsType::__Cr_insert_T_T_T_542_c4e87(
        signature,
        __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(signature)),
        vector_JsType::begin(&raw mut param_types),
        vector_JsType::end(&raw mut param_types),
    );
    {
        let mut t_21 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_20, __Cr_vector_Expression_ptr_1a37f);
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
                            t_20.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_21 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_21
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_20.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    let guard = Random::Chance(r, Tunable::call(kLazyDeoptGuardChance.p()));
    // The arguments after the first one share a few lists, as in JitOptimize,
    // so that the optimized code sees the types of the warm-up.
    rt::local!(lists, ArgumentLists);
    {
        rt::temp!(t_22, __Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f>);
        <__Cr_function_703b7<*mut __Cr_vector_Expression_ptr_1a37f>>::__Cr_ctor_Lambda_void_Lambda_647_82c20(
            t_22.p(),
            GenLazyDeopt_Lambda_2598 { cg, param_types: &raw mut param_types },
        );
        ArgumentLists::ctor(lists, cg, t_22.live(), Tunable::AsInt(kLazyDeoptMaxArgumentLists.p()));
    }
    let _lists = rt::guard(lists);
    let mut calls: i32 = 0;
    let emit_call = GenLazyDeopt_Lambda_2601 {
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
        GenLazyDeopt_Lambda_2601::call(&raw const emit_call, false);
    }
    let tier: *const i8 = if Random::Chance(r, Tunable::call(kLazyDeoptTurbofanChance.p())) {
        c"OptimizeFunctionOnNextCall".as_ptr()
    } else {
        c"OptimizeMaglevOnNextCall".as_ptr()
    };
    {
        let mut t_24 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_23, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(tier), {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_23.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_24 = [Id(t, fn_name) as *mut Expression];
                                &raw const t_24
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_23.live()
                }) as *mut Expression,
            ),
        );
    }
    GenLazyDeopt_Lambda_2601::call(&raw const emit_call, true);
    if Random::Chance(r, Tunable::call(kLazyDeoptExtraCallChance.p())) {
        GenLazyDeopt_Lambda_2601::call(&raw const emit_call, true);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeopt_Lambda_2406 {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenLazyDeopt_Lambda_2406 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 {
        1i32.wrapping_add(Random::SmallCount((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeopt_Lambda_2407 {
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub fn_name: *mut basic_string_view<i8, char_traits_i8>,
}

impl GenLazyDeopt_Lambda_2407 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Statement {
        if Random::Chance((*this).r, Tunable::call(kLazyDeoptDeoptimizeFunctionChance.p())) {
            return {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                ExprStmt(
                    *(*this).t,
                    Native(
                        *(*this).t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"DeoptimizeFunction".as_ptr(),
                            __size_: 18,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [Id(*(*this).t, *(*this).fn_name) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                ) as *mut Statement
            };
        }
        ExprStmt(
            *(*this).t,
            Native(
                *(*this).t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"DeoptimizeNow".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression,
        ) as *mut Statement
    }
}

pub type GenLazyDeopt_Mode = u32;
pub const kCallback: GenLazyDeopt_Mode = 0;
pub const kCoercion: GenLazyDeopt_Mode = 1;
pub const kRecursive: GenLazyDeopt_Mode = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeopt_Lambda_2425 {
    pub deopt_stmt: *mut GenLazyDeopt_Lambda_2407,
    pub gated: *const bool,
    pub t: *mut *mut Tree,
    pub counter: *mut basic_string_view<i8, char_traits_i8>,
    pub warmup: *const i32,
}

impl GenLazyDeopt_Lambda_2425 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Statement {
        let d = GenLazyDeopt_Lambda_2407::call((*this).deopt_stmt);
        if !*(*this).gated {
            return d;
        }
        let inc = Update(*(*this).t, update_op::kIncrement, true, Id(*(*this).t, *(*this).counter) as *mut Expression)
            as *mut Expression;
        let test = Binary(
            *(*this).t,
            binary_op::kGreaterThanEq,
            inc,
            Num(*(*this).t, (*(*this).warmup).wrapping_add(1) as f64) as *mut Expression,
        ) as *mut Expression;
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            If(
                *(*this).t,
                test,
                Block(*(*this).t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_2 = [d];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeopt_Lambda_2598 {
    pub cg: *mut CodeGen,
    pub param_types: *mut vector_JsType,
}

impl GenLazyDeopt_Lambda_2598 {
    #[inline]
    pub unsafe fn call(ret: *mut __Cr_vector_Expression_ptr_1a37f, this: *const Self) {
        CodeGen::ArgumentsFor(ret, (*this).cg, (*this).param_types);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLazyDeopt_Lambda_2601 {
    pub mode: *const GenLazyDeopt_Mode,
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub counter: *mut basic_string_view<i8, char_traits_i8>,
    pub gated: *const bool,
    pub trig_name: *mut basic_string_view<i8, char_traits_i8>,
    pub obj_name: *mut basic_string_view<i8, char_traits_i8>,
    pub string_coercion: *mut bool,
    pub calls: *mut i32,
    pub fn_name: *mut basic_string_view<i8, char_traits_i8>,
    pub lists: *mut ArgumentLists,
    pub guard: *const bool,
    pub ctx: *mut GenContext,
}

impl GenLazyDeopt_Lambda_2601 {
    #[inline]
    pub unsafe fn call(this: *const Self, trigger_active: bool) {
        if *(*this).mode == kRecursive {
            Push(
                *(*this).out,
                CodeGen::Stmt(
                    (*this).cg,
                    Assign(
                        *(*this).t,
                        Id(*(*this).t, *(*this).counter) as *mut Expression,
                        Num(*(*this).t, 0.0) as *mut Expression,
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        let first_arg: *mut Expression = if *(*this).mode == kCallback {
            {
                rt::temp!(t_1, vector_string_view);
                if trigger_active || *(*this).gated {
                    Id(*(*this).t, *(*this).trig_name) as *mut Expression
                } else {
                    ArrowExpr(
                        *(*this).t,
                        {
                            *t_1.p() = vector_string_view::new();
                            t_1.live()
                        },
                        CodeGen::Integer((*this).cg),
                        false,
                    ) as *mut Expression
                }
            }
        } else if *(*this).mode == kCoercion {
            if trigger_active || *(*this).gated {
                Id(*(*this).t, *(*this).obj_name) as *mut Expression
            } else if *(*this).string_coercion {
                CodeGen::String_((*this).cg)
            } else {
                CodeGen::Number((*this).cg)
            }
        } else {
            CodeGen::Value((*this).cg, js_type::kUnknown, 1)
        };
        let reuse_chance: f64 = if *(*this).calls == 0 {
            1.0
        } else if trigger_active {
            Tunable::call(kLazyDeoptOptimizedReuseChance.p())
        } else {
            Tunable::call(kLazyDeoptWarmupReuseChance.p())
        };
        *(*this).calls = (*(*this).calls).wrapping_add(1);
        let call: *mut CallExpression = {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            Call(*(*this).t, Id(*(*this).t, *(*this).fn_name) as *mut Expression, {
                ArgumentLists::Next(t_2.p(), (*this).lists, reuse_chance);
                t_2.live()
            })
        };
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_d1c23(
            &raw mut (*call).arguments,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(
                &raw mut (*call).arguments,
            )),
            &raw const first_arg,
        );
        let mut stmt = CodeGen::Stmt((*this).cg, call as *mut Expression);
        if *(*this).guard {
            {
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                stmt = Try(
                    *(*this).t,
                    {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_4 = [stmt];
                                    &raw const t_4
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                    Builder::FreshName(
                        (*(*this).ctx).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"e".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    {
                        *t_5.p() = __Cr_vector_Statement_ptr_35b77::new();
                        t_5.live()
                    },
                    std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                ) as *mut Statement;
            }
        }
        Push(*(*this).out, stmt);
    }
}

pub static kNativeCallDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNativeCallDeclareChance() {
    Tunable::ctor(
        kNativeCallDeclareChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.NativeCall.declare_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the result of the %Native call is bound to a variable".as_ptr(),
            __size_: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenNativeCall(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let n = Random::Pick::<NativeFunction>(r, Environment::natives((*ctx).env));
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    // Some natives need a fixed argument shape, for example an integer offset
    // for %ConstructSlicedString (values_generators.cc).
    let shaped = NativeArgumentsFor(cg, (*n).name, &raw mut args);
    let mut i: i32 = 0;
    while i < (*n).args && !shaped {
        let mut arg: *mut Expression = std::ptr::null_mut::<Expression>();
        if (*n).arg_type != js_type::kUnknown {
            arg = CodeGen::Variable(cg, (*n).arg_type) as *mut Expression;
        }
        if arg.is_null() {
            arg = if i == 0 && (*n).arg_type == js_type::kFunction {
                CodeGen::Callable(cg)
            } else {
                CodeGen::Value(cg, (*n).arg_type, 1)
            };
        }
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut args, arg);
        i = i.wrapping_add(1);
    }
    let call =
        Native(t, (*n).name, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0)
            as *mut Expression;
    if Random::Chance(r, Tunable::call(kNativeCallDeclareChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub unsafe fn GenGc(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 5) {
        0 => {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Call(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"gc".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        1 => {
            let mut t_3 = rt::room!([*mut Node; 1]);
            rt::temp!(t_2, __Cr_vector_Node_ptr_bfb49);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Call(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"gc".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                            t_2.p(),
                                            initializer_list::<*mut Node> {
                                                __begin_: {
                                                    t_3 = [Prop(
                                                        t,
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"type".as_ptr(),
                                                            __size_: 4,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        Str(
                                                            t,
                                                            basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"minor".as_ptr(),
                                                                __size_: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                        )
                                                            as *mut Expression,
                                                    )
                                                        as *mut Node];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Node,
                                                __size_: 1,
                                            },
                                        );
                                        t_4 = [Object(t, t_2.live()) as *mut Expression];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
        2 => {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Native(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"SimulateNewspaceFull".as_ptr(),
                            __size_: 20,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        _ => {
            let mut t_7 = rt::room!([*mut Node; 1]);
            rt::temp!(t_6, __Cr_vector_Node_ptr_bfb49);
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Call(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"gc".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                            t_6.p(),
                                            initializer_list::<*mut Node> {
                                                __begin_: {
                                                    t_7 = [Prop(
                                                        t,
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"execution".as_ptr(),
                                                            __size_: 9,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        Str(
                                                            t,
                                                            basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"async".as_ptr(),
                                                                __size_: 5,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                        )
                                                            as *mut Expression,
                                                    )
                                                        as *mut Node];
                                                    &raw const t_7
                                                }
                                                    as *const *mut Node,
                                                __size_: 1,
                                            },
                                        );
                                        t_8 = [Object(t, t_6.live()) as *mut Expression];
                                        &raw const t_8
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
    }
    true
}

// --- object model games
// ---------------------------------------------------------

pub static kPrototypeSetNullChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrototypeSetNullChance() {
    Tunable::ctor(
        kPrototypeSetNullChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PrototypeSet.null_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the new prototype is null".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenPrototypeSet(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let object = CodeGen::ObjectLike(cg);
    let proto: *mut Expression = if Random::Chance(r, Tunable::call(kPrototypeSetNullChance.p())) {
        Null(t) as *mut Expression
    } else {
        CodeGen::ObjectLike(cg)
    };
    if Random::Coin(r) {
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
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
                            __data_: c"setPrototypeOf".as_ptr(),
                            __size_: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [object, proto];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 2,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
    } else {
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    Member(
                        t,
                        object,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"__proto__".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    proto,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static kDefinePropertyStringKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDefinePropertyStringKeyChance() {
    Tunable::ctor(
        kDefinePropertyStringKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DefineProperty.string_key_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the defined key is a property name string rather than a computed key".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenDefineProperty(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let object = CodeGen::ObjectLike(cg);
    let mut descriptor = __Cr_vector_Node_ptr_bfb49::new();
    let _descriptor = rt::guard(&raw mut descriptor);
    if Random::Coin(r) {
        rt::local!(nested, GenContext);
        GenContext::Nested(nested, ctx, true, false, false, false);
        let _nested = rt::guard(nested);
        let mut inner = CodeGen::new(nested);
        rt::local!(getter, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            getter,
            initializer_list::<*mut Statement> {
                __begin_: &[Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement]
                    as *const [*mut Statement; 1] as *const *mut Statement,
                __size_: 1,
            },
        );
        let _getter = rt::guard(getter);
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut descriptor,
            Prop(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"get".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                Function(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(getter)).0,
                    false,
                    false,
                ) as *mut Expression,
            ) as *mut Node,
        );
        if Random::Coin(r) {
            let p = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::local!(setter, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                setter,
                initializer_list::<*mut Statement> {
                    __begin_: &[CodeGen::Stmt(
                        &raw mut inner,
                        Assign(
                            t,
                            Member(
                                t,
                                This(t) as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"x".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            Id(t, p) as *mut Expression,
                            assign_op::kAssign,
                        ) as *mut Expression,
                    )] as *const [*mut Statement; 1] as *const *mut Statement,
                    __size_: 1,
                },
            );
            let _setter = rt::guard(setter);
            {
                let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                rt::temp!(t_1, vector_string_view);
                rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut descriptor,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"set".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        Function(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: rt::EMPTY.as_ptr(),
                                __size_: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                vector_string_view::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list_string_view {
                                        __begin_: {
                                            t_2 = [p];
                                            &raw const t_2
                                        }
                                            as *const basic_string_view<i8, char_traits_i8>,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            {
                                *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(setter);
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
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut descriptor,
            Prop(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"value".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                CodeGen::Value(cg, js_type::kUnknown, 1),
            ) as *mut Node,
        );
        if Random::Coin(r) {
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut descriptor,
                Prop(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"writable".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    CodeGen::Boolean(cg),
                ) as *mut Node,
            );
        }
    }
    if Random::Coin(r) {
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut descriptor,
            Prop(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"configurable".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                CodeGen::Boolean(cg),
            ) as *mut Node,
        );
    }
    if Random::Coin(r) {
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut descriptor,
            Prop(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"enumerable".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                CodeGen::Boolean(cg),
            ) as *mut Node,
        );
    }
    let key: *mut Expression = if Random::Chance(r, Tunable::call(kDefinePropertyStringKeyChance.p())) {
        Str(t, CodeGen::PropertyName(cg)) as *mut Expression
    } else {
        CodeGen::Key(cg)
    };
    {
        rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
        let mut t_6 = rt::room!([*mut Expression; 3]);
        rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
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
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    *t_5.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut descriptor);
                                    t_6 = [object, key, Object(t, t_5.live()) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 3,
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

pub unsafe fn GenValueOfOverride(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut object = CodeGen::Variable(cg, js_type::kObject) as *mut Expression;
    if object.is_null() {
        object = CodeGen::Variable(cg, js_type::kArray) as *mut Expression;
    }
    if object.is_null() {
        object = CodeGen::ObjectLike(cg);
    }
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, false, false);
    let _nested = rt::guard(nested);
    let mut inner = CodeGen::new(nested);
    let fn_ = ArrowExpr(
        t,
        &mut rt::scoped(vector_string_view::new()).0,
        CodeGen::Value(&raw mut inner, if Random::Coin(r) { js_type::kNumber } else { js_type::kUnknown }, 1),
        false,
    ) as *mut Expression;
    let target: *mut Expression = match Random::Index(r, 3) {
        0 => Member(
            t,
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"valueOf".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        1 => Member(
            t,
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"toString".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        _ => Index(
            t,
            object,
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"toPrimitive".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
        ) as *mut Expression,
    };
    Push(out, CodeGen::Stmt(cg, Assign(t, target, fn_, assign_op::kAssign) as *mut Expression));
    // Trigger a conversion.
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                Binary(t, if Random::Coin(r) { binary_op::kAdd } else { binary_op::kMul }, object, CodeGen::Number(cg))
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
    true
}

pub static kElementsKindMaxTransitions: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kElementsKindMaxTransitions() {
    Tunable::ctor(
        kElementsKindMaxTransitions.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ElementsKind.max_transitions".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements-kind transitions applied to the array".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenElementsKind(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut arr = CodeGen::Variable(cg, js_type::kArray);
    if arr.is_null() {
        let decl = CodeGen::Declare(
            cg,
            CodeGen::ArrayLiteral(cg, 1),
            js_type::kArray,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arr".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, decl);
        arr = Id(
            t,
            (*Node::Cast::<Identifier>(
                (**vector_VariableDeclarator_ptr::op_index(
                    &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kElementsKindMaxTransitions.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let a = Id(t, (*arr).name);
        match Random::Index(r, 9) {
            0 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"push".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_2 = [Num(t, 1.5) as *mut Expression];
                                            &raw const t_2
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                        ) as *mut Expression,
                    ),
                );
            }
            1 => {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"push".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_3.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_4 = [CodeGen::ObjectLike(cg)];
                                            &raw const t_4
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_3.live()
                            },
                        ) as *mut Expression,
                    ),
                );
            }
            2 => {
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Assign(
                            t,
                            Index(
                                t,
                                a as *mut Expression,
                                Num(
                                    t,
                                    Random::Pick_87::<f64>(
                                        r,
                                        initializer_list::<f64> {
                                            __begin_: &[10.0f64, 100.0, 1000.0, 100000.0, 4294967294.0]
                                                as *const [f64; 5]
                                                as *const f64,
                                            __size_: 5,
                                        },
                                    ),
                                ) as *mut Expression,
                            ) as *mut Expression,
                            CodeGen::Value(cg, js_type::kNumber, 1),
                            assign_op::kAssign,
                        ) as *mut Expression,
                    ),
                );
            }
            3 => {
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Assign(
                            t,
                            Member(
                                t,
                                a as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"length".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            CodeGen::Integer(cg),
                            assign_op::kAssign,
                        ) as *mut Expression,
                    ),
                );
            }
            4 => {
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                                Random::Pick_87::<*const i8>(
                                    r,
                                    initializer_list::<*const i8> {
                                        __begin_: &[
                                            c"pop".as_ptr(),
                                            c"shift".as_ptr(),
                                            c"reverse".as_ptr(),
                                            c"sort".as_ptr(),
                                        ] as *const [*const i8; 4]
                                            as *const *const i8,
                                        __size_: 4,
                                    },
                                ),
                            ),
                            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                        ) as *mut Expression,
                    ),
                );
            }
            5 => {
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Assign(
                            t,
                            Index(t, a as *mut Expression, Num(t, 0.0) as *mut Expression) as *mut Expression,
                            CodeGen::Value(cg, if Random::Coin(r) { js_type::kString } else { js_type::kNumber }, 1),
                            assign_op::kAssign,
                        ) as *mut Expression,
                    ),
                );
            }
            6 => {
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Unary(
                            t,
                            unary_op::kDelete,
                            Index(t, a as *mut Expression, CodeGen::Integer(cg)) as *mut Expression,
                        ) as *mut Expression,
                    ),
                );
            }
            7 => {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"unshift".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_5.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_6 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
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
            _ => {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Native(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"NormalizeElements".as_ptr(),
                                __size_: 17,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_7.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_8 = [a as *mut Expression];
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
        }
    }
    true
}

pub unsafe fn GenFreezeSeal(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let object = CodeGen::ObjectLike(cg);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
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
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[c"freeze".as_ptr(), c"seal".as_ptr(), c"preventExtensions".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size_: 3,
                        },
                    )),
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [object];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static kProxyDeclMaxTraps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProxyDeclMaxTraps() {
    Tunable::ctor(
        kProxyDeclMaxTraps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProxyDecl.max_traps".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most traps in the proxy handler".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kProxyDeclTrapMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kProxyDeclTrapMaxStatements() {
    Tunable::ctor(
        kProxyDeclTrapMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ProxyDecl.trap_max_statements".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in a trap body before its return".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenProxyDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let target = CodeGen::ObjectLike(cg);
    let mut handler = __Cr_vector_Node_ptr_bfb49::new();
    let _handler = rt::guard(&raw mut handler);
    let n: i32 = 1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kProxyDeclMaxTraps.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let trap = Random::Pick_87::<*const i8>(
            r,
            initializer_list::<*const i8> {
                __begin_: &[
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
                __size_: 10,
            },
        );
        let p1 = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"t".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let p2 = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"k".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(nested, GenContext);
        GenContext::Nested(nested, ctx, true, false, false, false);
        let _nested = rt::guard(nested);
        GenContext::Declare(nested, p1, js_type::kObject, false);
        GenContext::Declare(nested, p2, js_type::kUnknown, false);
        let mut inner = CodeGen::new(nested);
        rt::local!(body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            body,
            &raw mut inner,
            nested,
            Random::SmallCount(r, Tunable::AsInt(kProxyDeclTrapMaxStatements.p()), 0.5),
        );
        let _body = rt::guard(body);
        let trap_name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(trap);
        let result: *mut Expression = if op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"has".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"deleteProperty".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"defineProperty".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            Bool(t, true) as *mut Expression
        } else if op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ownKeys".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Reflect".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"ownKeys".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Id(t, p1) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
        } else if op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"getOwnPropertyDescriptor".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_4 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Reflect".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"getOwnPropertyDescriptor".as_ptr(),
                        __size_: 24,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [Id(t, p1) as *mut Expression, Id(t, p2) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        } else if op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"getPrototypeOf".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Reflect".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"getPrototypeOf".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_6 = [Id(t, p1) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression
            }
        } else if op_eq_i8_char_traits_i8_1(
            trap_name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) {
            {
                let mut t_8 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                if Random::Coin(r) {
                    CallMethod(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Reflect".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"get".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_7.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_8 = [Id(t, p1) as *mut Expression, Id(t, p2) as *mut Expression];
                                        &raw const t_8
                                    } as *const *mut Expression,
                                    __size_: 2,
                                },
                            );
                            t_7.live()
                        },
                    ) as *mut Expression
                } else {
                    CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
                }
            }
        } else {
            CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
        };
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(body, Return(t, result) as *mut Statement);
        {
            let mut t_10 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_9, vector_string_view);
            rt::temp!(t_11, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut handler,
                Method(
                    t,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(trap),
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_9.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_10 = [p1, p2];
                                        &raw const t_10
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 2,
                                },
                            );
                            t_9.live()
                        },
                        {
                            *t_11.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                            t_11.live()
                        },
                        false,
                        false,
                    ),
                ) as *mut Node,
            );
        }
    }
    {
        rt::temp!(t_13, __Cr_vector_Node_ptr_bfb49);
        let mut t_14 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Proxy".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_12.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    *t_13.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut handler);
                                    t_14 = [target, Object(t, t_13.live()) as *mut Expression];
                                    &raw const t_14
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_12.live()
                    },
                ) as *mut Expression,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"proxy".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

pub static kWithMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWithMaxStatements() {
    Tunable::ctor(
        kWithMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.With.max_statements".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the with body".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenWith(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let t = T(ctx);
    let w = Tree::New_WithStatement(t, -1, -1);
    (*w).object = CodeGen::ObjectLike(cg);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    InnerBody(body, ctx, cg, false, false, Tunable::AsInt(kWithMaxStatements.p()));
    let _body = rt::guard(body);
    (*w).body = Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement;
    Push(out, w as *mut Statement);
    true
}

pub static kShapeChangeMaxChanges: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeMaxChanges() {
    Tunable::ctor(
        kShapeChangeMaxChanges.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.max_changes".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most property additions/deletions on the object".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeAddChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeAddChance() {
    Tunable::ctor(
        kShapeChangeAddChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.add_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a change stores a property rather than deleting one".as_ptr(),
            __size_: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeHomomorphicChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeHomomorphicChance() {
    Tunable::ctor(
        kShapeChangeHomomorphicChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.homomorphic_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of building an offset-shifted object family and an optimized consumer function"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeMinObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeMinObjects() {
    Tunable::ctor(
        kShapeChangeMinObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.min_objects".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        5.0,
        2.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest objects in the offset-shifted object family".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeMaxObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeMaxObjects() {
    Tunable::ctor(
        kShapeChangeMaxObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.max_objects".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most objects in the offset-shifted object family".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeWarmupObjects: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeWarmupObjects() {
    Tunable::ctor(
        kShapeChangeWarmupObjects.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.warmup_objects".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"number of objects passed to the consumer function before the optimization request".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeConsumerMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeConsumerMaxStatements() {
    Tunable::ctor(
        kShapeChangeConsumerMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.consumer_max_statements".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the consumer function of the object family".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeTurbofanChance() {
    Tunable::ctor(kShapeChangeTurbofanChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ShapeChange.turbofan_chance".as_ptr(), __size_: 38, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the consumer function".as_ptr(), __size_: 106, _of: std::marker::PhantomData });
}

pub static kShapeChangeProtoSeqChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeProtoSeqChance() {
    Tunable::ctor(
        kShapeChangeProtoSeqChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.proto_seq_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a sequential prototype property assignment pattern followed by new".as_ptr(),
            __size_: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeProtoSeqExistingCtorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeProtoSeqExistingCtorChance() {
    Tunable::ctor(
        kShapeChangeProtoSeqExistingCtorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.proto_seq_existing_ctor_chance".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the prototype assignment sequence uses a visible function or class".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeProtoSeqMinProps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeProtoSeqMinProps() {
    Tunable::ctor(
        kShapeChangeProtoSeqMinProps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.proto_seq_min_props".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        2.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest properties assigned to the prototype in sequence".as_ptr(),
            __size_: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeProtoSeqMaxProps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeProtoSeqMaxProps() {
    Tunable::ctor(
        kShapeChangeProtoSeqMaxProps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.proto_seq_max_props".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        8.0,
        2.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most properties assigned to the prototype in sequence".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeSharedPrefixChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeSharedPrefixChance() {
    Tunable::ctor(kShapeChangeSharedPrefixChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ShapeChange.shared_prefix_chance".as_ptr(), __size_: 43, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability of four sibling objects whose property sequences share a prefix and differ in the last field".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kShapeChangeSharedPrefixLiteralChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeSharedPrefixLiteralChance() {
    Tunable::ctor(
        kShapeChangeSharedPrefixLiteralChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.shared_prefix_literal_chance".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the siblings are object literals instead of empty objects followed by stores"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kShapeChangeSharedPrefixRenameChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeSharedPrefixRenameChance() {
    Tunable::ctor(kShapeChangeSharedPrefixRenameChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ShapeChange.shared_prefix_rename_chance".as_ptr(), __size_: 50, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the last sibling adds another name instead of the same name with a value of another representation".as_ptr(), __size_: 115, _of: std::marker::PhantomData });
}

pub static kShapeChangeSharedPrefixConsumerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kShapeChangeSharedPrefixConsumerChance() {
    Tunable::ctor(
        kShapeChangeSharedPrefixConsumerChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ShapeChange.shared_prefix_consumer_chance".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a function that loads the last field of each sibling and is then optimized"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

/// A value for a field in the representation `rep`: 0 is a small integer, 1
/// a double, 2 a heap object and 3 a string.
pub unsafe fn FieldValue(ctx: *mut GenContext, cg: *mut CodeGen, rep: i32) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    match rep {
        0 => Num(t, Random::Range(r, -5, 100) as f64) as *mut Expression,
        1 => Num(t, Random::Range(r, -100, 100) as f64 + 0.5) as *mut Expression,
        2 => {
            if Random::Coin(r) {
                CodeGen::ObjectLiteral(cg, 1)
            } else {
                CodeGen::ArrayLiteral(cg, 1)
            }
        }
        _ => CodeGen::String_(cg),
    }
}

/// Fuzzilli's ObjectHierarchyGenerator (CodeGenerators.swift:3519). Four
/// objects get the property sequences (a), (a, b), (a, b, c) and (a, b, c')
/// or (a, b, d). Thus the last sibling changes the representation of the last
/// field (smi, double, object, string), or adds another name. Their maps
/// make a transition tree with a shared prefix.
pub unsafe fn SharedPrefixFamily(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    while vector_string_view::size(&raw const names) < 4 {
        let mut name = CodeGen::PropertyName(cg);
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) || !IsIdentifierName(name)
            || !__Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
                find_d83f(
                    vector_string_view::begin(&raw mut names),
                    vector_string_view::end(&raw mut names),
                    &raw const name,
                ),
                vector_string_view::end(&raw mut names),
            )
        {
            name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
        }
        vector_string_view::__Cr_push_back_T_7444b(&raw mut names, name);
    }
    // The shared values of the prefix: generated once, used by all siblings.
    let mut prefix_values = __Cr_vector_Expression_ptr_1a37f::new();
    let _prefix_values = rt::guard(&raw mut prefix_values);
    for _ in 0..2i32 {
        let mut value = CodeGen::Value(cg, js_type::kUnknown, 1);
        if !(*value).base.Is::<{ Identifier::kKind }>() && !(*value).base.Is::<{ NumericLiteral::kKind }>() {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    value,
                    Builder::GuessType_Expression_ptr(value),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            value = Id(t, LastDeclared(ctx)) as *mut Expression;
        }
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut prefix_values, value);
    }
    let rep = Random::Index(r, 4) as i32;
    let mut other_rep = Random::Index(r, 3) as i32;
    if other_rep >= rep {
        other_rep = other_rep.wrapping_add(1);
    }
    let rename = Random::Chance(r, Tunable::call(kShapeChangeSharedPrefixRenameChance.p()));
    let literals = Random::Chance(r, Tunable::call(kShapeChangeSharedPrefixLiteralChance.p()));
    let mut objects = vector_string_view::new();
    let _objects = rt::guard(&raw mut objects);
    for i in 0..4i32 {
        // Sibling i has i + 1 fields, except the last one, which has 3.
        let fields: i32 = if i < 3 { i.wrapping_add(1) } else { 3 };
        let mut props = vector_pair_string_view_Expression_ptr::new();
        let _props = rt::guard(&raw mut props);
        for k in 0..fields {
            let mut name = *vector_string_view::op_index(&raw mut names, k as usize);
            let mut value: *mut Expression = if k < 2 {
                if (**__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut prefix_values, k as usize))
                    .base
                    .Is::<{ Identifier::kKind }>()
                {
                    Id(
                        t,
                        (*Node::Cast::<Identifier>(*__Cr_vector_Expression_ptr_1a37f::op_index(
                            &raw mut prefix_values,
                            k as usize,
                        ) as *mut Node))
                        .name,
                    ) as *mut Expression
                } else {
                    Num(
                        t,
                        (*Node::Cast::<NumericLiteral>(*__Cr_vector_Expression_ptr_1a37f::op_index(
                            &raw mut prefix_values,
                            k as usize,
                        ) as *mut Node))
                        .value,
                    ) as *mut Expression
                }
            } else if i < 3 {
                FieldValue(ctx, cg, rep)
            } else if rename {
                name = *vector_string_view::op_index(&raw mut names, 3);
                FieldValue(ctx, cg, rep)
            } else {
                FieldValue(ctx, cg, other_rep)
            };
            vector_pair_string_view_Expression_ptr::__Cr_emplace_back_T_T_1091_e37cb(&raw mut props, name, value);
        }
        let obj = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        if literals {
            let mut nodes = __Cr_vector_Node_ptr_bfb49::new();
            let _nodes = rt::guard(&raw mut nodes);
            let mut begin_1 = vector_pair_string_view_Expression_ptr::begin(&raw mut props);
            let end_1 = vector_pair_string_view_Expression_ptr::end(&raw mut props);
            while !__Cr_op_eq_T_T_bc68b::<pair_string_view_Expression_ptr>(begin_1, end_1) {
                let parts = begin_1.op_deref() as *const pair_string_view_Expression_ptr;
                let mut name = __Cr_get_T_604_b0417::<basic_string_view<i8, char_traits_i8>, *mut Expression>(parts);
                let mut value = __Cr_get_T_604_94f2d::<basic_string_view<i8, char_traits_i8>, *mut Expression>(parts);
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(&raw mut nodes, Prop(t, *name, *value) as *mut Node);
                __wrap_iter::<*mut pair_string_view_Expression_ptr>::__Cr_op_inc_0be8d(&raw mut begin_1);
            }
            Push(
                out,
                Const(
                    t,
                    obj,
                    Object(t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut nodes)).0)
                        as *mut Expression,
                ) as *mut Statement,
            );
        } else {
            Push(
                out,
                Const(t, obj, Object(t, &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::new()).0) as *mut Expression)
                    as *mut Statement,
            );
            let mut begin_2 = vector_pair_string_view_Expression_ptr::begin(&raw mut props);
            let end_2 = vector_pair_string_view_Expression_ptr::end(&raw mut props);
            while !__Cr_op_eq_T_T_bc68b::<pair_string_view_Expression_ptr>(begin_2, end_2) {
                let parts_2 = begin_2.op_deref() as *const pair_string_view_Expression_ptr;
                let mut name = __Cr_get_T_604_b0417::<basic_string_view<i8, char_traits_i8>, *mut Expression>(parts_2);
                let mut value = __Cr_get_T_604_94f2d::<basic_string_view<i8, char_traits_i8>, *mut Expression>(parts_2);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        Assign(
                            t,
                            Member(t, Id(t, obj) as *mut Expression, *name) as *mut Expression,
                            *value,
                            assign_op::kAssign,
                        ) as *mut Expression,
                    ),
                );
                __wrap_iter::<*mut pair_string_view_Expression_ptr>::__Cr_op_inc_0be8d(&raw mut begin_2);
            }
        }
        GenContext::Declare(ctx, obj, js_type::kObject, true);
        vector_string_view::__Cr_push_back_T_7444b(&raw mut objects, obj);
    }
    if !Random::Chance(r, Tunable::call(kShapeChangeSharedPrefixConsumerChance.p())) {
        return;
    }
    // A load of the last field that sees all siblings, then optimized.
    let fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let param = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"o".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    {
        let mut t_3 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_1, vector_string_view);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
        vector_string_view::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list_string_view {
                __begin_: {
                    t_3 = [param];
                    &raw const t_3
                } as *const basic_string_view<i8, char_traits_i8>,
                __size_: 1,
            },
        );
        Push(
            out,
            FunctionDecl(
                t,
                fn_name,
                t_1.live(),
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_4 = [Return(
                                    t,
                                    Member(
                                        t,
                                        Id(t, param) as *mut Expression,
                                        *vector_string_view::op_index(
                                            &raw mut names,
                                            if rename { 3i32 } else { 2i32 } as usize,
                                        ),
                                    ) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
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
    let mut all = __Cr_vector_Expression_ptr_1a37f::new();
    let _all = rt::guard(&raw mut all);
    for obj in
        rt::values(vector_string_view::begin(&raw mut objects).__i_, vector_string_view::end(&raw mut objects).__i_)
    {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut all, Id(t, obj) as *mut Expression);
    }
    let elem = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"x".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
        let mut t_10 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
        let mut t_11 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_7.p(), &raw const all);
        Push(
            out,
            ForOf(
                t,
                variable_kind::kConst,
                elem,
                Array(t, t_7.live()) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_8.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_11 = [CodeGen::Stmt(
                                    cg,
                                    Call(t, Id(t, fn_name) as *mut Expression, {
                                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                            t_9.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin_: {
                                                    t_10 = [Id(t, elem) as *mut Expression];
                                                    &raw const t_10
                                                }
                                                    as *const *mut Expression,
                                                __size_: 1,
                                            },
                                        );
                                        t_9.live()
                                    }) as *mut Expression,
                                )];
                                &raw const t_11
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_8.live()
                }) as *mut Statement,
                false,
            ) as *mut Statement,
        );
    }
    {
        let mut t_13 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    if Random::Chance(r, Tunable::call(kShapeChangeTurbofanChance.p())) {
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
                            t_12.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_13 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_13
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_12.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    {
        let mut t_15 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_14, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Declare(
                cg,
                Call(t, Id(t, fn_name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_14.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_15 = [Id(
                                    t,
                                    *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut objects),
                                ) as *mut Expression];
                                &raw const t_15
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_14.live()
                }) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

pub unsafe fn GenShapeChange(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kShapeChangeSharedPrefixChance.p())) {
        SharedPrefixFamily(ctx, cg, out);
        return true;
    }
    let safe_prop = GenShapeChange_Lambda { cg };
    if Random::Chance(r, Tunable::call(kShapeChangeHomomorphicChance.p())) {
        // Several objects share one property at different offsets. A consumer
        // function warms up on a subset, optimizes, and then runs on all objects.
        let common = GenShapeChange_Lambda::call(&raw const safe_prop);
        let min_objs = Tunable::AsInt(kShapeChangeMinObjects.p());
        let max_objs = min_objs.max(Tunable::AsInt(kShapeChangeMaxObjects.p()));
        let total = Random::Range(r, min_objs as isize, max_objs as isize) as i32;
        let warmup_count = Tunable::AsInt(kShapeChangeWarmupObjects.p()).max(1).min(total.wrapping_sub(1));
        let mut objs = vector_string_view::new();
        let _objs = rt::guard(&raw mut objs);
        vector_string_view::__Cr_reserve_usize_4df19(&raw mut objs, total as usize);
        for _ in 0..total {
            let prefix = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let obj = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"o".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            {
                let mut t_2 = rt::room!([*mut Node; 1]);
                rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Node> {
                        __begin_: {
                            t_2 = [Prop(t, prefix, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Node];
                            &raw const t_2
                        } as *const *mut Node,
                        __size_: 1,
                    },
                );
                Push(out, Let(t, obj, Object(t, t_1.live()) as *mut Expression) as *mut Statement);
            }
            GenContext::Declare(ctx, obj, js_type::kObject, false);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(t, Id(t, obj) as *mut Expression, common) as *mut Expression,
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
            let suffix = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"q".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(t, Id(t, obj) as *mut Expression, suffix) as *mut Expression,
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
            vector_string_view::__Cr_push_back_T_7444b(&raw mut objs, obj);
        }
        let fn_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"f".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let param = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(f_ctx, GenContext);
        GenContext::Nested(f_ctx, ctx, true, false, false, false);
        let _f_ctx = rt::guard(f_ctx);
        GenContext::Declare(f_ctx, param, js_type::kObject, false);
        let mut f_cg = CodeGen::new(f_ctx);
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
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
        rt::local!(extra, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            extra,
            &raw mut f_cg,
            f_ctx,
            Random::SmallCount(r, Tunable::AsInt(kShapeChangeConsumerMaxStatements.p()), 0.5),
        );
        let _extra = rt::guard(extra);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(&raw mut body)),
            __Cr_vector_Statement_ptr_35b77::begin(extra),
            __Cr_vector_Statement_ptr_35b77::end(extra),
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            Return(t, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 1)) as *mut Statement,
        );
        {
            let mut t_4 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_3, vector_string_view);
            rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
            vector_string_view::__Cr_ctor_T_494ed(
                t_3.p(),
                initializer_list_string_view {
                    __begin_: {
                        t_4 = [param];
                        &raw const t_4
                    } as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 1,
                },
            );
            Push(
                out,
                FunctionDecl(
                    t,
                    fn_name,
                    t_3.live(),
                    {
                        *t_5.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                        t_5.live()
                    },
                    false,
                    false,
                ) as *mut Statement,
            );
        }
        GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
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
                            __data_: c"PrepareFunctionForOptimization".as_ptr(),
                            __size_: 30,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_6.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_7 = [Id(t, fn_name) as *mut Expression];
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
        let mut warmup_elems = __Cr_vector_Expression_ptr_1a37f::new();
        let _warmup_elems = rt::guard(&raw mut warmup_elems);
        let mut all_elems = __Cr_vector_Expression_ptr_1a37f::new();
        let _all_elems = rt::guard(&raw mut all_elems);
        for i in 0..total {
            if i < warmup_count {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut warmup_elems,
                    Id(t, *vector_string_view::op_index(&raw mut objs, i as usize)) as *mut Expression,
                );
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut all_elems,
                Id(t, *vector_string_view::op_index(&raw mut objs, i as usize)) as *mut Expression,
            );
        }
        let elem1 = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        {
            rt::temp!(t_10, __Cr_vector_Expression_ptr_1a37f);
            let mut t_11 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
            let mut t_12 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
            *t_10.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut warmup_elems);
            Push(
                out,
                ForOf(
                    t,
                    variable_kind::kConst,
                    elem1,
                    Array(t, t_10.live()) as *mut Expression,
                    Block(t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_8.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_12 = [CodeGen::Stmt(
                                        cg,
                                        Call(t, Id(t, fn_name) as *mut Expression, {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_9.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_11 = [Id(t, elem1) as *mut Expression];
                                                        &raw const t_11
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_9.live()
                                        }) as *mut Expression,
                                    )];
                                    &raw const t_12
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_8.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
        let tier: *const i8 = if Random::Chance(r, Tunable::call(kShapeChangeTurbofanChance.p())) {
            c"OptimizeFunctionOnNextCall".as_ptr()
        } else {
            c"OptimizeMaglevOnNextCall".as_ptr()
        };
        {
            let mut t_14 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Native(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(tier), {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_13.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_14 = [Id(t, fn_name) as *mut Expression];
                                    &raw const t_14
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_13.live()
                    }) as *mut Expression,
                ),
            );
        }
        let elem2 = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        {
            rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
            let mut t_18 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_16, __Cr_vector_Expression_ptr_1a37f);
            let mut t_19 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_15, __Cr_vector_Statement_ptr_35b77);
            *t_17.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut all_elems);
            Push(
                out,
                ForOf(
                    t,
                    variable_kind::kConst,
                    elem2,
                    Array(t, t_17.live()) as *mut Expression,
                    Block(t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_15.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_19 = [CodeGen::Stmt(
                                        cg,
                                        Call(t, Id(t, fn_name) as *mut Expression, {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_16.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_18 = [Id(t, elem2) as *mut Expression];
                                                        &raw const t_18
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_16.live()
                                        }) as *mut Expression,
                                    )];
                                    &raw const t_19
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_15.live()
                    }) as *mut Statement,
                    false,
                ) as *mut Statement,
            );
        }
        return true;
    }
    if Random::Chance(r, Tunable::call(kShapeChangeProtoSeqChance.p())) {
        // Fuzzilli's ProtoAssignSeqOptFuzzer template. A sequence of stores on
        // C.prototype followed by new C(...) exercises SetPrototypeProperties.
        let mut ctor: *mut Identifier = std::ptr::null_mut::<Identifier>();
        if Random::Chance(r, Tunable::call(kShapeChangeProtoSeqExistingCtorChance.p())) {
            ctor = CodeGen::Variable(cg, if Random::Coin(r) { js_type::kClass } else { js_type::kFunction });
        }
        let ctor_name: basic_string_view<i8, char_traits_i8>;
        if !ctor.is_null() {
            ctor_name = (*ctor).name;
        } else {
            ctor_name = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"C".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let param = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::local!(cbody, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                cbody,
                initializer_list::<*mut Statement> {
                    __begin_: &[ExprStmt(
                        t,
                        Assign(
                            t,
                            Member(t, This(t) as *mut Expression, GenShapeChange_Lambda::call(&raw const safe_prop))
                                as *mut Expression,
                            Id(t, param) as *mut Expression,
                            assign_op::kAssign,
                        ) as *mut Expression,
                    ) as *mut Statement] as *const [*mut Statement; 1]
                        as *const *mut Statement,
                    __size_: 1,
                },
            );
            let _cbody = rt::guard(cbody);
            {
                let mut t_21 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                rt::temp!(t_20, vector_string_view);
                rt::temp!(t_22, __Cr_vector_Statement_ptr_35b77);
                Push(
                    out,
                    FunctionDecl(
                        t,
                        ctor_name,
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_20.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_21 = [param];
                                        &raw const t_21
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 1,
                                },
                            );
                            t_20.live()
                        },
                        {
                            *t_22.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(cbody);
                            t_22.live()
                        },
                        false,
                        false,
                    ) as *mut Statement,
                );
            }
            GenContext::Declare(ctx, ctor_name, js_type::kClass, false);
        }
        let min_props = Tunable::AsInt(kShapeChangeProtoSeqMinProps.p());
        let max_props = min_props.max(Tunable::AsInt(kShapeChangeProtoSeqMaxProps.p()));
        let count = Random::Range(r, min_props as isize, max_props as isize) as i32;
        for _ in 0..count {
            let proto = Member(
                t,
                Id(t, ctor_name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"prototype".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression;
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(t, proto, GenShapeChange_Lambda::call(&raw const safe_prop)) as *mut Expression,
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        {
            rt::temp!(t_23, __Cr_vector_Expression_ptr_1a37f);
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                New(t, Id(t, ctor_name) as *mut Expression, {
                    CodeGen::Arguments_i32(t_23.p(), cg, 0, 2);
                    t_23.live()
                }) as *mut Expression,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"o".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                1.0,
            );
        }
        return true;
    }
    let mut object = CodeGen::Variable(cg, js_type::kObject);
    if object.is_null() {
        let decl = CodeGen::Declare(
            cg,
            CodeGen::ObjectLiteral(cg, 1),
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"obj".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, decl);
        object = Id(
            t,
            (*Node::Cast::<Identifier>(
                (**vector_VariableDeclarator_ptr::op_index(
                    &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kShapeChangeMaxChanges.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = Id(t, (*object).name);
        if Random::Chance(r, Tunable::call(kShapeChangeAddChance.p())) {
            let mut name = CodeGen::PropertyName(cg);
            if op_eq_i8_char_traits_i8_1(
                name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"__proto__".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                name = basic_string_view::<i8, char_traits_i8> {
                    __data_: c"x".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                };
            }
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        CodeGen::Property_string_view(cg, o as *mut Expression, name),
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        } else {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Unary(t, unary_op::kDelete, CodeGen::Property(cg, o as *mut Expression)) as *mut Expression,
                ),
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenShapeChange_Lambda {
    pub cg: *mut CodeGen,
}

impl GenShapeChange_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        let name = CodeGen::PropertyName((*this).cg);
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) || !IsIdentifierName(name)
        {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            }
        } else {
            name
        }
    }
}

pub static kIterationArrayTypeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterationArrayTypeChance() {
    Tunable::ctor(
        kIterationArrayTypeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Iteration.array_type_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the result variable is declared as an array rather than an object".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenIteration(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let source = CodeGen::ObjectLike(cg);
    let v: *mut Expression = match Random::Index(r, 4) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Array".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"from".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [source];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        1 => {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_4 = [Spread(t, source) as *mut Expression];
                        &raw const t_4
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            Array(t, t_3.live()) as *mut Expression
        }
        2 => {
            let mut t_6 = rt::room!([*mut Node; 1]);
            rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_5.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_6 = [&raw mut (*Spread(t, source)).base.base];
                        &raw const t_6
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            Object(t, t_5.live()) as *mut Expression
        }
        _ => {
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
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
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"keys".as_ptr(),
                            c"values".as_ptr(),
                            c"entries".as_ptr(),
                            c"getOwnPropertyNames".as_ptr(),
                        ] as *const [*const i8; 4] as *const *const i8,
                        __size_: 4,
                    },
                )),
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_8 = [source];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                },
            ) as *mut Expression
        }
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            if Random::Chance(r, Tunable::call(kIterationArrayTypeChance.p())) {
                js_type::kArray
            } else {
                js_type::kObject
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arr".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- discovered APIs and builtin plumbing
// -----------------------------------------

/// "Intl.NumberFormat" -> Intl.NumberFormat (a member chain on identifiers).
pub unsafe fn PathExpression(t: *mut Tree, path: basic_string_view<i8, char_traits_i8>) -> *mut Expression {
    let mut dot = path.find(b'.' as i8, 0);
    let mut e = Id(t, path.__Cr_substr_usize_usize_const_620df(0, dot)) as *mut Expression;
    while dot != usize::MAX {
        let next = path.find(b'.' as i8, dot.wrapping_add(1));
        let part = path.__Cr_substr_usize_usize_const_620df(
            dot.wrapping_add(1),
            if next == usize::MAX { usize::MAX } else { next.wrapping_sub(dot).wrapping_sub(1) },
        );
        e = if IsIdentifierName(part) {
            Member(t, e, part) as *mut Expression
        } else {
            Index(t, e, Str(t, part) as *mut Expression) as *mut Expression
        };
        dot = next;
    }
    e
}

pub unsafe fn MemberOf(
    t: *mut Tree,
    object: *mut Expression,
    name: basic_string_view<i8, char_traits_i8>,
) -> *mut Expression {
    if IsIdentifierName(name) {
        return Member(t, object, name) as *mut Expression;
    }
    Index(t, object, Str(t, name) as *mut Expression) as *mut Expression
}

pub static kDiscoveredApiStaticNewChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiStaticNewChance() {
    Tunable::ctor(kDiscoveredApiStaticNewChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.DiscoveredApi.static_new_chance".as_ptr(), __size_: 42, _of: std::marker::PhantomData }, 0.9, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a static which the target also reported as a constructor (Intl.Locale, Temporal.PlainDate) is called with new".as_ptr(), __size_: 126, _of: std::marker::PhantomData });
}

/// Arguments for a discovered callable: typed if the model knows its
/// signature (Environment::DiscoveredSignature), else 0 to `arity` values.
pub unsafe fn DiscoveredArguments(
    ret: *mut __Cr_vector_Expression_ptr_1a37f,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    path: basic_string_view<i8, char_traits_i8>,
    member: basic_string_view<i8, char_traits_i8>,
    prototype: bool,
    arity: i32,
) {
    let f = Environment::DiscoveredSignature((*ctx).env, path, member, prototype);
    if !f.is_null() {
        CodeGen::Arguments(ret, cg, f);
        return;
    }
    CodeGen::Arguments_i32(ret, cg, 0, arity);
}

/// The type of `new Path(...)` in the model, or `fallback`.
pub unsafe fn DiscoveredInstanceType(
    ctx: *mut GenContext,
    path: basic_string_view<i8, char_traits_i8>,
    fallback: JsType,
) -> JsType {
    let g = Environment::Global((*ctx).env, path);
    if !g.is_null() && (*g).constructible { (*g).instance_type } else { fallback }
}

/// A call of the static `m` of `api`. A static that is a constructor of its
/// own gets `new`. `*type` receives the result type that the model knows.
pub unsafe fn DiscoveredStaticCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    api: *const DiscoveredApi,
    m: *const DiscoveredMember,
    type_: *mut JsType,
) -> *mut Expression {
    let t = T(ctx);
    let callee = MemberOf(t, PathExpression(t, (*api).path), (*m).name);
    if (*m).constructor && Random::Chance(GenContext::rng(ctx), Tunable::call(kDiscoveredApiStaticNewChance.p())) {
        let mut path = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_string_view_0(t_2.p(), (*api).path, rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                c".".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut path, t_1.live(), {
                <basic_string<i8>>::ctor_string_view_0(t_3.p(), (*m).name, rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        let _path = rt::guard(&raw mut path);
        if !type_.is_null() {
            *type_ = DiscoveredInstanceType(ctx, <basic_string<i8>>::to_string_view(&raw const path), js_type::kObject);
        }
        return {
            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
            DiscoveredArguments(
                t_4.p(),
                ctx,
                cg,
                <basic_string<i8>>::to_string_view(&raw const path),
                basic_string_view::<i8, char_traits_i8>::new(),
                false,
                (*m).arity,
            );
            New(t, callee, t_4.live()) as *mut Expression
        };
    }
    let f = Environment::DiscoveredSignature((*ctx).env, (*api).path, (*m).name, false);
    if !type_.is_null() {
        *type_ = if !f.is_null() { (*f).result } else { js_type::kUnknown };
    }
    {
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        if !f.is_null() {
            CodeGen::Arguments(t_5.p(), cg, f);
        } else {
            CodeGen::Arguments_i32(t_5.p(), cg, 0, (*m).arity);
        }
        Call(t, callee, t_5.live()) as *mut Expression
    }
}

/// A value produced by something the target reported about itself: an
/// instance of a discovered class, or the result of a discovered function or
/// namespace static. nullptr if nothing was discovered. Such values are the
/// embedder's own object kinds (API objects, interceptors, access-checked
/// objects, ...), which plain generation never produces. `*source` receives
/// the API the value came from.
pub unsafe fn DiscoveredValue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    source: *mut *const DiscoveredApi,
) -> *mut Expression {
    let apis = Environment::discovered((*ctx).env);
    if vector_DiscoveredApi::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // Draw by surface: a namespace counts once per static it offers, a
    // function or constructor once, so every producer the target reported
    // is equally likely regardless of how the embedder grouped them.
    let mut total: usize = 0;
    for a in rt::each(vector_DiscoveredApi::begin_const(apis).__i_, vector_DiscoveredApi::end_const(apis).__i_) {
        total = total.wrapping_add(if (*a).kind == discovered_api_kind::kNamespace {
            vector_DiscoveredMember::size(&raw const (*a).statics)
        } else {
            1
        });
    }
    if total == 0 {
        return std::ptr::null_mut::<Expression>();
    }
    let mut pick = Random::Index(r, total);
    let mut found: *const DiscoveredApi = std::ptr::null::<DiscoveredApi>();
    for a in rt::each(vector_DiscoveredApi::begin_const(apis).__i_, vector_DiscoveredApi::end_const(apis).__i_) {
        let weight: usize = if (*a).kind == discovered_api_kind::kNamespace {
            vector_DiscoveredMember::size(&raw const (*a).statics)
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
        discovered_api_kind::kConstructor => {
            return {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                New(t, PathExpression(t, (*api).path), {
                    DiscoveredArguments(
                        t_1.p(),
                        ctx,
                        cg,
                        (*api).path,
                        basic_string_view::<i8, char_traits_i8>::new(),
                        false,
                        (*api).arity,
                    );
                    t_1.live()
                }) as *mut Expression
            };
        }
        discovered_api_kind::kFunction => {
            return {
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                Call(t, PathExpression(t, (*api).path), {
                    DiscoveredArguments(
                        t_2.p(),
                        ctx,
                        cg,
                        (*api).path,
                        basic_string_view::<i8, char_traits_i8>::new(),
                        false,
                        (*api).arity,
                    );
                    t_2.live()
                }) as *mut Expression
            };
        }
        discovered_api_kind::kNamespace => {
            if vector_DiscoveredMember::empty(&raw const (*api).statics) {
                return std::ptr::null_mut::<Expression>();
            }
            let m = Random::Pick::<DiscoveredMember>(r, &raw const (*api).statics);
            return DiscoveredStaticCall(ctx, cg, api, m, std::ptr::null_mut::<JsType>());
        }
        _ => {}
    }
    std::ptr::null_mut::<Expression>()
}

/// A discovered function or namespace static called with `value` as its
/// first argument (the rest random): hands an object the program built back
/// to the embedder's API. With `preferred` (the API the value came from) the
/// function is taken from that API first: the functions of one namespace
/// usually operate on each other's objects. nullptr if there is no such
/// function.
pub unsafe fn DiscoveredCallOn(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    value: *mut Expression,
    preferred: *const DiscoveredApi,
) -> *mut Expression {
    let apis = Environment::discovered((*ctx).env);
    if vector_DiscoveredApi::empty(apis) {
        return std::ptr::null_mut::<Expression>();
    }
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    for attempt in 0..8i32 {
        let api: *const DiscoveredApi = if !preferred.is_null() && attempt < 4 {
            preferred
        } else {
            vector_DiscoveredApi::op_index_const(apis, Random::Index(r, vector_DiscoveredApi::size(apis)))
        };
        let mut callee: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut arity: i32 = 0;
        if (*api).kind == discovered_api_kind::kFunction
            && (vector_DiscoveredMember::empty(&raw const (*api).statics) || Random::Coin(r))
        {
            callee = PathExpression(t, (*api).path);
            arity = (*api).arity;
        } else if !vector_DiscoveredMember::empty(&raw const (*api).statics) {
            let m = Random::Pick::<DiscoveredMember>(r, &raw const (*api).statics);
            callee = MemberOf(t, PathExpression(t, (*api).path), (*m).name);
            arity = (*m).arity;
        }
        if callee.is_null() || arity < 1 {
            continue;
        }
        rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Arguments_i32(args, cg, 0, arity.wrapping_sub(1));
        let _args = rt::guard(args);
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_d1c23(
            args,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(args)),
            &raw const value,
        );
        return Call(t, callee, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0)
            as *mut Expression;
    }
    std::ptr::null_mut::<Expression>()
}

/// Signatures are unknown, so most calls are guarded; the unguarded
/// minority keeps exceptions (and their handlers) in the picture.
pub static kDiscoveredApiGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiGuardChance() {
    Tunable::ctor(
        kDiscoveredApiGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DiscoveredApi.guard_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a discovered-API construction, call or getter load is wrapped in a try/catch"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDiscoveredApiConstructorStaticChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiConstructorStaticChance() {
    Tunable::ctor(
        kDiscoveredApiConstructorStaticChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DiscoveredApi.constructor_static_chance".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of calling a static of a discovered constructor instead of constructing an instance"
                .as_ptr(),
            __size_: 95,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDiscoveredApiMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiMethodChance() {
    Tunable::ctor(
        kDiscoveredApiMethodChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DiscoveredApi.method_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.85,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of calling a prototype method on the new instance rather than loading a getter"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDiscoveredApiFunctionStaticChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiFunctionStaticChance() {
    Tunable::ctor(
        kDiscoveredApiFunctionStaticChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DiscoveredApi.function_static_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of calling a static of a discovered function instead of the function itself"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDiscoveredApiNamespaceStaticChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDiscoveredApiNamespaceStaticChance() {
    Tunable::ctor(
        kDiscoveredApiNamespaceStaticChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DiscoveredApi.namespace_static_chance".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability of calling a static of a discovered namespace rather than loading one of its getters"
                    .as_ptr(),
            __size_: 96,
            _of: std::marker::PhantomData,
        },
    );
}

/// Uses something the target itself reported to exist (see
/// Environment::IntrospectionScript): constructs a discovered class and calls
/// one of its prototype methods or loads a getter, calls a static method of a
/// namespace/class, or calls a discovered function. Where the typed model
/// knows the signature of the callable, the arguments follow it, and the
/// result gets the model's type (Fuzzilli: ApiConstructorCallGenerator,
/// ApiMethodCallGenerator and ApiFunctionCallGenerator,
/// CodeGenerators.swift:3599-3634). Otherwise the arguments follow the arity,
/// and the Explore mutator takes it from there.
pub unsafe fn GenDiscoveredApi(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let apis = Environment::discovered((*ctx).env);
    if vector_DiscoveredApi::empty(apis) {
        return false;
    }
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let api = vector_DiscoveredApi::op_index_const(apis, Random::Index(r, vector_DiscoveredApi::size(apis)));
    let call_static = GenDiscoveredApi_Lambda { ctx, cg, api, out: &raw mut out };
    match (*api).kind {
        discovered_api_kind::kConstructor => {
            let model = Environment::Global((*ctx).env, (*api).path);
            let no_new = !model.is_null() && !(*model).constructible;
            if !vector_DiscoveredMember::empty(&raw const (*api).statics)
                && (no_new || Random::Chance(r, Tunable::call(kDiscoveredApiConstructorStaticChance.p())))
            {
                // `new` throws for some constructors that the model knows (BigInt,
                // Symbol, Iterator): call a static of them instead.
                GenDiscoveredApi_Lambda::call(
                    &raw const call_static,
                    Random::Pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            let value: *mut Expression = {
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                New(t, PathExpression(t, (*api).path), {
                    DiscoveredArguments(
                        t_1.p(),
                        ctx,
                        cg,
                        (*api).path,
                        basic_string_view::<i8, char_traits_i8>::new(),
                        false,
                        (*api).arity,
                    );
                    t_1.live()
                }) as *mut Expression
            };
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                value,
                DiscoveredInstanceType(ctx, (*api).path, js_type::kObject),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"o".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kDiscoveredApiGuardChance.p()),
            );
            let name = LastDeclared(ctx);
            if !vector_DiscoveredMember::empty(&raw const (*api).methods)
                && Random::Chance(r, Tunable::call(kDiscoveredApiMethodChance.p()))
            {
                let m = Random::Pick::<DiscoveredMember>(r, &raw const (*api).methods);
                let f = Environment::DiscoveredSignature((*ctx).env, (*api).path, (*m).name, true);
                {
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                    CodeGen::DeclareMaybeGuarded(
                        cg,
                        out,
                        Call(t, MemberOf(t, Id(t, name) as *mut Expression, (*m).name), {
                            if !f.is_null() {
                                CodeGen::Arguments(t_2.p(), cg, f);
                            } else {
                                CodeGen::Arguments_i32(t_2.p(), cg, 0, (*m).arity);
                            }
                            t_2.live()
                        }) as *mut Expression,
                        if !f.is_null() { (*f).result } else { js_type::kUnknown },
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"r".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                        Tunable::call(kDiscoveredApiGuardChance.p()),
                    );
                }
            } else if !vector_DiscoveredMember::empty(&raw const (*api).getters) {
                CodeGen::DeclareMaybeGuarded(
                    cg,
                    out,
                    MemberOf(
                        t,
                        Id(t, name) as *mut Expression,
                        (*Random::Pick::<DiscoveredMember>(r, &raw const (*api).getters)).name,
                    ),
                    js_type::kUnknown,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"r".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    Tunable::call(kDiscoveredApiGuardChance.p()),
                );
            }
            return true;
        }
        discovered_api_kind::kFunction => {
            if !vector_DiscoveredMember::empty(&raw const (*api).statics)
                && Random::Chance(r, Tunable::call(kDiscoveredApiFunctionStaticChance.p()))
            {
                GenDiscoveredApi_Lambda::call(
                    &raw const call_static,
                    Random::Pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            let f = Environment::DiscoveredSignature(
                (*ctx).env,
                (*api).path,
                basic_string_view::<i8, char_traits_i8>::new(),
                false,
            );
            {
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                CodeGen::DeclareMaybeGuarded(
                    cg,
                    out,
                    Call(t, PathExpression(t, (*api).path), {
                        if !f.is_null() {
                            CodeGen::Arguments(t_3.p(), cg, f);
                        } else {
                            CodeGen::Arguments_i32(t_3.p(), cg, 0, (*api).arity);
                        }
                        t_3.live()
                    }) as *mut Expression,
                    if !f.is_null() { (*f).result } else { js_type::kUnknown },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"r".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    Tunable::call(kDiscoveredApiGuardChance.p()),
                );
            }
            return true;
        }
        discovered_api_kind::kNamespace => {
            if !vector_DiscoveredMember::empty(&raw const (*api).statics)
                && (vector_DiscoveredMember::empty(&raw const (*api).getters)
                    || Random::Chance(r, Tunable::call(kDiscoveredApiNamespaceStaticChance.p())))
            {
                GenDiscoveredApi_Lambda::call(
                    &raw const call_static,
                    Random::Pick::<DiscoveredMember>(r, &raw const (*api).statics),
                );
                return true;
            }
            if vector_DiscoveredMember::empty(&raw const (*api).getters) {
                return false;
            }
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                MemberOf(
                    t,
                    PathExpression(t, (*api).path),
                    (*Random::Pick::<DiscoveredMember>(r, &raw const (*api).getters)).name,
                ),
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kDiscoveredApiGuardChance.p()),
            );
            return true;
        }
        _ => {}
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenDiscoveredApi_Lambda {
    pub ctx: *mut GenContext,
    pub cg: *mut CodeGen,
    pub api: *const DiscoveredApi,
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
}

impl GenDiscoveredApi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const DiscoveredMember) {
        let mut type_ = js_type::kUnknown;
        let call = DiscoveredStaticCall((*this).ctx, (*this).cg, (*this).api, m, &raw mut type_);
        CodeGen::DeclareMaybeGuarded(
            (*this).cg,
            *(*this).out,
            call,
            type_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            Tunable::call(kDiscoveredApiGuardChance.p()),
        );
    }
}

pub static kPrototypeMethodCallObjectReceiverChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrototypeMethodCallObjectReceiverChance() {
    Tunable::ctor(
        kPrototypeMethodCallObjectReceiverChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PrototypeMethodCall.object_receiver_chance".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the foreign receiver is an object-like value rather than any value".as_ptr(),
            __size_: 83,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPrototypeMethodCallCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrototypeMethodCallCallChance() {
    Tunable::ctor(
        kPrototypeMethodCallCallChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PrototypeMethodCall.call_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of invoking the method with .call rather than .apply".as_ptr(),
            __size_: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPrototypeMethodCallGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrototypeMethodCallGuardChance() {
    Tunable::ctor(
        kPrototypeMethodCallGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PrototypeMethodCall.guard_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the invocation is wrapped in a try/catch".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

/// A builtin prototype method applied to an unrelated receiver:
/// `Array.prototype.map.call(obj, f)`, `String.prototype.at.call(123, 0)`.
pub unsafe fn GenPrototypeMethodCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let e = (GenPrototypeMethodCall_kEntries.p() as *const GenPrototypeMethodCall_Entry).add(Random::Index(
        r,
        size_of::<[GenPrototypeMethodCall_Entry; 11]>() / size_of::<GenPrototypeMethodCall_Entry>(),
    ));
    let bt = Environment::ForType((*ctx).env, (*e).type_);
    if bt.is_null() || vector_BuiltinFunction::empty(&raw const (*bt).methods) {
        return false;
    }
    let m = Random::Pick::<BuiltinFunction>(r, &raw const (*bt).methods);
    let method = Member(
        t,
        Member(
            t,
            Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*e).ctor)) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prototype".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        (*m).name,
    ) as *mut Expression;
    let receiver: *mut Expression = if Random::Chance(r, Tunable::call(kPrototypeMethodCallObjectReceiverChance.p())) {
        CodeGen::ObjectLike(cg)
    } else {
        CodeGen::Value(cg, js_type::kUnknown, 1)
    };
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Arguments(args, cg, m);
    let _args = rt::guard(args);
    let call: *mut Expression = if Random::Chance(r, Tunable::call(kPrototypeMethodCallCallChance.p())) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_d1c23(
            args,
            __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(args)),
            &raw const receiver,
        );
        CallMethod(
            t,
            method,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"call".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
        ) as *mut Expression
    } else {
        {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                method,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"apply".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                *t_2.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args);
                                t_3 = [receiver, Array(t, t_2.live()) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
    };
    CodeGen::DeclareMaybeGuarded(
        cg,
        out,
        call,
        (*m).result,
        basic_string_view::<i8, char_traits_i8> { __data_: c"r".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        Tunable::call(kPrototypeMethodCallGuardChance.p()),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenPrototypeMethodCall_Entry {
    pub ctor: *const i8,
    pub type_: JsType,
}

pub static GenPrototypeMethodCall_kEntries: rt::Const<[GenPrototypeMethodCall_Entry; 11]> = rt::Const::new([
    GenPrototypeMethodCall_Entry { ctor: c"Array".as_ptr(), type_: js_type::kArray },
    GenPrototypeMethodCall_Entry { ctor: c"String".as_ptr(), type_: js_type::kString },
    GenPrototypeMethodCall_Entry { ctor: c"Object".as_ptr(), type_: js_type::kObject },
    GenPrototypeMethodCall_Entry { ctor: c"Function".as_ptr(), type_: js_type::kFunction },
    GenPrototypeMethodCall_Entry { ctor: c"Map".as_ptr(), type_: js_type::kMap },
    GenPrototypeMethodCall_Entry { ctor: c"Set".as_ptr(), type_: js_type::kSet },
    GenPrototypeMethodCall_Entry { ctor: c"Promise".as_ptr(), type_: js_type::kPromise },
    GenPrototypeMethodCall_Entry { ctor: c"RegExp".as_ptr(), type_: js_type::kRegExp },
    GenPrototypeMethodCall_Entry { ctor: c"Date".as_ptr(), type_: js_type::kDate },
    GenPrototypeMethodCall_Entry { ctor: c"Number".as_ptr(), type_: js_type::kNumber },
    GenPrototypeMethodCall_Entry { ctor: c"Uint8Array".as_ptr(), type_: js_type::kTypedArray },
]);

pub static kUnboundMethodCallMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnboundMethodCallMaxArgs() {
    Tunable::ctor(
        kUnboundMethodCallMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UnboundMethodCall.max_args".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments when the method is a generic name rather than a known builtin".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUnboundMethodCallBuiltinChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnboundMethodCallBuiltinChance() {
    Tunable::ctor(
        kUnboundMethodCallBuiltinChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UnboundMethodCall.builtin_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of taking a builtin method of the object's type rather than a generic method name"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUnboundMethodCallMethodGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnboundMethodCallMethodGuardChance() {
    Tunable::ctor(
        kUnboundMethodCallMethodGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UnboundMethodCall.method_guard_chance".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the method load is wrapped in a try/catch".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUnboundMethodCallObjectReceiverChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnboundMethodCallObjectReceiverChance() {
    Tunable::ctor(
        kUnboundMethodCallObjectReceiverChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UnboundMethodCall.object_receiver_chance".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the new receiver is an object-like value rather than any value".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUnboundMethodCallCallGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUnboundMethodCallCallGuardChance() {
    Tunable::ctor(
        kUnboundMethodCallCallGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UnboundMethodCall.call_guard_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the call/apply/bind invocation is wrapped in a try/catch".as_ptr(),
            __size_: 73,
            _of: std::marker::PhantomData,
        },
    );
}

/// A method taken off its object and invoked with another `this`, or bound:
/// `const m = obj.method; m.call(other, ...)`, `obj.method.bind(other)(...)`.
pub unsafe fn GenUnboundMethodCall(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let object = CodeGen::Variable(cg, js_type::kUnknown);
    if object.is_null() {
        return false;
    }
    let mut type_ = js_type::kUnknown;
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1((*v).name, (*object).name) {
            type_ = (*v).type_;
            break;
        }
    }
    let bt = Environment::ForType((*ctx).env, type_);
    let mut min_args: i32 = 0;
    let mut max_args = Tunable::AsInt(kUnboundMethodCallMaxArgs.p());
    let method_name: basic_string_view<i8, char_traits_i8>;
    if !bt.is_null()
        && !vector_BuiltinFunction::empty(&raw const (*bt).methods)
        && Random::Chance(r, Tunable::call(kUnboundMethodCallBuiltinChance.p()))
    {
        let m = Random::Pick::<BuiltinFunction>(r, &raw const (*bt).methods);
        method_name = (*m).name;
        min_args = (*m).min_args;
        max_args = (*m).max_args;
    } else {
        method_name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
            r,
            initializer_list::<*const i8> {
                __begin_: &[
                    c"toString".as_ptr(),
                    c"valueOf".as_ptr(),
                    c"call".as_ptr(),
                    c"apply".as_ptr(),
                    c"bind".as_ptr(),
                    c"constructor".as_ptr(),
                    c"hasOwnProperty".as_ptr(),
                    c"toLocaleString".as_ptr(),
                ] as *const [*const i8; 8] as *const *const i8,
                __size_: 8,
            },
        ));
    }
    CodeGen::DeclareMaybeGuarded(
        cg,
        out,
        MemberOf(t, Id(t, (*object).name) as *mut Expression, method_name),
        js_type::kFunction,
        basic_string_view::<i8, char_traits_i8> { __data_: c"m".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        Tunable::call(kUnboundMethodCallMethodGuardChance.p()),
    );
    let m = LastDeclared(ctx);
    let receiver: *mut Expression = if Random::Chance(r, Tunable::call(kUnboundMethodCallObjectReceiverChance.p())) {
        CodeGen::ObjectLike(cg)
    } else {
        CodeGen::Value(cg, js_type::kUnknown, 1)
    };
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Arguments_i32(args, cg, min_args, max_args);
    let _args = rt::guard(args);
    let call: *mut Expression = match Random::Index(r, 3) {
        0 => {
            __Cr_vector_Expression_ptr_1a37f::__Cr_insert_T_T_d1c23(
                args,
                __wrap_iter::<*const *mut Expression>::new_T_56(__Cr_vector_Expression_ptr_1a37f::begin(args)),
                &raw const receiver,
            );
            CallMethod(
                t,
                Id(t, m) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"call".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
            ) as *mut Expression
        }
        1 => {
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            let mut t_3 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(t, m) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"apply".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                *t_2.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args);
                                t_3 = [receiver, Array(t, t_2.live()) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        _ => {
            let mut t_5 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
            rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
            Call(
                t,
                CallMethod(
                    t,
                    Id(t, m) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"bind".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_5 = [receiver];
                                    &raw const t_5
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
                {
                    *t_6.p() = __Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args);
                    t_6.live()
                },
            ) as *mut Expression
        }
    };
    CodeGen::DeclareMaybeGuarded(
        cg,
        out,
        call,
        js_type::kUnknown,
        basic_string_view::<i8, char_traits_i8> { __data_: c"r".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        Tunable::call(kUnboundMethodCallCallGuardChance.p()),
    );
    true
}

pub static kBuiltinOverwritePrototypeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinOverwritePrototypeChance() {
    Tunable::ctor(
        kBuiltinOverwritePrototypeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinOverwrite.prototype_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of overwriting a prototype method rather than a static method of a namespace"
                .as_ptr(),
            __size_: 88,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinOverwriteSymbolChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinOverwriteSymbolChance() {
    Tunable::ctor(kBuiltinOverwriteSymbolChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.BuiltinOverwrite.symbol_chance".as_ptr(), __size_: 41, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the overwritten prototype member is a well-known symbol hook rather than a named method".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

pub static kBuiltinOverwriteCallableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinOverwriteCallableChance() {
    Tunable::ctor(
        kBuiltinOverwriteCallableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinOverwrite.callable_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the replacement is an existing callable rather than a fresh function".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinOverwriteElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinOverwriteElementChance() {
    Tunable::ctor(kBuiltinOverwriteElementChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.BuiltinOverwrite.element_chance".as_ptr(), __size_: 42, _of: std::marker::PhantomData }, 0.15, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability of an element store at a small index of Array.prototype or Object.prototype instead, which the holes of arrays then read".as_ptr(), __size_: 132, _of: std::marker::PhantomData });
}

pub static kBuiltinOverwriteMaxIndex: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinOverwriteMaxIndex() {
    Tunable::ctor(
        kBuiltinOverwriteMaxIndex.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinOverwrite.max_index".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        8.0,
        0.0,
        1024.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest index of such an element store".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

/// Replaces a builtin (prototype) method or a well-known symbol hook by a
/// function of our own: `Array.prototype.join = function(...) {...}`,
/// `Object.prototype[Symbol.toPrimitive] = ...`, `Math.max = ...`.
/// Sometimes it stores an element on a prototype instead:
/// `Array.prototype[1] = v`.
pub unsafe fn GenBuiltinOverwrite(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kBuiltinOverwriteElementChance.p())) {
        // A hole of an array, or a missing element of an object, now finds this
        // value on the prototype chain.
        let proto = Member(
            t,
            Id(
                t,
                if Random::Coin(r) {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Array".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Object".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    }
                },
            ) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prototype".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        let index = Num(t, Random::Range(r, 0, Tunable::AsInt(kBuiltinOverwriteMaxIndex.p()) as isize) as f64)
            as *mut Expression;
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    Index(t, proto, index) as *mut Expression,
                    CodeGen::Value(cg, js_type::kUnknown, 1),
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
        return true;
    }
    let target: *mut Expression = if Random::Chance(r, Tunable::call(kBuiltinOverwritePrototypeChance.p())) {
        let e = (GenBuiltinOverwrite_kEntries.p() as *const GenBuiltinOverwrite_Entry).add(Random::Index(
            r,
            size_of::<[GenBuiltinOverwrite_Entry; 8]>() / size_of::<GenBuiltinOverwrite_Entry>(),
        ));
        let bt = Environment::ForType((*ctx).env, (*e).type_);
        if bt.is_null() || vector_BuiltinFunction::empty(&raw const (*bt).methods) {
            return false;
        }
        let proto = Member(
            t,
            Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*e).ctor)) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"prototype".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        if Random::Chance(r, Tunable::call(kBuiltinOverwriteSymbolChance.p())) {
            Index(
                t,
                proto,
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
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[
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
                            __size_: 9,
                        },
                    )),
                ) as *mut Expression,
            ) as *mut Expression
        } else {
            Member(t, proto, (*Random::Pick::<BuiltinFunction>(r, &raw const (*bt).methods)).name) as *mut Expression
        }
    } else {
        let mut namespaces = vector_const_BuiltinGlobal_ptr::new();
        let _namespaces = rt::guard(&raw mut namespaces);
        let range_1 = Environment::globals((*ctx).env);
        for g in
            rt::each(vector_BuiltinGlobal::begin_const(range_1).__i_, vector_BuiltinGlobal::end_const(range_1).__i_)
        {
            if !vector_BuiltinFunction::empty(&raw const (*g).static_methods) {
                vector_const_BuiltinGlobal_ptr::__Cr_push_back_T_780bf(&raw mut namespaces, g);
            }
        }
        if vector_const_BuiltinGlobal_ptr::empty(&raw const namespaces) {
            return false;
        }
        let g = *Random::Pick_83::<*const BuiltinGlobal>(r, &raw mut namespaces);
        Member(
            t,
            CodeGen::GlobalPath(cg, (*g).name),
            (*Random::Pick::<BuiltinFunction>(r, &raw const (*g).static_methods)).name,
        ) as *mut Expression
    };
    let replacement: *mut Expression = if Random::Chance(r, Tunable::call(kBuiltinOverwriteCallableChance.p())) {
        CodeGen::Callable(cg)
    } else {
        CodeGen::FunctionValue(cg, (*ctx).depth.wrapping_add(1), std::ptr::null_mut::<vector_JsType>())
    };
    Push(out, CodeGen::Stmt(cg, Assign(t, target, replacement, assign_op::kAssign) as *mut Expression));
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenBuiltinOverwrite_Entry {
    pub ctor: *const i8,
    pub type_: JsType,
}

pub static GenBuiltinOverwrite_kEntries: rt::Const<[GenBuiltinOverwrite_Entry; 8]> = rt::Const::new([
    GenBuiltinOverwrite_Entry { ctor: c"Array".as_ptr(), type_: js_type::kArray },
    GenBuiltinOverwrite_Entry { ctor: c"String".as_ptr(), type_: js_type::kString },
    GenBuiltinOverwrite_Entry { ctor: c"Object".as_ptr(), type_: js_type::kObject },
    GenBuiltinOverwrite_Entry { ctor: c"Function".as_ptr(), type_: js_type::kFunction },
    GenBuiltinOverwrite_Entry { ctor: c"Number".as_ptr(), type_: js_type::kNumber },
    GenBuiltinOverwrite_Entry { ctor: c"RegExp".as_ptr(), type_: js_type::kRegExp },
    GenBuiltinOverwrite_Entry { ctor: c"Promise".as_ptr(), type_: js_type::kPromise },
    GenBuiltinOverwrite_Entry { ctor: c"Map".as_ptr(), type_: js_type::kMap },
]);

pub static kConstructorFunctionMinParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionMinParams() {
    Tunable::ctor(
        kConstructorFunctionMinParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.min_params".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"fewest parameters of the constructor function (the first one is passed to the new.target fallback)"
                    .as_ptr(),
            __size_: 98,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionMaxParams() {
    Tunable::ctor(
        kConstructorFunctionMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.max_params".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the constructor function".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionMaxFields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionMaxFields() {
    Tunable::ctor(
        kConstructorFunctionMaxFields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.max_fields".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most this.x = ... initializations in the constructor body".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionParamFieldChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionParamFieldChance() {
    Tunable::ctor(
        kConstructorFunctionParamFieldChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.param_field_chance".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a field is initialized from the matching parameter rather than a fresh value"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionLengthChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionLengthChance() {
    Tunable::ctor(
        kConstructorFunctionLengthChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.length_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of an extra this.length = <integer> initialization".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionPrototypeMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionPrototypeMethodChance() {
    Tunable::ctor(
        kConstructorFunctionPrototypeMethodChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunction.prototype_method_chance".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of adding a method to C.prototype".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

/// A constructor function in the old style, with `new.target`, `this.x =`
/// initialization, default and rest parameters, then instantiated.
pub unsafe fn GenConstructorFunction(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"C".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    let np = Random::Range(
        r,
        Tunable::AsInt(kConstructorFunctionMinParams.p()) as isize,
        Tunable::AsInt(kConstructorFunctionMaxParams.p()) as isize,
    ) as i32;
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    let mut types = vector_JsType::new();
    let _types = rt::guard(&raw mut types);
    rt::local!(param_nodes, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        param_nodes,
        cg,
        nested,
        np,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        &raw mut params,
        &raw mut types,
    );
    let _param_nodes = rt::guard(param_nodes);
    let mut inner = CodeGen::new(nested);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    // if (!new.target) { throw ... } / return new C(...)
    {
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            If(
                t,
                Unary(t, unary_op::kNot, NewTarget(t) as *mut Expression) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_4 = [Return(
                                    t,
                                    New(t, Id(t, name) as *mut Expression, {
                                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin_: {
                                                    t_3 = [Id(t, *vector_string_view::op_index(&raw mut params, 0))
                                                        as *mut Expression];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size_: 1,
                                            },
                                        );
                                        t_2.live()
                                    }) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    let fields: i32 = 1i32.wrapping_add(Random::SmallCount(
        r,
        Tunable::AsInt(kConstructorFunctionMaxFields.p()).wrapping_sub(1),
        0.5,
    ));
    for i in 0..fields {
        let value: *mut Expression =
            if i < np && Random::Chance(r, Tunable::call(kConstructorFunctionParamFieldChance.p())) {
                Id(t, *vector_string_view::op_index(&raw mut params, i as usize)) as *mut Expression
            } else {
                CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
            };
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            ExprStmt(
                t,
                Assign(
                    t,
                    Member(
                        t,
                        This(t) as *mut Expression,
                        *vector_string_view::op_index_const(
                            Environment::property_names((*ctx).env),
                            Random::Index(r, 12),
                        ),
                    ) as *mut Expression,
                    value,
                    assign_op::kAssign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    if Random::Chance(r, Tunable::call(kConstructorFunctionLengthChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            ExprStmt(
                t,
                Assign(
                    t,
                    Member(
                        t,
                        This(t) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"length".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    CodeGen::Integer(&raw mut inner),
                    assign_op::kAssign,
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    let decl = FunctionDecl(
        t,
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
        false,
        false,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*decl).base_FunctionData.params, param_nodes);
    Push(out, decl as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kClass, false);
    vector_JsType::__Cr_op_assign_T_d372b(
        &raw mut (*Builder::RecordInfo((*ctx).builder, name)).parameters,
        &raw const types,
    );
    if Random::Chance(r, Tunable::call(kConstructorFunctionPrototypeMethodChance.p())) {
        // A prototype method that uses this.
        rt::local!(method_ctx, GenContext);
        GenContext::Nested(method_ctx, ctx, true, false, false, false);
        let _method_ctx = rt::guard(method_ctx);
        let mut mbody = __Cr_vector_Statement_ptr_35b77::new();
        let _mbody = rt::guard(&raw mut mbody);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut mbody,
            Return(
                t,
                Member(
                    t,
                    This(t) as *mut Expression,
                    *vector_string_view::op_index_const(Environment::property_names((*ctx).env), Random::Index(r, 12)),
                ) as *mut Expression,
            ) as *mut Statement,
        );
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    Member(
                        t,
                        Member(
                            t,
                            Id(t, name) as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"prototype".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[
                                    c"get".as_ptr(),
                                    c"valueOf".as_ptr(),
                                    c"toString".as_ptr(),
                                    c"m".as_ptr(),
                                    c"f".as_ptr(),
                                ] as *const [*const i8; 5]
                                    as *const *const i8,
                                __size_: 5,
                            },
                        )),
                    ) as *mut Expression,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut mbody)).0,
                        false,
                        false,
                    ) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    // Arguments of the parameter types (Fuzzilli's ObjectConstructorGenerator
    // and ConstructorCallGenerator, CodeGenerators.swift:666 and :2341).
    {
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(t, Id(t, name) as *mut Expression, {
                    CodeGen::ArgumentsFor(t_5.p(), cg, &raw const types);
                    t_5.live()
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
    true
}

// --- async / generators
// ---------------------------------------------------------

pub unsafe fn GenAwait(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let value: *mut Expression = match Random::Index(r, 4) {
        0 => CodeGen::Value(cg, js_type::kPromise, 1),
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Promise".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::Coin(r) {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"resolve".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reject".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    }
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        _ => CodeGen::Value(cg, js_type::kUnknown, 1),
    };
    let a = Await(t, value) as *mut Expression;
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                a,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, a));
    }
    true
}

pub static kYieldDelegateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kYieldDelegateChance() {
    Tunable::ctor(
        kYieldDelegateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Yield.delegate_chance".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of yield* over an array".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kYieldValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kYieldValueChance() {
    Tunable::ctor(
        kYieldValueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Yield.value_chance".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a plain yield has a value".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenYield(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let y: *mut Expression = if Random::Chance(r, Tunable::call(kYieldDelegateChance.p())) {
        // Any iterable kind, as in Fuzzilli's YieldEachGenerator
        // (CodeGenerators.swift:2443).
        Yield(t, AnyIterable(cg), /* delegate= */ true) as *mut Expression
    } else {
        Yield(
            t,
            if Random::Chance(r, Tunable::call(kYieldValueChance.p())) {
                CodeGen::Value(cg, js_type::kUnknown, 1)
            } else {
                std::ptr::null_mut::<Expression>()
            },
            false,
        ) as *mut Expression
    };
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                y,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, y));
    }
    true
}

pub static kAsyncIifeMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAsyncIifeMaxStatements() {
    Tunable::ctor(
        kAsyncIifeMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.AsyncIife.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the async IIFE body".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenAsyncIife(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, true, false);
    let _nested = rt::guard(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut inner,
        nested,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kAsyncIifeMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    // Make sure there is an await in there.
    let mut await_stmt = __Cr_vector_Statement_ptr_35b77::new();
    let _await_stmt = rt::guard(&raw mut await_stmt);
    GenAwait(nested, &raw mut inner, &raw mut await_stmt);
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        body,
        __wrap_iter::<*const *mut Statement>::new_T_56(
            __Cr_vector_Statement_ptr_35b77::begin(body).__Cr_op_add_isize_const_972f5(Random::Index(
                r,
                __Cr_vector_Statement_ptr_35b77::size(body).wrapping_add(1),
            ) as isize),
        ),
        __Cr_vector_Statement_ptr_35b77::begin(&raw mut await_stmt),
        __Cr_vector_Statement_ptr_35b77::end(&raw mut await_stmt),
    );
    let fn_ = Arrow(
        t,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        /* is_async= */ true,
    ) as *mut Expression;
    let call = Call(t, fn_, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0) as *mut Expression;
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kPromise,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub static kGeneratorIterateMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMaxStatements() {
    Tunable::ctor(
        kGeneratorIterateMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.max_statements".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the generator body besides the yields".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateMaxYields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMaxYields() {
    Tunable::ctor(
        kGeneratorIterateMaxYields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.max_yields".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most yields in the generator body".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateLoopMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateLoopMaxStatements() {
    Tunable::ctor(
        kGeneratorIterateLoopMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.loop_max_statements".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the for-of body that consumes the generator".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateMaxSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMaxSteps() {
    Tunable::ctor(
        kGeneratorIterateMaxSteps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.max_steps".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most manual next(), return() and throw() steps when the generator is not consumed by a loop"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateNextChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateNextChance() {
    Tunable::ctor(
        kGeneratorIterateNextChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.next_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a manual step is it.next() rather than it.return()".as_ptr(),
            __size_: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateThrowChance() {
    Tunable::ctor(
        kGeneratorIterateThrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.throw_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a manual step is it.throw(v) in a try statement".as_ptr(),
            __size_: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateMinParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMinParams() {
    Tunable::ctor(
        kGeneratorIterateMinParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.min_params".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest parameters of the generator function".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMaxParams() {
    Tunable::ctor(
        kGeneratorIterateMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.max_params".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the generator function".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateOptimizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateOptimizeChance() {
    Tunable::ctor(
        kGeneratorIterateOptimizeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.optimize_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the generator function runs in a warm-up loop, is optimized and runs again"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateMaxWarmups: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateMaxWarmups() {
    Tunable::ctor(
        kGeneratorIterateMaxWarmups.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.max_warmups".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most iterations of the warm-up loop".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGeneratorIterateTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGeneratorIterateTurbofanChance() {
    Tunable::ctor(
        kGeneratorIterateTurbofanChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GeneratorIterate.turbofan_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenGeneratorIterate(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    // A generator function with parameters and yields, then runs of it.
    let mut name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"gen".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, true);
    let _nested = rt::guard(nested);
    let mut np = Random::Range(
        r,
        Tunable::AsInt(kGeneratorIterateMinParams.p()) as isize,
        Tunable::AsInt(kGeneratorIterateMaxParams.p()) as isize,
    ) as i32;
    rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        params,
        cg,
        nested,
        np,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        std::ptr::null_mut::<vector_JsType>(),
    );
    let _params = rt::guard(params);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kGeneratorIterateMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(body);
    let yields: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kGeneratorIterateMaxYields.p()).wrapping_sub(1), 0.5));
    for _ in 0..yields {
        let mut y = __Cr_vector_Statement_ptr_35b77::new();
        let _y = rt::guard(&raw mut y);
        GenYield(nested, &raw mut inner, &raw mut y);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin(body).__Cr_op_add_isize_const_972f5(Random::Index(
                    r,
                    __Cr_vector_Statement_ptr_35b77::size(body).wrapping_add(1),
                ) as isize),
            ),
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut y),
            __Cr_vector_Statement_ptr_35b77::end(&raw mut y),
        );
    }
    let fn_ = FunctionDecl(
        t,
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        false,
        true,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
    Push(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kFunction, false);
    // One run of the generator at `at`: a for-of loop over g(...), or manual
    // steps of it = g(...).
    let loop_ = Random::Coin(r);
    let run = GenGeneratorIterate_Lambda {
        t: &raw mut t,
        name: &raw mut name,
        np: &raw mut np,
        loop_: &raw const loop_,
        ctx,
        r,
    };
    if !Random::Chance(r, Tunable::call(kGeneratorIterateOptimizeChance.p())) {
        GenGeneratorIterate_Lambda::call(&raw const run, ctx, out);
        return true;
    }
    // Warm-up runs, then a run of the optimized code. The optimized code of a
    // generator function runs when next() resumes the generator.
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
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
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Id(t, name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    let counter = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(warmup, GenContext);
    GenContext::Inner(warmup, ctx, true, false);
    let _warmup = rt::guard(warmup);
    GenContext::Declare(warmup, counter, js_type::kNumber, false);
    let mut warmup_body = __Cr_vector_Statement_ptr_35b77::new();
    let _warmup_body = rt::guard(&raw mut warmup_body);
    GenGeneratorIterate_Lambda::call(&raw const run, warmup, &raw mut warmup_body);
    let warmups: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kGeneratorIterateMaxWarmups.p()).wrapping_sub(1), 0.5));
    Push(
        out,
        CountedLoop(
            t,
            counter,
            Num(t, warmups as f64) as *mut Expression,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut warmup_body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    {
        let mut t_4 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    if Random::Chance(r, Tunable::call(kGeneratorIterateTurbofanChance.p())) {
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
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [Id(t, name) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    GenGeneratorIterate_Lambda::call(&raw const run, ctx, out);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenGeneratorIterate_Lambda {
    pub t: *mut *mut Tree,
    pub name: *mut basic_string_view<i8, char_traits_i8>,
    pub np: *mut i32,
    pub loop_: *const bool,
    pub ctx: *mut GenContext,
    pub r: *mut Random,
}

impl GenGeneratorIterate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, at: *mut GenContext, into: *mut __Cr_vector_Statement_ptr_35b77) {
        let mut acg = CodeGen::new(at);
        let call = CodeGen::CallWithArguments(
            &raw mut acg,
            Id(*(*this).t, *(*this).name) as *mut Expression,
            (*(*this).np).wrapping_add(1),
        ) as *mut Expression;
        if *(*this).loop_ {
            let e = Builder::FreshName(
                (*(*this).ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::local!(loop_ctx, GenContext);
            GenContext::Inner(loop_ctx, at, true, false);
            let _loop_ctx = rt::guard(loop_ctx);
            GenContext::Declare(loop_ctx, e, js_type::kUnknown, false);
            let mut lcg = CodeGen::new(loop_ctx);
            rt::local!(lbody, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(
                lbody,
                &raw mut lcg,
                loop_ctx,
                1i32.wrapping_add(Random::SmallCount(
                    (*this).r,
                    Tunable::AsInt(kGeneratorIterateLoopMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            let _lbody = rt::guard(lbody);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                into,
                ForOf(
                    *(*this).t,
                    variable_kind::kConst,
                    e,
                    call,
                    Block(*(*this).t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(lbody)).0)
                        as *mut Statement,
                    false,
                ) as *mut Statement,
            );
            return;
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            into,
            CodeGen::Declare(
                &raw mut acg,
                call,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"it".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        let it_name = LastDeclared(at);
        let steps: i32 = 1i32.wrapping_add(Random::SmallCount(
            (*this).r,
            Tunable::AsInt(kGeneratorIterateMaxSteps.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..steps {
            if Random::Chance((*this).r, Tunable::call(kGeneratorIterateThrowChance.p())) {
                // The generator gets the exception at its yield, and it can catch
                // it there. Otherwise the try statement here catches it.
                {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                    let mut t_4 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                    rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        into,
                        Try(
                            *(*this).t,
                            {
                                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin_: {
                                            t_4 = [CodeGen::Stmt(
                                                &raw mut acg,
                                                CallMethod(
                                                    *(*this).t,
                                                    Id(*(*this).t, it_name) as *mut Expression,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"throw".as_ptr(),
                                                        __size_: 5,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    {
                                                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                            t_2.p(),
                                                            initializer_list::<*mut Expression> {
                                                                __begin_: {
                                                                    t_3 = [CodeGen::Value(
                                                                        &raw mut acg,
                                                                        js_type::kUnknown,
                                                                        1,
                                                                    )];
                                                                    &raw const t_3
                                                                }
                                                                    as *const *mut Expression,
                                                                __size_: 1,
                                                            },
                                                        );
                                                        t_2.live()
                                                    },
                                                ) as *mut Expression,
                                            )];
                                            &raw const t_4
                                        } as *const *mut Statement,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            },
                            Builder::FreshName(
                                (*(*this).ctx).builder,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"e".as_ptr(),
                                    __size_: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ),
                            {
                                *t_5.p() = __Cr_vector_Statement_ptr_35b77::new();
                                t_5.live()
                            },
                            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                        ) as *mut Statement,
                    );
                }
                continue;
            }
            let mut args = __Cr_vector_Expression_ptr_1a37f::new();
            let _args = rt::guard(&raw mut args);
            if Random::Coin((*this).r) {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    CodeGen::Value(&raw mut acg, js_type::kUnknown, 1),
                );
            }
            let step: *const i8 = if Random::Chance((*this).r, Tunable::call(kGeneratorIterateNextChance.p())) {
                c"next".as_ptr()
            } else {
                c"return".as_ptr()
            };
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                into,
                CodeGen::Declare(
                    &raw mut acg,
                    CallMethod(
                        *(*this).t,
                        Id(*(*this).t, it_name) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(step),
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
                    ) as *mut Expression,
                    js_type::kObject,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
    }
}

pub static kPromiseThenResolveChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseThenResolveChance() {
    Tunable::ctor(
        kPromiseThenResolveChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseThen.resolve_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of Promise.resolve rather than Promise.reject when no promise variable is visible"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseThenMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseThenMaxStatements() {
    Tunable::ctor(
        kPromiseThenMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseThen.max_statements".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the fulfillment callback before its return".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseThenThenChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseThenThenChance() {
    Tunable::ctor(
        kPromiseThenThenChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseThen.then_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of .then rather than .finally".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenPromiseThen(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let p = CodeGen::Variable(cg, js_type::kPromise);
    let promise: *mut Expression = if !p.is_null() {
        p as *mut Expression
    } else {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Promise".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                if Random::Chance(r, Tunable::call(kPromiseThenResolveChance.p())) {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"resolve".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"reject".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    }
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
    };
    let p = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"v".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, false, false);
    let _nested = rt::guard(nested);
    GenContext::Declare(nested, p, js_type::kUnknown, false);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut inner,
        nested,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseThenMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement,
    );
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    {
        let mut t_4 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_3, vector_string_view);
        rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
        vector_string_view::__Cr_ctor_T_494ed(
            t_3.p(),
            initializer_list_string_view {
                __begin_: {
                    t_4 = [p];
                    &raw const t_4
                } as *const basic_string_view<i8, char_traits_i8>,
                __size_: 1,
            },
        );
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[Arrow(
                    t,
                    t_3.live(),
                    {
                        *t_5.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                        t_5.live()
                    },
                    false,
                ) as *mut Expression] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size_: 1,
            },
        );
    }
    let _args = rt::guard(args);
    if Random::Coin(r) {
        let e = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"e".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        {
            let mut t_7 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_6, vector_string_view);
            vector_string_view::__Cr_ctor_T_494ed(
                t_6.p(),
                initializer_list_string_view {
                    __begin_: {
                        t_7 = [e];
                        &raw const t_7
                    } as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 1,
                },
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                args,
                ArrowExpr(t, t_6.live(), Id(t, e) as *mut Expression, false) as *mut Expression,
            );
        }
    }
    let call = CallMethod(
        t,
        promise,
        if Random::Chance(r, Tunable::call(kPromiseThenThenChance.p())) {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"then".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"finally".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            }
        },
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
    ) as *mut Expression;
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kPromise,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(out, CodeGen::Stmt(cg, call));
    }
    true
}

pub unsafe fn GenStringOps(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let s = CodeGen::Value(cg, js_type::kString, 1);
    let v: *mut Expression = match Random::Index(r, 6) {
        0 => Binary(t, binary_op::kAdd, s, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression,
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                s,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"repeat".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::Integer(cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        2 => Index(t, s, CodeGen::Integer(cg)) as *mut Expression,
        3 => {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[c"InternalizeString".as_ptr(), c"FlattenString".as_ptr()] as *const [*const i8; 2]
                            as *const *const i8,
                        __size_: 2,
                    },
                )),
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [s];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        4 => {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                s,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"charCodeAt".as_ptr(),
                            c"codePointAt".as_ptr(),
                            c"at".as_ptr(),
                            c"slice".as_ptr(),
                            c"indexOf".as_ptr(),
                            c"split".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size_: 6,
                    },
                )),
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_6 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
        _ => {
            let target_str: *mut Expression = if Random::Coin(r) {
                s
            } else {
                Str(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"áḅc̄".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression
            };
            {
                let mut t_8 = rt::room!([*const i8; 4]);
                let mut t_9 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                CallMethod(
                    t,
                    target_str,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"normalize".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [c"NFC".as_ptr(), c"NFD".as_ptr(), c"NFKC".as_ptr(), c"NFKD".as_ptr()];
                                    t_9 = [Str(
                                        t,
                                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                                            Random::Pick_87::<*const i8>(
                                                r,
                                                initializer_list::<*const i8> {
                                                    __begin_: &raw const t_8 as *const *const i8,
                                                    __size_: 4,
                                                },
                                            ),
                                        ),
                                    ) as *mut Expression];
                                    &raw const t_9
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    },
                ) as *mut Expression
            }
        }
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"s".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub static kIntlOpsMaxCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIntlOpsMaxCalls() {
    Tunable::ctor(
        kIntlOpsMaxCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IntlOps.max_calls".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most method calls on the Intl object after its construction".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIntlOpsGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIntlOpsGuardChance() {
    Tunable::ctor(
        kIntlOpsGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IntlOps.guard_chance".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a call is wrapped in try/catch (values from the program can make it throw)"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

/// One Intl service: a constructor, consistent options and its methods. The
/// locales and options are valid, so that ICU's locale and formatting code
/// runs instead of the argument checks.
pub unsafe fn GenIntlOps(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let mut str_ = GenIntlOps_Lambda_4224 { t: &raw mut t };
    let locale = GenIntlOps_Lambda_4225 { str_: &raw mut str_, r, t: &raw mut t };
    let option = GenIntlOps_Lambda_4260 { t: &raw mut t, str_: &raw mut str_, r };
    let mut number = GenIntlOps_Lambda_4265 { r, cg };
    let string = GenIntlOps_Lambda_4268 { r, cg };
    let date = GenIntlOps_Lambda_4271 { t: &raw mut t, r, number: &raw mut number };
    let mut props = __Cr_vector_Node_ptr_bfb49::new();
    let _props = rt::guard(&raw mut props);
    let mut methods = vector_pair_string_view_i32::new(); // name, kind of argument
    let _methods = rt::guard(&raw mut methods);
    let ctor: basic_string_view<i8, char_traits_i8>;
    match Random::Index(r, 10) {
        0 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"NumberFormat".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            };
            let style = Random::Pick_87::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin_: &[c"decimal".as_ptr(), c"percent".as_ptr(), c"currency".as_ptr(), c"unit".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size_: 4,
                },
            );
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut props,
                Prop(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"style".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    GenIntlOps_Lambda_4224::call(
                        &raw const str_,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(style),
                    ),
                ) as *mut Node,
            );
            if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(style),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"currency".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"currency".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"EUR".as_ptr(), c"JPY".as_ptr(), c"USD".as_ptr(), c"BHD".as_ptr(), c"CHF".as_ptr()]
                            as *const [*const i8; 5] as *const *const i8,
                        __size_: 5,
                    },
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"currencyDisplay".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"symbol".as_ptr(), c"code".as_ptr(), c"name".as_ptr(), c"narrowSymbol".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size_: 4,
                    },
                );
            }
            if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(style),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"unit".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"unit".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"kilometer-per-hour".as_ptr(),
                            c"liter".as_ptr(),
                            c"byte".as_ptr(),
                            c"percent".as_ptr(),
                            c"celsius".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size_: 5,
                    },
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"unitDisplay".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"short".as_ptr(), c"long".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                );
            }
            if Random::Coin(r) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"notation".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"standard".as_ptr(),
                            c"scientific".as_ptr(),
                            c"engineering".as_ptr(),
                            c"compact".as_ptr(),
                        ] as *const [*const i8; 4] as *const *const i8,
                        __size_: 4,
                    },
                );
            }
            if Random::Coin(r) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"signDisplay".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"auto".as_ptr(),
                            c"always".as_ptr(),
                            c"exceptZero".as_ptr(),
                            c"negative".as_ptr(),
                            c"never".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size_: 5,
                    },
                );
            }
            if Random::Coin(r) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"roundingMode".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"ceil".as_ptr(),
                            c"floor".as_ptr(),
                            c"halfEven".as_ptr(),
                            c"halfExpand".as_ptr(),
                            c"trunc".as_ptr(),
                        ] as *const [*const i8; 5] as *const *const i8,
                        __size_: 5,
                    },
                );
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut props,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"maximumFractionDigits".as_ptr(),
                            __size_: 21,
                            _of: std::marker::PhantomData,
                        },
                        Num(t, Random::Index(r, 6) as f64) as *mut Expression,
                    ) as *mut Node,
                );
            }
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"format".as_ptr() as *const [i8; 7],
                            kNumberArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<14>(
                            c"formatToParts".as_ptr() as *const [i8; 14],
                            kNumberArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<12>(
                            c"formatRange".as_ptr() as *const [i8; 12],
                            kTwoNumbers,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 4]
                        as *const pair_const_string_view_i32,
                    __size_: 4,
                },
            );
        }
        1 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"DateTimeFormat".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            };
            if Random::Coin(r) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"dateStyle".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"full".as_ptr(), c"long".as_ptr(), c"medium".as_ptr(), c"short".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size_: 4,
                    },
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"timeStyle".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"full".as_ptr(), c"long".as_ptr(), c"medium".as_ptr(), c"short".as_ptr()]
                            as *const [*const i8; 4] as *const *const i8,
                        __size_: 4,
                    },
                );
            } else {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"weekday".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"hour".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"numeric".as_ptr(), c"2-digit".as_ptr()] as *const [*const i8; 2]
                            as *const *const i8,
                        __size_: 2,
                    },
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"era".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                );
                if Random::Coin(r) {
                    __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                        &raw mut props,
                        Prop(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"fractionalSecondDigits".as_ptr(),
                                __size_: 22,
                                _of: std::marker::PhantomData,
                            },
                            Num(t, 1usize.wrapping_add(Random::Index(r, 3)) as f64) as *mut Expression,
                        ) as *mut Node,
                    );
                }
            }
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"timeZone".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"UTC".as_ptr(),
                        c"Asia/Kolkata".as_ptr(),
                        c"America/New_York".as_ptr(),
                        c"Europe/Berlin".as_ptr(),
                        c"Pacific/Chatham".as_ptr(),
                    ] as *const [*const i8; 5] as *const *const i8,
                    __size_: 5,
                },
            );
            if Random::Coin(r) {
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"calendar".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[
                            c"gregory".as_ptr(),
                            c"islamic".as_ptr(),
                            c"hebrew".as_ptr(),
                            c"japanese".as_ptr(),
                            c"chinese".as_ptr(),
                            c"ethiopic".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size_: 6,
                    },
                );
            }
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"format".as_ptr() as *const [i8; 7],
                            kDateArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<14>(
                            c"formatToParts".as_ptr() as *const [i8; 14],
                            kDateArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<12>(
                            c"formatRange".as_ptr() as *const [i8; 12],
                            kTwoDates,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<19>(
                            c"formatRangeToParts".as_ptr() as *const [i8; 19],
                            kTwoDates,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 5]
                        as *const pair_const_string_view_i32,
                    __size_: 5,
                },
            );
        }
        2 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"Collator".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"sensitivity".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"base".as_ptr(), c"accent".as_ptr(), c"case".as_ptr(), c"variant".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size_: 4,
                },
            );
            if Random::Coin(r) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut props,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"numeric".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        Bool(t, Random::Coin(r)) as *mut Expression,
                    ) as *mut Node,
                );
                GenIntlOps_Lambda_4260::call(
                    &raw const option,
                    &raw mut props,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"caseFirst".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    initializer_list::<*const i8> {
                        __begin_: &[c"upper".as_ptr(), c"lower".as_ptr(), c"false".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                );
            }
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"usage".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"sort".as_ptr(), c"search".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size_: 2,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<8>(
                            c"compare".as_ptr() as *const [i8; 8],
                            kTwoStrings,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 2]
                        as *const pair_const_string_view_i32,
                    __size_: 2,
                },
            );
        }
        3 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"PluralRules".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"type".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"cardinal".as_ptr(), c"ordinal".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size_: 2,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"select".as_ptr() as *const [i8; 7],
                            kNumberArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<12>(
                            c"selectRange".as_ptr() as *const [i8; 12],
                            kTwoNumbers,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 3]
                        as *const pair_const_string_view_i32,
                    __size_: 3,
                },
            );
        }
        4 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"RelativeTimeFormat".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"numeric".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"always".as_ptr(), c"auto".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size_: 2,
                },
            );
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"style".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size_: 3,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"format".as_ptr() as *const [i8; 7],
                            kUnit,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<14>(
                            c"formatToParts".as_ptr() as *const [i8; 14],
                            kUnit,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 3]
                        as *const pair_const_string_view_i32,
                    __size_: 3,
                },
            );
        }
        5 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"ListFormat".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"type".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"conjunction".as_ptr(), c"disjunction".as_ptr(), c"unit".as_ptr()]
                        as *const [*const i8; 3] as *const *const i8,
                    __size_: 3,
                },
            );
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"style".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size_: 3,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"format".as_ptr() as *const [i8; 7],
                            kStringList,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<14>(
                            c"formatToParts".as_ptr() as *const [i8; 14],
                            kStringList,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 3]
                        as *const pair_const_string_view_i32,
                    __size_: 3,
                },
            );
        }
        6 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"DisplayNames".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"type".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"region".as_ptr(),
                        c"language".as_ptr(),
                        c"script".as_ptr(),
                        c"currency".as_ptr(),
                        c"calendar".as_ptr(),
                        c"dateTimeField".as_ptr(),
                    ] as *const [*const i8; 6] as *const *const i8,
                    __size_: 6,
                },
            );
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"fallback".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"code".as_ptr(), c"none".as_ptr()] as *const [*const i8; 2] as *const *const i8,
                    __size_: 2,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<3>(
                            c"of".as_ptr() as *const [i8; 3],
                            kStringArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 2]
                        as *const pair_const_string_view_i32,
                    __size_: 2,
                },
            );
        }
        7 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"Segmenter".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"granularity".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"grapheme".as_ptr(), c"word".as_ptr(), c"sentence".as_ptr()] as *const [*const i8; 3]
                        as *const *const i8,
                    __size_: 3,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<8>(
                            c"segment".as_ptr() as *const [i8; 8],
                            kStringArg,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 2]
                        as *const pair_const_string_view_i32,
                    __size_: 2,
                },
            );
        }
        8 => {
            ctor = basic_string_view::<i8, char_traits_i8> {
                __data_: c"DurationFormat".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            };
            GenIntlOps_Lambda_4260::call(
                &raw const option,
                &raw mut props,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"style".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                initializer_list::<*const i8> {
                    __begin_: &[c"long".as_ptr(), c"short".as_ptr(), c"narrow".as_ptr(), c"digital".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size_: 4,
                },
            );
            vector_pair_string_view_i32::__Cr_op_assign_T_a3ac5(
                &raw mut methods,
                initializer_list::<pair_const_string_view_i32> {
                    __begin_: &[
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<7>(
                            c"format".as_ptr() as *const [i8; 7],
                            kNone,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<14>(
                            c"formatToParts".as_ptr() as *const [i8; 14],
                            kNone,
                        ),
                        pair_const_string_view_i32::new_i8_array_ref_Enum_ref_155::<16>(
                            c"resolvedOptions".as_ptr() as *const [i8; 16],
                            kNone,
                        ),
                    ] as *const [pair_const_string_view_i32; 3]
                        as *const pair_const_string_view_i32,
                    __size_: 3,
                },
            );
        }
        _ => {
            // Primitive methods that take locales and options.
            let v: *mut Expression = match Random::Index(r, 4) {
                0 => {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        GenIntlOps_Lambda_4265::call(&raw const number),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"toLocaleString".as_ptr(),
                            __size_: 14,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [GenIntlOps_Lambda_4225::call(&raw const locale)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression
                }
                1 => {
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        GenIntlOps_Lambda_4271::call(&raw const date),
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[c"toLocaleDateString".as_ptr(), c"toLocaleTimeString".as_ptr()]
                                    as *const [*const i8; 2]
                                    as *const *const i8,
                                __size_: 2,
                            },
                        )),
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_4 = [GenIntlOps_Lambda_4225::call(&raw const locale)];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                }
                2 => {
                    let mut t_6 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        GenIntlOps_Lambda_4268::call(&raw const string),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"localeCompare".as_ptr(),
                            __size_: 13,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_5.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_6 = [
                                            GenIntlOps_Lambda_4268::call(&raw const string),
                                            GenIntlOps_Lambda_4225::call(&raw const locale),
                                        ];
                                        &raw const t_6
                                    } as *const *mut Expression,
                                    __size_: 2,
                                },
                            );
                            t_5.live()
                        },
                    ) as *mut Expression
                }
                _ => {
                    let mut t_8 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        GenIntlOps_Lambda_4268::call(&raw const string),
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[c"toLocaleUpperCase".as_ptr(), c"toLocaleLowerCase".as_ptr()]
                                    as *const [*const i8; 2]
                                    as *const *const i8,
                                __size_: 2,
                            },
                        )),
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_7.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_8 = [GenIntlOps_Lambda_4225::call(&raw const locale)];
                                        &raw const t_8
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_7.live()
                        },
                    ) as *mut Expression
                }
            };
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                v,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"loc".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kIntlOpsGuardChance.p()),
            );
            return true;
        }
    }
    // const f = new Intl.X(locales, {...});
    let construct: *mut Expression = {
        rt::temp!(t_10, __Cr_vector_Node_ptr_bfb49);
        let mut t_11 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
        New(
            t,
            Member(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Intl".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                ctor,
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_9.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_11 = [
                                GenIntlOps_Lambda_4225::call(&raw const locale),
                                Object(t, {
                                    *t_10.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut props);
                                    t_10.live()
                                }) as *mut Expression,
                            ];
                            &raw const t_11
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_9.live()
            },
        ) as *mut Expression
    };
    let decl = CodeGen::Declare(
        cg,
        construct,
        js_type::kObject,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"intl".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    Push(out, decl);
    let name = (*Node::Cast::<Identifier>(
        (**vector_VariableDeclarator_ptr::op_index(
            &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    let calls: i32 = 1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kIntlOpsMaxCalls.p()) as usize) as i32);
    for _ in 0..calls {
        let method = vector_pair_string_view_i32::op_index(
            &raw mut methods,
            Random::Index(r, vector_pair_string_view_i32::size(&raw const methods)),
        ) as *const pair_const_string_view_i32;
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        match (*method).second as GenIntlOps_Enum {
            kNumberArg => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[if Random::Chance(r, 0.2) {
                            CodeGen::BigInt(cg)
                        } else {
                            GenIntlOps_Lambda_4265::call(&raw const number)
                        }] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size_: 1,
                    },
                );
            }
            kStringArg => {
                let mut t_12 = rt::room!([*const i8; 7]);
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[if Random::Chance(r, 0.5) {
                            t_12 = [
                                c"US".as_ptr(),
                                c"de".as_ptr(),
                                c"Latn".as_ptr(),
                                c"EUR".as_ptr(),
                                c"gregory".as_ptr(),
                                c"era".as_ptr(),
                                c"áb😀c d.".as_ptr(),
                            ];
                            GenIntlOps_Lambda_4224::call(
                                &raw const str_,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<
                                    *const i8,
                                >(
                                    r,
                                    initializer_list::<*const i8> {
                                        __begin_: &raw const t_12 as *const *const i8,
                                        __size_: 7,
                                    },
                                )),
                            )
                        } else {
                            GenIntlOps_Lambda_4268::call(&raw const string)
                        }] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size_: 1,
                    },
                );
            }
            kDateArg => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[GenIntlOps_Lambda_4271::call(&raw const date)] as *const [*mut Expression; 1]
                            as *const *mut Expression,
                        __size_: 1,
                    },
                );
            }
            kTwoNumbers => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[
                            GenIntlOps_Lambda_4265::call(&raw const number),
                            GenIntlOps_Lambda_4265::call(&raw const number),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size_: 2,
                    },
                );
            }
            kTwoDates => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[
                            GenIntlOps_Lambda_4271::call(&raw const date),
                            GenIntlOps_Lambda_4271::call(&raw const date),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size_: 2,
                    },
                );
            }
            kTwoStrings => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[
                            GenIntlOps_Lambda_4268::call(&raw const string),
                            GenIntlOps_Lambda_4268::call(&raw const string),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size_: 2,
                    },
                );
            }
            kStringList => {
                let mut t_14 = rt::room!([*mut Expression; 3]);
                rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[Array(t, {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_13.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_14 = [
                                            GenIntlOps_Lambda_4268::call(&raw const string),
                                            GenIntlOps_Lambda_4268::call(&raw const string),
                                            GenIntlOps_Lambda_4224::call(
                                                &raw const str_,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"x".as_ptr(),
                                                    __size_: 1,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ),
                                        ];
                                        &raw const t_14
                                    } as *const *mut Expression,
                                    __size_: 3,
                                },
                            );
                            t_13.live()
                        }) as *mut Expression] as *const [*mut Expression; 1]
                            as *const *mut Expression,
                        __size_: 1,
                    },
                );
            }
            kUnit => {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[
                            GenIntlOps_Lambda_4265::call(&raw const number),
                            GenIntlOps_Lambda_4224::call(
                                &raw const str_,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<
                                    *const i8,
                                >(
                                    r,
                                    initializer_list::<*const i8> {
                                        __begin_: &[
                                            c"second".as_ptr(),
                                            c"minutes".as_ptr(),
                                            c"day".as_ptr(),
                                            c"quarter".as_ptr(),
                                            c"years".as_ptr(),
                                        ] as *const [*const i8; 5]
                                            as *const *const i8,
                                        __size_: 5,
                                    },
                                )),
                            ),
                        ] as *const [*mut Expression; 2] as *const *mut Expression,
                        __size_: 2,
                    },
                );
            }
            _ => {
                if op_eq_i8_char_traits_i8_1(
                    ctor,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DurationFormat".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    },
                ) && !op_eq_i8_char_traits_i8_1(
                    (*method).first,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"resolvedOptions".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    {
                        let mut t_16 = rt::room!([*mut Node; 2]);
                        rt::temp!(t_15, __Cr_vector_Node_ptr_bfb49);
                        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                            &raw mut args,
                            initializer_list::<*mut Expression> {
                                __begin_: &[Object(t, {
                                    __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                        t_15.p(),
                                        initializer_list::<*mut Node> {
                                            __begin_: {
                                                t_16 = [
                                                    Prop(
                                                        t,
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"hours".as_ptr(),
                                                            __size_: 5,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        Num(t, Random::Index(r, 30) as f64) as *mut Expression,
                                                    ) as *mut Node,
                                                    Prop(
                                                        t,
                                                        basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"minutes".as_ptr(),
                                                            __size_: 7,
                                                            _of: std::marker::PhantomData,
                                                        },
                                                        GenIntlOps_Lambda_4265::call(&raw const number),
                                                    ) as *mut Node,
                                                ];
                                                &raw const t_16
                                            } as *const *mut Node,
                                            __size_: 2,
                                        },
                                    );
                                    t_15.live()
                                }) as *mut Expression]
                                    as *const [*mut Expression; 1]
                                    as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                    }
                }
            }
        }
        let mut call = CallMethod(
            t,
            Id(t, name) as *mut Expression,
            (*method).first,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
        ) as *mut Expression;
        if op_eq_i8_char_traits_i8_1(
            (*method).first,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"segment".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) && Random::Coin(r)
        {
            {
                let mut t_18 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
                call = Array(t, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_18 = [Spread(t, call) as *mut Expression];
                                &raw const t_18
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_17.live()
                }) as *mut Expression;
            } // iterate the segments
        }
        CodeGen::DeclareMaybeGuarded(
            cg,
            out,
            call,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
            Tunable::call(kIntlOpsGuardChance.p()),
        );
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4224 {
    pub t: *mut *mut Tree,
}

impl GenIntlOps_Lambda_4224 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: basic_string_view<i8, char_traits_i8>) -> *mut Expression {
        Str(*(*this).t, s) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4225 {
    pub str_: *mut GenIntlOps_Lambda_4224,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
}

impl GenIntlOps_Lambda_4225 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let pick = GenIntlOps_Lambda_call_Lambda { str_: (*this).str_, r: (*this).r };
        match Random::Index((*this).r, 5) {
            0 => Undefined(*(*this).t) as *mut Expression,
            1 => {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Array(*(*this).t, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [
                                    GenIntlOps_Lambda_call_Lambda::call(&raw const pick),
                                    GenIntlOps_Lambda_call_Lambda::call(&raw const pick),
                                ];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                }) as *mut Expression
            }
            _ => GenIntlOps_Lambda_call_Lambda::call(&raw const pick),
        }
    }
}

pub static GenIntlOps_Lambda_call_kLocales: rt::Const<[*const i8; 22]> = rt::Const::new([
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
pub struct GenIntlOps_Lambda_call_Lambda {
    pub str_: *mut GenIntlOps_Lambda_4224,
    pub r: *mut Random,
}

impl GenIntlOps_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        GenIntlOps_Lambda_4224::call(
            (*this).str_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                *(GenIntlOps_Lambda_call_kLocales.p() as *const *const i8)
                    .add(Random::Index((*this).r, size_of::<[*const i8; 22]>() / size_of::<*const i8>())),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4260 {
    pub t: *mut *mut Tree,
    pub str_: *mut GenIntlOps_Lambda_4224,
    pub r: *mut Random,
}

impl GenIntlOps_Lambda_4260 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        props: *mut __Cr_vector_Node_ptr_bfb49,
        key: basic_string_view<i8, char_traits_i8>,
        values: initializer_list<*const i8>,
    ) {
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            props,
            Prop(
                *(*this).t,
                key,
                GenIntlOps_Lambda_4224::call(
                    (*this).str_,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                        *values.begin().add(Random::Index((*this).r, values.size())),
                    ),
                ),
            ) as *mut Node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4265 {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl GenIntlOps_Lambda_4265 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if Random::Coin((*this).r) {
            CodeGen::Value((*this).cg, js_type::kNumber, 1)
        } else {
            CodeGen::Number((*this).cg)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4268 {
    pub r: *mut Random,
    pub cg: *mut CodeGen,
}

impl GenIntlOps_Lambda_4268 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if Random::Coin((*this).r) {
            CodeGen::Value((*this).cg, js_type::kString, 1)
        } else {
            CodeGen::String_((*this).cg)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenIntlOps_Lambda_4271 {
    pub t: *mut *mut Tree,
    pub r: *mut Random,
    pub number: *mut GenIntlOps_Lambda_4265,
}

impl GenIntlOps_Lambda_4271 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        New(
            *(*this).t,
            Id(
                *(*this).t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Date".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_2 = [if Random::Coin((*this).r) {
                                GenIntlOps_Lambda_4265::call((*this).number)
                            } else {
                                Num(*(*this).t, 1.7e12 + Random::Range((*this).r, 0, 1000000) as f64) as *mut Expression
                            }];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
        ) as *mut Expression
    }
}

pub type GenIntlOps_Enum = u32;
pub const kNumberArg: GenIntlOps_Enum = 0;
pub const kStringArg: GenIntlOps_Enum = 1;
pub const kDateArg: GenIntlOps_Enum = 2;
pub const kTwoNumbers: GenIntlOps_Enum = 3;
pub const kTwoDates: GenIntlOps_Enum = 4;
pub const kTwoStrings: GenIntlOps_Enum = 5;
pub const kStringList: GenIntlOps_Enum = 6;
pub const kNone: GenIntlOps_Enum = 7;
pub const kUnit: GenIntlOps_Enum = 8;

pub static kTypedArrayOpsMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTypedArrayOpsMaxArgs() {
    Tunable::ctor(
        kTypedArrayOpsMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TypedArrayOps.max_args".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments passed to a typed array method".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenTypedArrayOps(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut ta = CodeGen::Variable(cg, js_type::kTypedArray);
    if ta.is_null() {
        let ctor = CodeGen::Construct(cg, js_type::kTypedArray);
        if ctor.is_null() {
            return false;
        }
        let decl = CodeGen::Declare(
            cg,
            ctor,
            js_type::kTypedArray,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ta".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        );
        Push(out, decl);
        ta = Id(
            t,
            (*Node::Cast::<Identifier>(
                (**vector_VariableDeclarator_ptr::op_index(
                    &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let a = Id(t, (*ta).name);
    rt::local!(all_kinds, vector_const_i8_ptr);
    vector_const_i8_ptr::__Cr_ctor_T_494ed(
        all_kinds,
        initializer_list::<*const i8> {
            __begin_: &[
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
                c"BigUint64Array".as_ptr(),
            ] as *const [*const i8; 11] as *const *const i8,
            __size_: 11,
        },
    );
    let _all_kinds = rt::guard(all_kinds);
    if !Environment::Global(
        CodeGen::env(cg),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Float16Array".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    )
    .is_null()
    {
        vector_const_i8_ptr::__Cr_push_back_T_780bf(all_kinds, c"Float16Array".as_ptr());
    }
    let random_kind = *Random::Pick_83::<*const i8>(r, all_kinds);
    match Random::Index(r, 8) {
        0 => {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Index(t, a as *mut Expression, CodeGen::Integer(cg)) as *mut Expression,
                        CodeGen::Value(cg, js_type::kNumber, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        1 => {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    Index(t, a as *mut Expression, CodeGen::Integer(cg)) as *mut Expression,
                    js_type::kNumber,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        2 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Native(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"ArrayBufferDetach".as_ptr(),
                            __size_: 17,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [Member(
                                            t,
                                            a as *mut Expression,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"buffer".as_ptr(),
                                                __size_: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
        3 => {
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    CallMethod(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[c"fill".as_ptr(), c"map".as_ptr(), c"sort".as_ptr()]
                                    as *const [*const i8; 3]
                                    as *const *const i8,
                                __size_: 3,
                            },
                        )),
                        {
                            CodeGen::Arguments_i32(t_3.p(), cg, 0, Tunable::AsInt(kTypedArrayOpsMaxArgs.p()));
                            t_3.live()
                        },
                    ) as *mut Expression,
                    js_type::kUnknown,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        4 => {
            // original new from buffer, modified to use all kinds
            {
                let mut t_5 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        New(
                            t,
                            Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(random_kind))
                                as *mut Expression,
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_4.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_5 = [Member(
                                                t,
                                                a as *mut Expression,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"buffer".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ) as *mut Expression];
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
                            __data_: c"ta".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
        }
        5 => {
            // set with another typed array or plain array
            let source: *mut Expression = if Random::Coin(r) {
                CodeGen::Value(cg, js_type::kArray, 1)
            } else {
                CodeGen::Value(cg, js_type::kTypedArray, 1)
            };
            {
                let mut t_7 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Stmt(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"set".as_ptr(),
                                __size_: 3,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_6.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_7 = [source];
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
        }
        6 => {
            // constructors from another typed array, from, of, subarray, slice across
            // element kinds
            let op = Random::Pick_87::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin_: &[
                        c"from".as_ptr(),
                        c"of".as_ptr(),
                        c"subarray".as_ptr(),
                        c"slice".as_ptr(),
                        c"constructor".as_ptr(),
                    ] as *const [*const i8; 5] as *const *const i8,
                    __size_: 5,
                },
            );
            if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"constructor".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_9 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_8, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            New(
                                t,
                                Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(random_kind))
                                    as *mut Expression,
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_8.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_9 = [a as *mut Expression];
                                                &raw const t_9
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ) as *mut Expression,
                            js_type::kTypedArray,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ta".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            } else if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"from".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"of".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ) {
                let arg: *mut Expression = if op_eq_i8_char_traits_i8_1(
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"from".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    a as *mut Expression
                } else {
                    Spread(t, a as *mut Expression) as *mut Expression
                };
                {
                    let mut t_11 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_10, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            CallMethod(
                                t,
                                Id(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(random_kind))
                                    as *mut Expression,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_10.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_11 = [arg];
                                                &raw const t_11
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ) as *mut Expression,
                            js_type::kTypedArray,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ta".as_ptr(),
                                __size_: 2,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            } else {
                // subarray, slice
                {
                    let mut t_13 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_12, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            CallMethod(
                                t,
                                a as *mut Expression,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_12.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_13 = [CodeGen::Integer(cg), CodeGen::Integer(cg)];
                                                &raw const t_13
                                            }
                                                as *const *mut Expression,
                                            __size_: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                            ) as *mut Expression,
                            js_type::kUnknown,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
        }
        _ => {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    Member(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[
                                    c"length".as_ptr(),
                                    c"byteLength".as_ptr(),
                                    c"byteOffset".as_ptr(),
                                    c"buffer".as_ptr(),
                                ] as *const [*const i8; 4]
                                    as *const *const i8,
                                __size_: 4,
                            },
                        )),
                    ) as *mut Expression,
                    js_type::kUnknown,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
    }
    true
}

pub static kFrozenArrayOpsMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kFrozenArrayOpsMaxArgs() {
    Tunable::ctor(
        kFrozenArrayOpsMaxArgs.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.FrozenArrayOps.max_args".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most arguments passed to a frozen array method".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenFrozenArrayOps(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let arr = CodeGen::ArrayLiteral(cg, 1);
    let sealed_or_frozen: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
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
            if Random::Coin(r) {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"freeze".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"seal".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                }
            },
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_2 = [arr];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
        ) as *mut Expression
    };
    let decl = CodeGen::Declare(
        cg,
        sealed_or_frozen,
        js_type::kArray,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"farr".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    Push(out, decl);
    let a = Id(
        t,
        (*Node::Cast::<Identifier>(
            (**vector_VariableDeclarator_ptr::op_index(
                &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    match Random::Index(r, 3) {
        0 => {
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    CallMethod(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[c"includes".as_ptr(), c"indexOf".as_ptr()] as *const [*const i8; 2]
                                    as *const *const i8,
                                __size_: 2,
                            },
                        )),
                        {
                            CodeGen::Arguments_i32(t_3.p(), cg, 1, 2);
                            t_3.live()
                        },
                    ) as *mut Expression,
                    js_type::kUnknown,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        1 => {
            rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    CallMethod(
                        t,
                        a as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"concat".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        {
                            CodeGen::Arguments_i32(t_4.p(), cg, 1, Tunable::AsInt(kFrozenArrayOpsMaxArgs.p()));
                            t_4.live()
                        },
                    ) as *mut Expression,
                    js_type::kUnknown,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        _ => {
            let obj: *mut Expression = {
                let mut t_6 = rt::room!([*mut Node; 3]);
                rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    t_5.p(),
                    initializer_list::<*mut Node> {
                        __begin_: {
                            t_6 = [
                                Prop_Expression_ptr(
                                    t,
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
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"isConcatSpreadable".as_ptr(),
                                            __size_: 18,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    Bool(t, Random::Coin(r)) as *mut Expression,
                                    true,
                                ) as *mut Node,
                                Prop(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"length".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    CodeGen::Integer(cg),
                                ) as *mut Node,
                                Prop(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"0".as_ptr(),
                                        __size_: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                ) as *mut Node,
                            ];
                            &raw const t_6
                        } as *const *mut Node,
                        __size_: 3,
                    },
                );
                Object(t, t_5.live()) as *mut Expression
            };
            {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        CallMethod(
                            t,
                            a as *mut Expression,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"concat".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_7.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_8 = [obj];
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
                    ),
                );
            }
        }
    }
    true
}

pub static kTemporalOpsMaxCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTemporalOpsMaxCalls() {
    Tunable::ctor(
        kTemporalOpsMaxCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TemporalOps.max_calls".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most method calls on the Temporal object after its construction".as_ptr(),
            __size_: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kTemporalOpsGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTemporalOpsGuardChance() {
    Tunable::ctor(
        kTemporalOpsGuardChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.TemporalOps.guard_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a call is wrapped in try/catch (values from the program can make it throw)"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenTemporalOps(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let create_temporal = GenTemporalOps_Lambda { t: &raw mut t, r };
    let mut ctors: [*const i8; 6] = [
        c"PlainDate".as_ptr(),
        c"PlainTime".as_ptr(),
        c"PlainDateTime".as_ptr(),
        c"ZonedDateTime".as_ptr(),
        c"Instant".as_ptr(),
        c"Duration".as_ptr(),
    ];
    let ctor =
        *(&raw mut ctors as *mut *const i8).add(Random::Index(r, size_of::<[*const i8; 6]>() / size_of::<*const i8>()));
    let construct = GenTemporalOps_Lambda::call(&raw const create_temporal, ctor);
    let decl = CodeGen::Declare(
        cg,
        construct,
        js_type::kObject,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"temp".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    Push(out, decl);
    let a = Id(
        t,
        (*Node::Cast::<Identifier>(
            (**vector_VariableDeclarator_ptr::op_index(
                &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                0,
            ))
            .target as *mut Node,
        ))
        .name,
    );
    let calls: i32 = 1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kTemporalOpsMaxCalls.p()) as usize) as i32);
    for _ in 0..calls {
        rt::local!(all_methods, vector_const_i8_ptr);
        vector_const_i8_ptr::__Cr_ctor_T_494ed(
            all_methods,
            initializer_list::<*const i8> {
                __begin_: &[
                    c"add".as_ptr(),
                    c"subtract".as_ptr(),
                    c"with".as_ptr(),
                    c"round".as_ptr(),
                    c"compare".as_ptr(),
                    c"toString".as_ptr(),
                ] as *const [*const i8; 6] as *const *const i8,
                __size_: 6,
            },
        );
        let _all_methods = rt::guard(all_methods);
        if !op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Duration".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            vector_const_i8_ptr::__Cr_push_back_T_780bf(all_methods, c"since".as_ptr());
            vector_const_i8_ptr::__Cr_push_back_T_780bf(all_methods, c"until".as_ptr());
        }
        let method = *Random::Pick_83::<*const i8>(r, all_methods);
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"compare".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[a as *mut Expression, GenTemporalOps_Lambda::call(&raw const create_temporal, ctor)]
                        as *const [*mut Expression; 2] as *const *mut Expression,
                    __size_: 2,
                },
            );
            let call = CallMethod(
                t,
                Member(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Temporal".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kNumber,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"toString".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            if Random::Coin(r) {
                {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_1.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_2 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"fractionalSecondDigits".as_ptr(),
                                                    __size_: 22,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Str(
                                                    t,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"auto".as_ptr(),
                                                        __size_: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_2
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_1.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            }
            let call = CallMethod(
                t,
                a as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kString,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"with".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainDate".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainDateTime".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ) || op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ZonedDateTime".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_4 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_3, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_3.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_4 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"year".as_ptr(),
                                                    __size_: 4,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Num(t, 2024.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_4
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_3.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            } else if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainTime".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_6 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_5.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_6 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"hour".as_ptr(),
                                                    __size_: 4,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Num(t, 12.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_6
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_5.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            } else if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Duration".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_8 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_7, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_7.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_8 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"hours".as_ptr(),
                                                    __size_: 5,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Num(t, 5.0) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_8
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_7.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            } else {
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                    &raw mut args,
                    initializer_list::<*mut Expression> {
                        __begin_: &[a as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
                        __size_: 1,
                    },
                );
            }
            let call = CallMethod(
                t,
                a as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"add".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"subtract".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[GenTemporalOps_Lambda::call(&raw const create_temporal, c"Duration".as_ptr())]
                        as *const [*mut Expression; 1] as *const *mut Expression,
                    __size_: 1,
                },
            );
            let call = CallMethod(
                t,
                a as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"since".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) || op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"until".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[GenTemporalOps_Lambda::call(&raw const create_temporal, ctor)]
                        as *const [*mut Expression; 1] as *const *mut Expression,
                    __size_: 1,
                },
            );
            let call = CallMethod(
                t,
                a as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        } else {
            // round
            if op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainDate".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) {
                {
                    let mut t_10 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_9, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_9.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_10 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"smallestUnit".as_ptr(),
                                                    __size_: 12,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Str(
                                                    t,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"day".as_ptr(),
                                                        __size_: 3,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_10
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_9.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            } else {
                {
                    let mut t_12 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_11, __Cr_vector_Node_ptr_bfb49);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_11.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_12 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"smallestUnit".as_ptr(),
                                                    __size_: 12,
                                                    _of: std::marker::PhantomData,
                                                },
                                                Str(
                                                    t,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"second".as_ptr(),
                                                        __size_: 6,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                ) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_12
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_11.live()
                            }) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
            }
            let call = CallMethod(
                t,
                a as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"r".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                Tunable::call(kTemporalOpsGuardChance.p()),
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenTemporalOps_Lambda {
    pub t: *mut *mut Tree,
    pub r: *mut Random,
}

impl GenTemporalOps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ctor: *const i8) -> *mut Expression {
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"PlainDate".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[
                        Num(*(*this).t, 2023.0) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 1, 13) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 1, 29) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 3] as *const *mut Expression,
                    __size_: 3,
                },
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"PlainTime".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[
                        Num(*(*this).t, Random::Range((*this).r, 0, 24) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 0, 60) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 0, 60) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 3] as *const *mut Expression,
                    __size_: 3,
                },
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"PlainDateTime".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[
                        Num(*(*this).t, 2023.0) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 1, 13) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 1, 29) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 0, 24) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 4] as *const *mut Expression,
                    __size_: 4,
                },
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ZonedDateTime".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[
                        BigInt(
                            *(*this).t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"123456789".as_ptr(),
                                __size_: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        Str(
                            *(*this).t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"UTC".as_ptr(),
                                __size_: 3,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                    ] as *const [*mut Expression; 2] as *const *mut Expression,
                    __size_: 2,
                },
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Instant".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[BigInt(
                        *(*this).t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"123456789".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression] as *const [*mut Expression; 1]
                        as *const *mut Expression,
                    __size_: 1,
                },
            );
        } else if op_eq_i8_char_traits_i8_1(
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Duration".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
                &raw mut args,
                initializer_list::<*mut Expression> {
                    __begin_: &[
                        Num(*(*this).t, Random::Range((*this).r, 0, 11) as f64) as *mut Expression,
                        Num(*(*this).t, Random::Range((*this).r, 0, 11) as f64) as *mut Expression,
                    ] as *const [*mut Expression; 2] as *const *mut Expression,
                    __size_: 2,
                },
            );
        }
        New(
            *(*this).t,
            Member(
                *(*this).t,
                Id(
                    *(*this).t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Temporal".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(ctor),
            ) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
        ) as *mut Expression
    }
}

pub static kMapSetOpsMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kMapSetOpsMaxOps() {
    Tunable::ctor(
        kMapSetOpsMaxOps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.MapSetOps.max_ops".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most set/get/has/delete operations on the map or set".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenMapSetOps(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let map = Random::Coin(r);
    let mut m = CodeGen::Variable(cg, if map { js_type::kMap } else { js_type::kSet });
    if m.is_null() {
        let decl = CodeGen::Declare(
            cg,
            New(
                t,
                Id(
                    t,
                    if map {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Map".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Set".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        }
                    },
                ) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression,
            if map { js_type::kMap } else { js_type::kSet },
            if map {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"map".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"set".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                }
            },
        );
        Push(out, decl);
        m = Id(
            t,
            (*Node::Cast::<Identifier>(
                (**vector_VariableDeclarator_ptr::op_index(
                    &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
                    0,
                ))
                .target as *mut Node,
            ))
            .name,
        );
    }
    let n: i32 = 1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kMapSetOpsMaxOps.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let o = Id(t, (*m).name);
        if map {
            match Random::Index(r, 4) {
                0 => {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"set".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_1.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_2 = [
                                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Expression,
                                            __size_: 2,
                                        },
                                    );
                                    t_1.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"get".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_4 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_4
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ) as *mut Expression,
                            js_type::kUnknown,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
                2 => {
                    let mut t_6 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"delete".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_5.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_6 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_6
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    let mut t_8 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"has".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_7.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_8 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_8
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_7.live()
                                },
                            ) as *mut Expression,
                            js_type::kBoolean,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"b".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
        } else {
            match Random::Index(r, 3) {
                0 => {
                    let mut t_10 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_9.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_10 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_10
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_9.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                1 => {
                    let mut t_12 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_11, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Stmt(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"delete".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_11.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_12 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_12
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_11.live()
                                },
                            ) as *mut Expression,
                        ),
                    );
                }
                _ => {
                    let mut t_14 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
                    Push(
                        out,
                        CodeGen::Declare(
                            cg,
                            CallMethod(
                                t,
                                o as *mut Expression,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"has".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_13.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_14 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                                &raw const t_14
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_13.live()
                                },
                            ) as *mut Expression,
                            js_type::kBoolean,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"b".as_ptr(),
                                __size_: 1,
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

pub unsafe fn GenArgumentsUse(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let v: *mut Expression = match Random::Index(r, 3) {
        0 => Member(
            t,
            Id(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"length".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        1 => Index(
            t,
            Id(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"arguments".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            CodeGen::Integer(cg),
        ) as *mut Expression,
        _ => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_2 = [Spread(
                            t,
                            Id(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"arguments".as_ptr(),
                                    __size_: 9,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                        ) as *mut Expression];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            Array(t, t_1.live()) as *mut Expression
        }
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            v,
            js_type::kUnknown,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

pub unsafe fn GenThisUse(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Coin(r) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                CodeGen::Property(cg, This(t) as *mut Expression),
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        let mut name = CodeGen::PropertyName(cg);
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"__proto__".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            };
        }
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    CodeGen::Property_string_view(cg, This(t) as *mut Expression, name),
                    CodeGen::Value(cg, js_type::kUnknown, 1),
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    true
}

pub static kEvalExplicitStrictChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kEvalExplicitStrictChance() {
    Tunable::ctor(
        kEvalExplicitStrictChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Eval.explicit_strict_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to explicitly prepend 'use strict' to the eval snippet".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenEval(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // Indirect and direct eval of small snippets.
    rt::local!(snippets, vector_const_i8_ptr);
    vector_const_i8_ptr::__Cr_ctor_T_494ed(
        snippets,
        initializer_list::<*const i8> {
            __begin_: &[
                c"1+1".as_ptr(),
                c"this".as_ptr(),
                c"typeof x".as_ptr(),
                c"[]".as_ptr(),
                c"({})".as_ptr(),
                c"new Array(3)".as_ptr(),
                c"undefined".as_ptr(),
            ] as *const [*const i8; 7] as *const *const i8,
            __size_: 7,
        },
    );
    let _snippets = rt::guard(snippets);
    if !(*ctx).syntax.strict {
        vector_const_i8_ptr::__Cr_push_back_T_780bf(snippets, c"var a=1; a;".as_ptr());
        vector_const_i8_ptr::__Cr_push_back_T_780bf(snippets, c"function f(){return 2;} f();".as_ptr());
    }
    let snippet = *Random::Pick_83::<*const i8>(r, snippets);
    let mut callee = Id(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"eval".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    if Random::Coin(r) {
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_2 = [Num(t, 0.0) as *mut Expression, callee];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 2,
                },
            );
            callee = Seq(t, t_1.live()) as *mut Expression;
        } // indirect
    }
    let mut arg = Str(t, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(snippet)) as *mut Expression;
    let mut use_strict = Random::Chance(r, Tunable::call(kEvalExplicitStrictChance.p()));
    // if we added sloppy mode snippets, make sure we don't accidentally
    // strict-ify them
    if op_eq_i8_char_traits_i8_1(
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(snippet),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"var a=1; a;".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(snippet),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"function f(){return 2;} f();".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
    ) {
        use_strict = false;
    }
    if use_strict {
        arg = Binary(
            t,
            binary_op::kAdd,
            Str(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"'use strict'; ".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            arg,
        ) as *mut Expression;
    }
    {
        let mut t_4 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Declare(
                cg,
                Call(t, callee, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [arg];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

pub static kClosureMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClosureMaxStatements() {
    Tunable::ctor(
        kClosureMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Closure.max_statements".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most statements in the arrow body before the update of the captured variable".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kClosureMaxCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClosureMaxCalls() {
    Tunable::ctor(
        kClosureMaxCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Closure.max_calls".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most calls of the closure after it is declared".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenClosure(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    // let v = 0; const f = () => v++; f(); f();
    let decl = CodeGen::Declare(
        cg,
        CodeGen::Value(cg, js_type::kNumber, 1),
        js_type::kNumber,
        basic_string_view::<i8, char_traits_i8> { __data_: c"v".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    Push(out, decl);
    let captured = (*Node::Cast::<Identifier>(
        (**vector_VariableDeclarator_ptr::op_index(
            &raw mut (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    (*Node::Cast::<VariableDeclaration>(decl as *mut Node)).declaration_kind = variable_kind::kLet;
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1((*v).name, captured) {
            (*v).is_constant = false;
        }
    }
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, false, false);
    let _nested = rt::guard(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, Random::SmallCount(r, Tunable::AsInt(kClosureMaxStatements.p()), 0.5));
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        CodeGen::Stmt(
            &raw mut inner,
            Assign(
                t,
                Id(t, captured) as *mut Expression,
                CodeGen::Value(&raw mut inner, js_type::kNumber, 1),
                CodeGen::RandomCompoundAssignOp(r),
            ) as *mut Expression,
        ),
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Return(t, Id(t, captured) as *mut Expression) as *mut Statement,
    );
    let fdecl = CodeGen::Declare(
        cg,
        Arrow(
            t,
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            false,
        ) as *mut Expression,
        js_type::kFunction,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    Push(out, fdecl);
    let f = (*Node::Cast::<Identifier>(
        (**vector_VariableDeclarator_ptr::op_index(
            &raw mut (*Node::Cast::<VariableDeclaration>(fdecl as *mut Node)).declarations,
            0,
        ))
        .target as *mut Node,
    ))
    .name;
    let calls: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kClosureMaxCalls.p()).wrapping_sub(1), 0.5));
    for _ in 0..calls {
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Call(t, Id(t, f) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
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

pub static kRecursionUnboundedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRecursionUnboundedChance() {
    Tunable::ctor(
        kRecursionUnboundedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Recursion.unbounded_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the recursion has no depth guard and ends in a caught stack overflow".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRecursionMaxDepth: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRecursionMaxDepth() {
    Tunable::ctor(
        kRecursionMaxDepth.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Recursion.max_depth".as_ptr(),
            __size_: 30,
            _of: std::marker::PhantomData,
        },
        5e03,
        1.0,
        1e05,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest depth guard of a bounded recursion".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRecursionConstructorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRecursionConstructorChance() {
    Tunable::ctor(
        kRecursionConstructorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Recursion.constructor_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that the recursive function is a constructor recursing through new this.constructor()"
                    .as_ptr(),
            __size_: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRecursionMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRecursionMaxStatements() {
    Tunable::ctor(
        kRecursionMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.Recursion.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements executed at every level of the recursion".as_ptr(),
            __size_: 66,
            _of: std::marker::PhantomData,
        },
    );
}

/// A function that calls itself under try/catch, until a depth guard or until
/// the stack overflows (the RangeError is then caught at every level on the
/// way out). Whatever the body does at each level is interrupted at some
/// depth and resumed while unwinding: literals, property definitions and map
/// transitions left half-done there are a classic source of stale state.
pub unsafe fn GenRecursion(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"rec".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    );
    let depth = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"d".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let unbounded = Random::Chance(r, Tunable::call(kRecursionUnboundedChance.p()));
    let as_ctor = Random::Chance(r, Tunable::call(kRecursionConstructorChance.p()));
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    GenContext::Declare(nested, depth, js_type::kNumber, false);
    let mut inner = CodeGen::new(nested);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if as_ctor {
        // if (!new.target) return new rec(d);
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                If(
                    t,
                    Unary(t, unary_op::kNot, NewTarget(t) as *mut Expression) as *mut Expression,
                    Block(t, {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_4 = [Return(
                                        t,
                                        New(t, Id(t, name) as *mut Expression, {
                                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                t_2.p(),
                                                initializer_list::<*mut Expression> {
                                                    __begin_: {
                                                        t_3 = [Id(t, depth) as *mut Expression];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut Expression,
                                                    __size_: 1,
                                                },
                                            );
                                            t_2.live()
                                        }) as *mut Expression,
                                    ) as *mut Statement];
                                    &raw const t_4
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    }) as *mut Statement,
                    std::ptr::null_mut::<Statement>(),
                ) as *mut Statement,
            );
        }
    }
    rt::local!(level_, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        level_,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kRecursionMaxStatements.p()), 0.5),
    );
    let _level = rt::guard(level_);
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
        &raw mut body,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(&raw mut body)),
        __Cr_vector_Statement_ptr_35b77::begin(level_),
        __Cr_vector_Statement_ptr_35b77::end(level_),
    );
    // The recursive call: through the name, or through this.constructor for
    // constructors (which also exercises the prototype chain lookup).
    let callee: *mut Expression = if as_ctor && Random::Coin(r) {
        Member(
            t,
            This(t) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression
    } else {
        Id(t, name) as *mut Expression
    };
    let next =
        Binary(t, binary_op::kAdd, Id(t, depth) as *mut Expression, Num(t, 1.0) as *mut Expression) as *mut Expression;
    let call: *mut Expression = {
        let mut t_7 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        let mut t_8 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
        if as_ctor {
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_5.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_7 = [next];
                        &raw const t_7
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            New(t, callee, t_5.live()) as *mut Expression
        } else {
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_6.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_8 = [next];
                        &raw const t_8
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            Call(t, callee, t_6.live()) as *mut Expression
        }
    };
    let guarded: *mut Statement = {
        let mut t_10 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_9, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_11, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_9.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_10 = [ExprStmt(t, call) as *mut Statement];
                    &raw const t_10
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        Try(
            t,
            t_9.live(),
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            {
                *t_11.p() = __Cr_vector_Statement_ptr_35b77::new();
                t_11.live()
            },
            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
        ) as *mut Statement
    };
    if unbounded {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut body, guarded);
    } else {
        let limit = Random::Range(r, 1, Tunable::AsInt(kRecursionMaxDepth.p()) as isize) as f64;
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            If(
                t,
                Binary(t, binary_op::kLessThan, Id(t, depth) as *mut Expression, Num(t, limit) as *mut Expression)
                    as *mut Expression,
                guarded,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
    }
    // Statements the body may contain can run after the recursion returns
    // too: a second generated statement after the call keeps the unwinding
    // path busy.
    if Random::Coin(r) {
        rt::local!(after, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(after, &raw mut inner, nested, 1);
        let _after = rt::guard(after);
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            &raw mut body,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(&raw mut body)),
            __Cr_vector_Statement_ptr_35b77::begin(after),
            __Cr_vector_Statement_ptr_35b77::end(after),
        );
    }
    {
        let mut t_13 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_12, vector_string_view);
        rt::temp!(t_14, __Cr_vector_Statement_ptr_35b77);
        vector_string_view::__Cr_ctor_T_494ed(
            t_12.p(),
            initializer_list_string_view {
                __begin_: {
                    t_13 = [depth];
                    &raw const t_13
                } as *const basic_string_view<i8, char_traits_i8>,
                __size_: 1,
            },
        );
        Push(
            out,
            FunctionDecl(
                t,
                name,
                t_12.live(),
                {
                    *t_14.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                    t_14.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, name, if as_ctor { js_type::kClass } else { js_type::kFunction }, false);
    // Start it. The top-level call is guarded too: the overflow may happen
    // before the first level installed its handler.
    let start: *mut Expression = {
        let mut t_17 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
        let mut t_18 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_16, __Cr_vector_Expression_ptr_1a37f);
        if as_ctor {
            New(t, Id(t, name) as *mut Expression, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_15.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_17 = [Num(t, 0.0) as *mut Expression];
                            &raw const t_17
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_15.live()
            }) as *mut Expression
        } else {
            Call(t, Id(t, name) as *mut Expression, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_16.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_18 = [Num(t, 0.0) as *mut Expression];
                            &raw const t_18
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_16.live()
            }) as *mut Expression
        }
    };
    {
        let mut t_20 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_19, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_21, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_19.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_20 = [ExprStmt(t, start) as *mut Statement];
                    &raw const t_20
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        Push(
            out,
            Try(
                t,
                t_19.live(),
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                {
                    *t_21.p() = __Cr_vector_Statement_ptr_35b77::new();
                    t_21.live()
                },
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement,
        );
    }
    true
}

pub static kWrapperChainMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWrapperChainMaxLength() {
    Tunable::ctor(
        kWrapperChainMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WrapperChain.max_length".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        5e04,
        1.0,
        1e06,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"longest chain built (the length is drawn from a heavy-tailed list capped here)".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kWrapperChainOptimizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWrapperChainOptimizeChance() {
    Tunable::ctor(
        kWrapperChainOptimizeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WrapperChain.optimize_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the consumer of the chain is a function that gets JIT-optimized".as_ptr(),
            __size_: 80,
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
pub unsafe fn GenWrapperChain(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let w = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"w".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let i = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let kind = Random::Index(r, 6) as GenWrapperChain_Kind;
    let mut seed: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut wrap: *mut Expression = std::ptr::null_mut::<Expression>();
    match kind {
        kBind => {
            seed = CodeGen::Callable(cg);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                wrap = CallMethod(
                    t,
                    Id(t, w) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"bind".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        if Random::Coin(r) {
                            *t_1.p() = __Cr_vector_Expression_ptr_1a37f::new();
                        } else {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_2 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                        }
                        t_1.live()
                    },
                ) as *mut Expression;
            }
        }
        kProto => {
            seed = CodeGen::ObjectLike(cg);
            {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                wrap = CallMethod(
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
                        __data_: c"create".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [Id(t, w) as *mut Expression];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
        kArray => {
            seed = CodeGen::ArrayLiteral(cg, 1);
            {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_6 = [Id(t, w) as *mut Expression];
                            &raw const t_6
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                wrap = Array(t, t_5.live()) as *mut Expression;
            }
        }
        kObject => {
            let key = CodeGen::PropertyName(cg);
            seed = CodeGen::ObjectLiteral(cg, 1);
            {
                let mut t_8 = rt::room!([*mut Node; 1]);
                rt::temp!(t_7, __Cr_vector_Node_ptr_bfb49);
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    t_7.p(),
                    initializer_list::<*mut Node> {
                        __begin_: {
                            t_8 = [if IsIdentifierName(key) {
                                Prop(t, key, Id(t, w) as *mut Expression)
                            } else {
                                Prop_Expression_ptr(
                                    t,
                                    Str(t, key) as *mut Expression,
                                    Id(t, w) as *mut Expression,
                                    /* computed= */ true,
                                )
                            } as *mut Node];
                            &raw const t_8
                        } as *const *mut Node,
                        __size_: 1,
                    },
                );
                wrap = Object(t, t_7.live()) as *mut Expression;
            }
        }
        kProxy => {
            seed = CodeGen::ObjectLike(cg);
            {
                rt::temp!(t_10, __Cr_vector_Node_ptr_bfb49);
                let mut t_11 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
                wrap = New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Proxy".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_9.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_11 = [
                                        Id(t, w) as *mut Expression,
                                        Object(t, {
                                            *t_10.p() = __Cr_vector_Node_ptr_bfb49::new();
                                            t_10.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_11
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_9.live()
                    },
                ) as *mut Expression;
            }
        }
        kString => {
            seed = CodeGen::String_(cg);
            wrap = Binary(t, binary_op::kAdd, Id(t, w) as *mut Expression, CodeGen::String_(cg)) as *mut Expression;
        }
        _ => {}
    }
    let length = *min_f64(
        (GenWrapperChain_kLengths.p() as *const f64).add(Random::Index(r, size_of::<[f64; 8]>() / size_of::<f64>())),
        &(Tunable::AsInt(kWrapperChainMaxLength.p()) as f64),
    );
    Push(out, Let(t, w, seed) as *mut Statement);
    GenContext::Declare(
        ctx,
        w,
        if kind == kBind {
            js_type::kFunction
        } else if kind == kString {
            js_type::kString
        } else {
            js_type::kObject
        },
        false,
    );
    {
        let mut t_13 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_12, __Cr_vector_Statement_ptr_35b77);
        Push(
            out,
            CountedLoop(
                t,
                i,
                Num(t, length) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_12.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_13 = [ExprStmt(
                                    t,
                                    Assign(t, Id(t, w) as *mut Expression, wrap, assign_op::kAssign) as *mut Expression,
                                ) as *mut Statement];
                                &raw const t_13
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_12.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    // A consumer that has to walk the chain.
    let mut use_: *mut Expression = std::ptr::null_mut::<Expression>();
    match kind {
        kBind => match Random::Index(r, 3) {
            0 => {
                use_ = Binary(
                    t,
                    binary_op::kInstanceof,
                    CodeGen::Value(cg, js_type::kObject, 1),
                    Id(t, w) as *mut Expression,
                ) as *mut Expression;
            }
            1 => {
                use_ = Call(t, Id(t, w) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                    as *mut Expression;
            }
            _ => {
                use_ = New(t, Id(t, w) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                    as *mut Expression;
            }
        },
        kProto | kProxy => match Random::Index(r, 3) {
            0 => {
                use_ = CodeGen::Property(cg, Id(t, w) as *mut Expression);
            }
            1 => {
                use_ = Binary(
                    t,
                    binary_op::kIn,
                    Str(t, CodeGen::PropertyName(cg)) as *mut Expression,
                    Id(t, w) as *mut Expression,
                ) as *mut Expression;
            }
            _ => {
                let mut t_15 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_14, __Cr_vector_Expression_ptr_1a37f);
                use_ = CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"JSON".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"stringify".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_14.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_15 = [Id(t, w) as *mut Expression];
                                    &raw const t_15
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_14.live()
                    },
                ) as *mut Expression;
            }
        },
        kArray | kObject => {
            let mut t_18 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_16, __Cr_vector_Expression_ptr_1a37f);
            let mut t_19 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
            use_ = if Random::Coin(r) {
                CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"JSON".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"stringify".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_16.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_18 = [Id(t, w) as *mut Expression];
                                    &raw const t_18
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_16.live()
                    },
                ) as *mut Expression
            } else {
                Call(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"String".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_17.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_19 = [Id(t, w) as *mut Expression];
                                    &raw const t_19
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_17.live()
                    },
                ) as *mut Expression
            };
        }
        kString => {
            let mut t_21 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_20, __Cr_vector_Expression_ptr_1a37f);
            use_ = if Random::Coin(r) {
                CallMethod(
                    t,
                    Id(t, w) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"indexOf".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_20.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_21 = [CodeGen::String_(cg)];
                                    &raw const t_21
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_20.live()
                    },
                ) as *mut Expression
            } else {
                Member(
                    t,
                    Id(t, w) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"length".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression
            };
        }
        _ => {}
    }
    let guarded_use: *mut Statement = {
        let mut t_23 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_22, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_24, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_22.p(),
            initializer_list::<*mut Statement> {
                __begin_: {
                    t_23 = [ExprStmt(t, use_) as *mut Statement];
                    &raw const t_23
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        Try(
            t,
            t_22.live(),
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            {
                *t_24.p() = __Cr_vector_Statement_ptr_35b77::new();
                t_24.live()
            },
            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
        ) as *mut Statement
    };
    if !Random::Chance(r, Tunable::call(kWrapperChainOptimizeChance.p())) {
        Push(out, guarded_use);
        return true;
    }
    // The consumer inside a function the optimizing compiler gets to see
    // (the chain is a constant to it).
    let f = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_26, vector_string_view);
        let mut t_27 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_25, __Cr_vector_Statement_ptr_35b77);
        *t_26.p() = vector_string_view::new();
        Push(
            out,
            FunctionDecl(
                t,
                f,
                t_26.live(),
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_25.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_27 = [guarded_use];
                                &raw const t_27
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_25.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, f, js_type::kFunction, false);
    {
        let mut t_29 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_28, __Cr_vector_Expression_ptr_1a37f);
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
                            t_28.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_29 = [Id(t, f) as *mut Expression];
                                    &raw const t_29
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_28.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Call(t, Id(t, f) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                as *mut Expression,
        ),
    );
    {
        let mut t_31 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_30, __Cr_vector_Expression_ptr_1a37f);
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
                            t_30.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_31 = [Id(t, f) as *mut Expression];
                                    &raw const t_31
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_30.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    Push(
        out,
        CodeGen::Stmt(
            cg,
            Call(t, Id(t, f) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                as *mut Expression,
        ),
    );
    true
}

pub type GenWrapperChain_Kind = u32;
pub const kBind: GenWrapperChain_Kind = 0;
pub const kProto: GenWrapperChain_Kind = 1;
pub const kArray: GenWrapperChain_Kind = 2;
pub const kObject: GenWrapperChain_Kind = 3;
pub const kProxy: GenWrapperChain_Kind = 4;
pub const kString: GenWrapperChain_Kind = 5;

pub static GenWrapperChain_kLengths: rt::Const<[f64; 8]> =
    rt::Const::new([1e01, 1e02, 1e03, 1e03, 5e03, 1e04, 2e04, 5e04]);

pub static kManyPropertiesMaxCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kManyPropertiesMaxCount() {
    Tunable::ctor(kManyPropertiesMaxCount.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ManyProperties.max_count".as_ptr(), __size_: 35, _of: std::marker::PhantomData }, 2e03, 1.0, 1e05, basic_string_view::<i8, char_traits_i8> { __data_: c"most properties added (counts are drawn around V8's limits: 1020 descriptors, 1024 fast properties, the dictionary-mode and large-object thresholds)".as_ptr(), __size_: 148, _of: std::marker::PhantomData });
}

/// A loop that gives an object N distinct property names, with N drawn around
/// the points where V8 changes representation (1020 descriptors, 1024 fast
/// properties, dictionary mode beyond, literal boilerplates with ever new
/// names). The name is built from the loop counter, so every iteration brings
/// a name the object has not seen.
pub unsafe fn GenManyProperties(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let o = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"obj".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    );
    let i = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let count = *min_f64(
        (GenManyProperties_kCounts.p() as *const f64).add(Random::Index(r, size_of::<[f64; 13]>() / size_of::<f64>())),
        &(Tunable::AsInt(kManyPropertiesMaxCount.p()) as f64),
    );
    // "p" + i
    let name =
        Binary(t, binary_op::kAdd, Str(t, CodeGen::PropertyName(cg)) as *mut Expression, Id(t, i) as *mut Expression)
            as *mut Expression;
    let value: *mut Expression =
        if Random::Coin(r) { Id(t, i) as *mut Expression } else { CodeGen::Value(cg, js_type::kUnknown, 1) };
    let step: *mut Statement = match Random::Index(r, 3) {
        0 => {
            // obj["p" + i] = v
            ExprStmt(
                t,
                Assign(t, Index(t, Id(t, o) as *mut Expression, name) as *mut Expression, value, assign_op::kAssign)
                    as *mut Expression,
            ) as *mut Statement
        }
        1 => {
            // Object.defineProperty(obj, "p" + i, {value: v,
            // configurable/enumerable/writable at random})
            {
                let mut t_3 = rt::room!([*mut Node; 4]);
                rt::temp!(t_2, __Cr_vector_Node_ptr_bfb49);
                let mut t_4 = rt::room!([*mut Expression; 3]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                ExprStmt(
                    t,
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
                                t_1.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_4 = [
                                            Id(t, o) as *mut Expression,
                                            name,
                                            Object(t, {
                                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                                    t_2.p(),
                                                    initializer_list::<*mut Node> {
                                                        __begin_: {
                                                            t_3 = [
                                                                Prop(
                                                                    t,
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"value".as_ptr(),
                                                                        __size_: 5,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    value,
                                                                )
                                                                    as *mut Node,
                                                                Prop(
                                                                    t,
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"configurable".as_ptr(),
                                                                        __size_: 12,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    Bool(t, Random::Coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                                Prop(
                                                                    t,
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"enumerable".as_ptr(),
                                                                        __size_: 10,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    Bool(t, Random::Coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                                Prop(
                                                                    t,
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"writable".as_ptr(),
                                                                        __size_: 8,
                                                                        _of: std::marker::PhantomData,
                                                                    },
                                                                    Bool(t, Random::Coin(r)) as *mut Expression,
                                                                )
                                                                    as *mut Node,
                                                            ];
                                                            &raw const t_3
                                                        }
                                                            as *const *mut Node,
                                                        __size_: 4,
                                                    },
                                                );
                                                t_2.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size_: 3,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression,
                ) as *mut Statement
            }
        }
        _ => {
            // eval("({" + ("p" + i) + ": 1})"): a literal with a name the parser has
            // never seen
            let text = Binary(
                t,
                binary_op::kAdd,
                Binary(
                    t,
                    binary_op::kAdd,
                    Str(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"({".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    name,
                ) as *mut Expression,
                Str(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c": 1})".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
            ) as *mut Expression;
            {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                ExprStmt(
                    t,
                    Assign(
                        t,
                        Id(t, o) as *mut Expression,
                        Call(
                            t,
                            Id(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"eval".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_5.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_6 = [text];
                                            &raw const t_6
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_5.live()
                            },
                        ) as *mut Expression,
                        assign_op::kAssign,
                    ) as *mut Expression,
                ) as *mut Statement
            }
        }
    };
    Push(out, Let(t, o, CodeGen::ObjectLike(cg)) as *mut Statement);
    GenContext::Declare(ctx, o, js_type::kObject, false);
    {
        let mut t_8 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_7, __Cr_vector_Statement_ptr_35b77);
        Push(
            out,
            CountedLoop(
                t,
                i,
                Num(t, count) as *mut Expression,
                Block(t, {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_8 = [step];
                                &raw const t_8
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    // Then use the result: a new literal (fresh boilerplate next to the full
    // caches), a property count or a key walk.
    match Random::Index(r, 3) {
        0 => {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    CodeGen::ObjectLiteral(cg, 1),
                    js_type::kObject,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"obj".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        1 => {
            let mut t_10 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_9, __Cr_vector_Expression_ptr_1a37f);
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    Member(
                        t,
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
                                __data_: c"keys".as_ptr(),
                                __size_: 4,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                    t_9.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin_: {
                                            t_10 = [Id(t, o) as *mut Expression];
                                            &raw const t_10
                                        } as *const *mut Expression,
                                        __size_: 1,
                                    },
                                );
                                t_9.live()
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"length".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    js_type::kNumber,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"v".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        _ => {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        CodeGen::Property(cg, Id(t, o) as *mut Expression),
                        CodeGen::Value(cg, js_type::kUnknown, 1),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
    }
    true
}

pub static GenManyProperties_kCounts: rt::Const<[f64; 13]> =
    rt::Const::new([8.0, 32.0, 127.0, 128.0, 129.0, 1e03, 1019.0, 1.02e03, 1021.0, 1024.0, 1025.0, 1.1e03, 2e03]);

pub static kReturnOverrideMaxMembers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnOverrideMaxMembers() {
    Tunable::ctor(
        kReturnOverrideMaxMembers.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ReturnOverride.max_members".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most fields and methods the derived class installs on the receiver".as_ptr(),
            __size_: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kReturnOverridePrivateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnOverridePrivateChance() {
    Tunable::ctor(
        kReturnOverridePrivateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ReturnOverride.private_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a member is a private (#name) field or method rather than a public field"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kReturnOverrideMaxReceivers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnOverrideMaxReceivers() {
    Tunable::ctor(
        kReturnOverrideMaxReceivers.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ReturnOverride.max_receivers".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most receivers the class is applied to".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kReturnOverrideRepeat: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnOverrideRepeat() {
    Tunable::ctor(
        kReturnOverrideRepeat.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ReturnOverride.repeat".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        2e01,
        1.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"iterations of the loop that applies the class and its accessors to the receivers".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kReturnOverrideDiscoveredChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kReturnOverrideDiscoveredChance() {
    Tunable::ctor(kReturnOverrideDiscoveredChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ReturnOverride.discovered_chance".as_ptr(), __size_: 43, _of: std::marker::PhantomData }, 0.35, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that a receiver is an object produced by the target's own API (DiscoveredValue) rather than one of the generic kinds".as_ptr(), __size_: 128, _of: std::marker::PhantomData });
}

/// A derived class whose base constructor returns its argument, so that the
/// derived class's fields and private members are installed on that argument
/// (a function, an array, a proxy, an API object, ...). Static methods give
/// the program access to the private members afterwards.
pub unsafe fn GenReturnOverride(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let base = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"B".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let mut cls = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"D".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let arg = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"o".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(base_body, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        base_body,
        initializer_list::<*mut Statement> {
            __begin_: &[Return(t, Id(t, arg) as *mut Expression) as *mut Statement] as *const [*mut Statement; 1]
                as *const *mut Statement,
            __size_: 1,
        },
    );
    let _base_body = rt::guard(base_body);
    let base_ctor: *mut MethodDefinition = {
        let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        ClassMethod(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_2 = [arg];
                                &raw const t_2
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(base_body);
                    t_3.live()
                },
                false,
                false,
            ),
            method_kind::kConstructor,
            false,
        )
    };
    {
        let mut t_5 = rt::room!([*mut Node; 1]);
        rt::temp!(t_4, __Cr_vector_Node_ptr_bfb49);
        Push(
            out,
            ClassDecl(t, base, std::ptr::null_mut::<Expression>(), {
                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                    t_4.p(),
                    initializer_list::<*mut Node> {
                        __begin_: {
                            t_5 = [base_ctor as *mut Node];
                            &raw const t_5
                        } as *const *mut Node,
                        __size_: 1,
                    },
                );
                t_4.live()
            }) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, base, js_type::kClass, false);
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    (*nested).syntax.strict = true;
    (*nested).syntax.in_method = true;
    let mut inner = CodeGen::new(nested);
    // A field initializer has no `arguments`.
    rt::local!(field_ctx, GenContext);
    ClassFieldContext(field_ctx, ctx);
    let _field_ctx = rt::guard(field_ctx);
    let mut field_cg = CodeGen::new(field_ctx);
    let mut members = __Cr_vector_Node_ptr_bfb49::new();
    let _members = rt::guard(&raw mut members);
    let mut accessors = vector_Accessor::new();
    let _accessors = rt::guard(&raw mut accessors);
    let param = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"o".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let vparam = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"v".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let n: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kReturnOverrideMaxMembers.p()).wrapping_sub(1), 0.5));
    for _ in 0..n {
        let pname = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        if !Random::Chance(r, Tunable::call(kReturnOverridePrivateChance.p())) {
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassField(t, pname, CodeGen::Value(&raw mut field_cg, js_type::kUnknown, 1), false) as *mut Node,
            );
            continue;
        }
        if Random::Chance(r, 0.25) {
            // #m() { return v; }  static call(o) { return o.#m(); }
            rt::local!(mbody, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                mbody,
                initializer_list::<*mut Statement> {
                    __begin_: &[Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement]
                        as *const [*mut Statement; 1] as *const *mut Statement,
                    __size_: 1,
                },
            );
            let _mbody = rt::guard(mbody);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassMethod_Expression_ptr(
                    t,
                    PrivateId(t, pname) as *mut Expression,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(mbody)).0,
                        false,
                        false,
                    ),
                    method_kind::kMethod,
                    false,
                ) as *mut Node,
            );
            let call = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"call".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            rt::local!(cbody, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                cbody,
                initializer_list::<*mut Statement> {
                    __begin_: &[Return(
                        t,
                        Call(
                            t,
                            PrivateMember(t, Id(t, param) as *mut Expression, pname) as *mut Expression,
                            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                        ) as *mut Expression,
                    ) as *mut Statement] as *const [*mut Statement; 1]
                        as *const *mut Statement,
                    __size_: 1,
                },
            );
            let _cbody = rt::guard(cbody);
            {
                let mut t_7 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
                rt::temp!(t_6, vector_string_view);
                rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut members,
                    ClassMethod(
                        t,
                        call,
                        Function(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: rt::EMPTY.as_ptr(),
                                __size_: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                vector_string_view::__Cr_ctor_T_494ed(
                                    t_6.p(),
                                    initializer_list_string_view {
                                        __begin_: {
                                            t_7 = [param];
                                            &raw const t_7
                                        }
                                            as *const basic_string_view<i8, char_traits_i8>,
                                        __size_: 1,
                                    },
                                );
                                t_6.live()
                            },
                            {
                                *t_8.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(cbody);
                                t_8.live()
                            },
                            false,
                            false,
                        ),
                        method_kind::kMethod,
                        true,
                    ) as *mut Node,
                );
            }
            vector_Accessor::__Cr_push_back_T_6da8b(
                &raw mut accessors,
                &mut GenReturnOverride_Accessor { name: call, arity: 1 },
            );
            continue;
        }
        // #p = v;  static get(o) { return o.#p; }  static set(o, v) { o.#p = v; }
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut members,
            ClassField_Expression_ptr(
                t,
                PrivateId(t, pname) as *mut Expression,
                CodeGen::Value(&raw mut field_cg, js_type::kUnknown, 1),
                false,
            ) as *mut Node,
        );
        let get = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(gbody, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            gbody,
            initializer_list::<*mut Statement> {
                __begin_: &[Return(t, PrivateMember(t, Id(t, param) as *mut Expression, pname) as *mut Expression)
                    as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
                __size_: 1,
            },
        );
        let _gbody = rt::guard(gbody);
        {
            let mut t_10 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_9, vector_string_view);
            rt::temp!(t_11, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassMethod(
                    t,
                    get,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_9.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_10 = [param];
                                        &raw const t_10
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 1,
                                },
                            );
                            t_9.live()
                        },
                        {
                            *t_11.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(gbody);
                            t_11.live()
                        },
                        false,
                        false,
                    ),
                    method_kind::kMethod,
                    true,
                ) as *mut Node,
            );
        }
        vector_Accessor::__Cr_push_back_T_6da8b(
            &raw mut accessors,
            &mut GenReturnOverride_Accessor { name: get, arity: 1 },
        );
        let set = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(sbody, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            sbody,
            initializer_list::<*mut Statement> {
                __begin_: &[ExprStmt(
                    t,
                    Assign(
                        t,
                        PrivateMember(t, Id(t, param) as *mut Expression, pname) as *mut Expression,
                        Id(t, vparam) as *mut Expression,
                        assign_op::kAssign,
                    ) as *mut Expression,
                ) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
                __size_: 1,
            },
        );
        let _sbody = rt::guard(sbody);
        {
            let mut t_13 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_12, vector_string_view);
            rt::temp!(t_14, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassMethod(
                    t,
                    set,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_12.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_13 = [param, vparam];
                                        &raw const t_13
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 2,
                                },
                            );
                            t_12.live()
                        },
                        {
                            *t_14.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(sbody);
                            t_14.live()
                        },
                        false,
                        false,
                    ),
                    method_kind::kMethod,
                    true,
                ) as *mut Node,
            );
        }
        vector_Accessor::__Cr_push_back_T_6da8b(
            &raw mut accessors,
            &mut GenReturnOverride_Accessor { name: set, arity: 2 },
        );
    }
    Push(
        out,
        ClassDecl(
            t,
            cls,
            Id(t, base) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
        ) as *mut Statement,
    );
    GenContext::Declare(ctx, cls, js_type::kClass, false);
    let mut receivers = vector_Receiver::new();
    let _receivers = rt::guard(&raw mut receivers);
    let nr: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kReturnOverrideMaxReceivers.p()).wrapping_sub(1), 0.5));
    for _ in 0..nr {
        let mut source: *const DiscoveredApi = std::ptr::null::<DiscoveredApi>();
        // Objects of the embedder's own kinds first (DiscoveredValue), then
        // the generic kinds; case 5 is DiscoveredValue too, for sessions
        // without introspection it falls through to a plain object.
        let kind: i32 = if Random::Chance(r, Tunable::call(kReturnOverrideDiscoveredChance.p())) {
            5
        } else {
            Random::Index(r, 10) as i32
        };
        let mut receiver: *mut Expression;
        match kind {
            0 => {
                receiver = CodeGen::Variable(cg, js_type::kUnknown) as *mut Expression;
            }
            1 => {
                receiver = CodeGen::Callable(cg);
            }
            2 => {
                rt::temp!(t_16, __Cr_vector_Node_ptr_bfb49);
                let mut t_17 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
                receiver = New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Proxy".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_15.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_17 = [
                                        CodeGen::ObjectLike(cg),
                                        Object(t, {
                                            *t_16.p() = __Cr_vector_Node_ptr_bfb49::new();
                                            t_16.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_17
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_15.live()
                    },
                ) as *mut Expression;
            }
            3 => {
                receiver = CodeGen::Construct(cg, js_type::kUnknown);
            }
            4 => {
                receiver = Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"globalThis".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
            }
            5 => {
                // An object of the embedder's own kinds (see DiscoveredValue).
                receiver = DiscoveredValue(ctx, cg, &raw mut source);
                if receiver.is_null() {
                    receiver = CodeGen::ObjectLike(cg);
                }
            }
            6 => {
                // A function that already carries own properties:
                // Object.assign(f, {p: v}).
                {
                    let mut t_20 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_19, __Cr_vector_Node_ptr_bfb49);
                    let mut t_21 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_18, __Cr_vector_Expression_ptr_1a37f);
                    receiver = CallMethod(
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
                            __data_: c"assign".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_18.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_21 = [
                                            CodeGen::Callable(cg),
                                            Object(t, {
                                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                                    t_19.p(),
                                                    initializer_list::<*mut Node> {
                                                        __begin_: {
                                                            t_20 = [Prop(
                                                                t,
                                                                *vector_string_view::op_index_const(
                                                                    Environment::property_names((*ctx).env),
                                                                    Random::Index(r, 12),
                                                                ),
                                                                CodeGen::Value(cg, js_type::kUnknown, 1),
                                                            )
                                                                as *mut Node];
                                                            &raw const t_20
                                                        }
                                                            as *const *mut Node,
                                                        __size_: 1,
                                                    },
                                                );
                                                t_19.live()
                                            }) as *mut Expression,
                                        ];
                                        &raw const t_21
                                    } as *const *mut Expression,
                                    __size_: 2,
                                },
                            );
                            t_18.live()
                        },
                    ) as *mut Expression;
                }
            }
            7 => {
                // A function made by the Function constructor, sloppy or strict:
                // new Function("'use strict'") has a map of its own.
                {
                    let mut t_23 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_22, __Cr_vector_Expression_ptr_1a37f);
                    receiver = New(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Function".as_ptr(),
                                __size_: 8,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_22.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_23 = [Str(
                                            t,
                                            if Random::Coin(r) {
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"'use strict'".as_ptr(),
                                                    __size_: 12,
                                                    _of: std::marker::PhantomData,
                                                }
                                            } else {
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: rt::EMPTY.as_ptr(),
                                                    __size_: 0,
                                                    _of: std::marker::PhantomData,
                                                }
                                            },
                                        ) as *mut Expression];
                                        &raw const t_23
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_22.live()
                        },
                    ) as *mut Expression;
                }
            }
            8 => {
                // The same, constructed with a foreign new.target (a visible
                // class, or a builtin): its prototype is taken from there, so
                // the function gets a map of yet another shape.
                let mut new_target = CodeGen::Variable(cg, js_type::kClass) as *mut Expression;
                if new_target.is_null() {
                    new_target = Id(
                        t,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
                            r,
                            initializer_list::<*const i8> {
                                __begin_: &[
                                    c"Object".as_ptr(),
                                    c"Array".as_ptr(),
                                    c"Proxy".as_ptr(),
                                    c"Map".as_ptr(),
                                    c"Error".as_ptr(),
                                    c"Promise".as_ptr(),
                                ] as *const [*const i8; 6]
                                    as *const *const i8,
                                __size_: 6,
                            },
                        )),
                    ) as *mut Expression;
                }
                {
                    let mut t_26 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_25, __Cr_vector_Expression_ptr_1a37f);
                    let mut t_27 = rt::room!([*mut Expression; 3]);
                    rt::temp!(t_24, __Cr_vector_Expression_ptr_1a37f);
                    receiver = CallMethod(
                        t,
                        Id(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"Reflect".as_ptr(),
                                __size_: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"construct".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_24.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_27 = [
                                            Id(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Function".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                },
                                            ) as *mut Expression,
                                            Array(t, {
                                                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                                    t_25.p(),
                                                    initializer_list::<*mut Expression> {
                                                        __begin_: {
                                                            t_26 = [Str(
                                                                t,
                                                                if Random::Coin(r) {
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: c"'use strict'".as_ptr(),
                                                                        __size_: 12,
                                                                        _of: std::marker::PhantomData,
                                                                    }
                                                                } else {
                                                                    basic_string_view::<i8, char_traits_i8> {
                                                                        __data_: rt::EMPTY.as_ptr(),
                                                                        __size_: 0,
                                                                        _of: std::marker::PhantomData,
                                                                    }
                                                                },
                                                            )
                                                                as *mut Expression];
                                                            &raw const t_26
                                                        }
                                                            as *const *mut Expression,
                                                        __size_: 1,
                                                    },
                                                );
                                                t_25.live()
                                            }) as *mut Expression,
                                            new_target,
                                        ];
                                        &raw const t_27
                                    } as *const *mut Expression,
                                    __size_: 3,
                                },
                            );
                            t_24.live()
                        },
                    ) as *mut Expression;
                }
            }
            _ => {
                receiver = CodeGen::ObjectLike(cg);
            }
        }
        if !receiver.is_null() {
            vector_Receiver::__Cr_push_back_T_780bf(
                &raw mut receivers,
                GenReturnOverride_Receiver { value: receiver, source },
            );
        }
    }
    // for (let i = 0; i < repeat; i++) { try { new D(r); D.get(r); D.set(r, v); }
    // catch (e) {} ... }
    let mut loop_body = __Cr_vector_Statement_ptr_35b77::new();
    let _loop_body = rt::guard(&raw mut loop_body);
    let mut guarded = GenReturnOverride_Lambda_5425 { t: &raw mut t, ctx };
    let accessor_calls = GenReturnOverride_Lambda_5428 {
        accessors: &raw mut accessors,
        t: &raw mut t,
        cg,
        guarded: &raw mut guarded,
        cls: &raw mut cls,
    };
    for receiver in
        rt::each(vector_Receiver::begin(&raw mut receivers).__i_, vector_Receiver::end(&raw mut receivers).__i_)
    {
        let rv = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"r".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut loop_body,
            Let(t, rv, std::ptr::null_mut::<Expression>()) as *mut Statement,
        );
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut loop_body,
            GenReturnOverride_Lambda_5425::call(
                &raw const guarded,
                Assign(t, Id(t, rv) as *mut Expression, (*receiver).value, assign_op::kAssign) as *mut Expression,
            ) as *mut Statement,
        );
        {
            let mut t_29 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_28, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                GenReturnOverride_Lambda_5425::call(
                    &raw const guarded,
                    New(t, Id(t, cls) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_28.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_29 = [Id(t, rv) as *mut Expression];
                                    &raw const t_29
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_28.live()
                    }) as *mut Expression,
                ) as *mut Statement,
            );
        }
        GenReturnOverride_Lambda_5428::call(&raw const accessor_calls, rv, &raw mut loop_body);
        // Hand the object to the embedder in between (an API that changes
        // its state, say) and read the members back afterwards; twice, so
        // that a state can be left and entered again.
        let rounds = Random::Index(r, 3) as i32;
        for _ in 0..rounds {
            let embedder = DiscoveredCallOn(ctx, cg, Id(t, rv) as *mut Expression, (*receiver).source);
            if embedder.is_null() {
                break;
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                GenReturnOverride_Lambda_5425::call(&raw const guarded, embedder) as *mut Statement,
            );
            GenReturnOverride_Lambda_5428::call(&raw const accessor_calls, rv, &raw mut loop_body);
        }
    }
    let i = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"i".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let repeat = Random::Range(r, 1, Tunable::AsInt(kReturnOverrideRepeat.p()) as isize) as f64;
    Push(
        out,
        CountedLoop(
            t,
            i,
            Num(t, repeat) as *mut Expression,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut loop_body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverride_Accessor {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub arity: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverride_Receiver {
    pub value: *mut Expression,
    /// the API it came from, if any
    pub source: *const DiscoveredApi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverride_Lambda_5425 {
    pub t: *mut *mut Tree,
    pub ctx: *mut GenContext,
}

impl GenReturnOverride_Lambda_5425 {
    #[inline]
    pub unsafe fn call(this: *const Self, e: *mut Expression) -> *mut TryStatement {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        Try(
            *(*this).t,
            {
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_2 = [ExprStmt(*(*this).t, e) as *mut Statement];
                            &raw const t_2
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
            Builder::FreshName(
                (*(*this).ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            {
                *t_3.p() = __Cr_vector_Statement_ptr_35b77::new();
                t_3.live()
            },
            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenReturnOverride_Lambda_5428 {
    pub accessors: *mut vector_Accessor,
    pub t: *mut *mut Tree,
    pub cg: *mut CodeGen,
    pub guarded: *mut GenReturnOverride_Lambda_5425,
    pub cls: *mut basic_string_view<i8, char_traits_i8>,
}

impl GenReturnOverride_Lambda_5428 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        rv: basic_string_view<i8, char_traits_i8>,
        steps: *mut __Cr_vector_Statement_ptr_35b77,
    ) {
        for a in rt::each(vector_Accessor::begin((*this).accessors).__i_, vector_Accessor::end((*this).accessors).__i_)
        {
            rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                args,
                initializer_list::<*mut Expression> {
                    __begin_: &[Id(*(*this).t, rv) as *mut Expression] as *const [*mut Expression; 1]
                        as *const *mut Expression,
                    __size_: 1,
                },
            );
            let _args = rt::guard(args);
            if (*a).arity > 1 {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    args,
                    CodeGen::Value((*this).cg, js_type::kUnknown, 1),
                );
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                steps,
                GenReturnOverride_Lambda_5425::call(
                    (*this).guarded,
                    CallMethod(
                        *(*this).t,
                        Id(*(*this).t, *(*this).cls) as *mut Expression,
                        (*a).name,
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
                    ) as *mut Expression,
                ) as *mut Statement,
            );
        }
    }
}

// --- General Code Patterns
// ------------------------------------------------------

pub static kArrowStoreGCChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrowStoreGCChance() {
    Tunable::ctor(
        kArrowStoreGCChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ArrowStore.gc_chance".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to do GC".as_ptr(),
            __size_: 15,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kArrowStoreArgumentsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kArrowStoreArgumentsChance() {
    Tunable::ctor(
        kArrowStoreArgumentsChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ArrowStore.arguments_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to reference arguments".as_ptr(),
            __size_: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenArrowStore(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let t = T(ctx);
    let r = GenContext::rng(ctx);
    rt::local!(f_ctx, GenContext);
    GenContext::Nested(f_ctx, ctx, true, false, false, false);
    let _f_ctx = rt::guard(f_ctx);
    let mut f_cg = CodeGen::new(f_ctx);
    let mut f_body = __Cr_vector_Statement_ptr_35b77::new();
    let _f_body = rt::guard(&raw mut f_body);
    let num_locals = Random::Range(r, 1, 4) as i32;
    __Cr_vector_Statement_ptr_35b77::__Cr_reserve_usize_4df19(&raw mut f_body, num_locals as usize);
    for _ in 0..num_locals {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut f_body,
            CodeGen::Declare(
                &raw mut f_cg,
                CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 0),
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    let arrow_body = CodeGen::Expression(&raw mut f_cg, 2);
    let arrow: *mut Expression = {
        rt::temp!(t_2, vector_string_view);
        let mut t_3 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        *t_2.p() = vector_string_view::new();
        Arrow(
            t,
            t_2.live(),
            {
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_3 = [Return(t, arrow_body) as *mut Statement];
                            &raw const t_3
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
            false,
        ) as *mut Expression
    };
    let arrow_name = Builder::FreshName(
        (*f_ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"arrow".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut f_body,
        Let(t, arrow_name, arrow) as *mut Statement,
    );
    let result_name = Builder::FreshName(
        (*f_ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"res".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    );
    let mut call_arrow =
        Call(t, Id(t, arrow_name) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
            as *mut Expression;
    if Random::Chance(r, 0.5) {
        let wrap_name = Builder::FreshName(
            (*f_ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"wrap".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        let p = Builder::FreshName(
            (*f_ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let mut call_stmt = Return(
            t,
            Call(t, Id(t, p) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                as *mut Expression,
        ) as *mut Statement;
        if Random::Chance(r, 0.5) {
            {
                let mut t_5 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
                rt::temp!(t_6, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_4.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_5 = [call_stmt];
                            &raw const t_5
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                call_stmt = Try(
                    t,
                    t_4.live(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t_6.p() = __Cr_vector_Statement_ptr_35b77::new();
                        t_6.live()
                    },
                    std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                ) as *mut Statement;
            }
        }
        {
            let mut t_9 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_7, vector_string_view);
            let mut t_10 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
            vector_string_view::__Cr_ctor_T_494ed(
                t_7.p(),
                initializer_list_string_view {
                    __begin_: {
                        t_9 = [p];
                        &raw const t_9
                    } as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 1,
                },
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut f_body,
                FunctionDecl(
                    t,
                    wrap_name,
                    t_7.live(),
                    {
                        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                            t_8.p(),
                            initializer_list::<*mut Statement> {
                                __begin_: {
                                    t_10 = [call_stmt];
                                    &raw const t_10
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_8.live()
                    },
                    false,
                    false,
                ) as *mut Statement,
            );
        }
        {
            let mut t_12 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_11, __Cr_vector_Expression_ptr_1a37f);
            call_arrow = Call(t, Id(t, wrap_name) as *mut Expression, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_11.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_12 = [Id(t, arrow_name) as *mut Expression];
                            &raw const t_12
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_11.live()
            }) as *mut Expression;
        }
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut f_body,
        Let(t, result_name, call_arrow) as *mut Statement,
    );
    GenContext::Declare(f_ctx, result_name, js_type::kUnknown, false);
    let num_ops = Random::Range(r, 1, 4) as i32;
    for _ in 0..num_ops {
        if Random::Chance(r, 0.3) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut f_body,
                CodeGen::Stmt(
                    &raw mut f_cg,
                    Binary(
                        t,
                        CodeGen::RandomBinaryOp(r),
                        Id(t, result_name) as *mut Expression,
                        CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 0),
                    ) as *mut Expression,
                ),
            );
        } else if Random::Chance(r, 0.5) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut f_body,
                CodeGen::Stmt(
                    &raw mut f_cg,
                    Assign(t, CodeGen::Target(&raw mut f_cg), Id(t, result_name) as *mut Expression, assign_op::kAssign)
                        as *mut Expression,
                ),
            );
        } else {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut f_body,
                CodeGen::Stmt(
                    &raw mut f_cg,
                    CodeGen::CallWithArguments(&raw mut f_cg, Id(t, result_name) as *mut Expression, 2)
                        as *mut Expression,
                ),
            );
        }
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut f_body,
        Return(t, CodeGen::Value(&raw mut f_cg, js_type::kUnknown, 0)) as *mut Statement,
    );
    let f_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    Push(
        out,
        FunctionDecl(
            t,
            f_name,
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut f_body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    let call_f = CodeGen::Stmt(
        cg,
        Call(t, Id(t, f_name) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
            as *mut Expression,
    );
    if Random::Chance(r, 0.5) {
        Push(
            out,
            CountedLoop(
                t,
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                Num(t, LoopCount(r)) as *mut Expression,
                call_f,
            ) as *mut Statement,
        );
    } else {
        {
            let mut t_14 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_13, __Cr_vector_Expression_ptr_1a37f);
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
                                t_13.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_14 = [Id(t, f_name) as *mut Expression];
                                        &raw const t_14
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_13.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
        Push(out, call_f);
        {
            let mut t_16 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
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
                                t_15.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_16 = [Id(t, f_name) as *mut Expression];
                                        &raw const t_16
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_15.live()
                        },
                    ) as *mut Expression,
                ),
            );
        }
        Push(out, call_f);
    }
    true
}

pub static kDynamicFunctionStrictChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionStrictChance() {
    Tunable::ctor(
        kDynamicFunctionStrictChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.strict_chance".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to emit strict mode".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDynamicFunctionReflectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionReflectChance() {
    Tunable::ctor(
        kDynamicFunctionReflectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.reflect_construct_chance".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that Reflect.construct makes the function".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDynamicFunctionNewTargetValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionNewTargetValueChance() {
    Tunable::ctor(
        kDynamicFunctionNewTargetValueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.new_target_value_chance".as_ptr(),
            __size_: 60,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that Reflect.construct gets a value of the program as new.target rather than Proxy"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDynamicFunctionNewChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionNewChance() {
    Tunable::ctor(
        kDynamicFunctionNewChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.new_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of new Function(...) rather than Function(...)".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDynamicFunctionClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionClassChance() {
    Tunable::ctor(kDynamicFunctionClassChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.DynamicFunctionTransition.class_chance".as_ptr(), __size_: 49, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability of a derived class whose base constructor returns the function, rather than stores to the function".as_ptr(), __size_: 110, _of: std::marker::PhantomData });
}

pub static kDynamicFunctionMaxFields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionMaxFields() {
    Tunable::ctor(
        kDynamicFunctionMaxFields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.max_fields".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most fields of the derived class".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDynamicFunctionMaxStores: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDynamicFunctionMaxStores() {
    Tunable::ctor(
        kDynamicFunctionMaxStores.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DynamicFunctionTransition.max_stores".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most property stores to the function".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenDynamicFunctionTransition(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let r = GenContext::rng(ctx);
    let mut body = CodeGen::String_(cg);
    if Random::Chance(r, Tunable::call(kDynamicFunctionStrictChance.p())) {
        body = Binary(
            t,
            binary_op::kAdd,
            Str(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"'use strict'; ".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            body,
        ) as *mut Expression;
    }
    let func_ctor: *mut Expression = if Random::Chance(r, Tunable::call(kDynamicFunctionReflectChance.p())) {
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            let mut t_4 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Reflect".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"construct".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [
                                    Id(
                                        t,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Function".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                    ) as *mut Expression,
                                    Array(t, {
                                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin_: {
                                                    t_3 = [body];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size_: 1,
                                            },
                                        );
                                        t_2.live()
                                    }) as *mut Expression,
                                    if Random::Chance(r, Tunable::call(kDynamicFunctionNewTargetValueChance.p())) {
                                        CodeGen::Value(cg, js_type::kUnknown, 0)
                                    } else {
                                        Id(
                                            t,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"Proxy".as_ptr(),
                                                __size_: 5,
                                                _of: std::marker::PhantomData,
                                            },
                                        ) as *mut Expression
                                    },
                                ];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 3,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
    } else if Random::Chance(r, Tunable::call(kDynamicFunctionNewChance.p())) {
        {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            New(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Function".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_6 = [body];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
    } else {
        {
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
            Call(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Function".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_8 = [body];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                },
            ) as *mut Expression
        }
    };
    let fn_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"dynFn".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    );
    Push(out, Let(t, fn_name, func_ctor) as *mut Statement);
    GenContext::Declare(ctx, fn_name, js_type::kFunction, false);
    if Random::Chance(r, Tunable::call(kDynamicFunctionClassChance.p())) {
        let base_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Base".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        let o_param = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let base_ctor: *mut FunctionExpression = {
            let mut t_11 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_9, vector_string_view);
            let mut t_12 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_10, __Cr_vector_Statement_ptr_35b77);
            Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_9.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_11 = [o_param];
                                &raw const t_11
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_9.live()
                },
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_10.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_12 = [Return(t, Id(t, fn_name) as *mut Expression) as *mut Statement];
                                &raw const t_12
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_10.live()
                },
                false,
                false,
            )
        };
        let base_ctor_method = ClassMethod(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            base_ctor,
            method_kind::kConstructor,
            false,
        ) as *mut Node;
        {
            let mut t_14 = rt::room!([*mut Node; 1]);
            rt::temp!(t_13, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_13.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_14 = [base_ctor_method];
                        &raw const t_14
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            Push(out, ClassDecl(t, base_name, std::ptr::null_mut::<Expression>(), t_13.live()) as *mut Statement);
        }
        let def_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Derived".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        );
        let mut class_members = __Cr_vector_Node_ptr_bfb49::new();
        let _class_members = rt::guard(&raw mut class_members);
        let num_fields = Random::Range(r, 0, Tunable::AsInt(kDynamicFunctionMaxFields.p()) as isize) as i32;
        // A field initializer is strict code without `arguments`.
        rt::local!(field_ctx, GenContext);
        ClassFieldContext(field_ctx, ctx);
        let _field_ctx = rt::guard(field_ctx);
        let mut fcg = CodeGen::new(field_ctx);
        for _ in 0..num_fields {
            // A class field named "constructor" is a SyntaxError.
            let mut field = CodeGen::PropertyName(cg);
            if op_eq_i8_char_traits_i8_1(
                field,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"constructor".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            ) {
                field = Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"f".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut class_members,
                ClassField_Expression_ptr(
                    t,
                    Str(t, field) as *mut Expression,
                    CodeGen::Value(&raw mut fcg, js_type::kUnknown, 0),
                    false,
                ) as *mut Node,
            );
        }
        Push(
            out,
            ClassDecl(
                t,
                def_name,
                Id(t, base_name) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut class_members)).0,
            ) as *mut Statement,
        );
        let create_derived: *mut Statement = {
            let mut t_16 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_15, __Cr_vector_Expression_ptr_1a37f);
            CodeGen::Stmt(
                cg,
                New(t, Id(t, def_name) as *mut Expression, {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_15.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_16 = [CodeGen::Value(cg, js_type::kUnknown, 0)];
                                &raw const t_16
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_15.live()
                }) as *mut Expression,
            )
        };
        Push(
            out,
            CountedLoop(
                t,
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                Num(t, LoopCount(r)) as *mut Expression,
                create_derived,
            ) as *mut Statement,
        );
    } else {
        let num_props = Random::Range(r, 1, Tunable::AsInt(kDynamicFunctionMaxStores.p()) as isize) as i32;
        for _ in 0..num_props {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        CodeGen::Property(cg, Id(t, fn_name) as *mut Expression),
                        CodeGen::Value(cg, js_type::kUnknown, 0),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
        let call_fn =
            CodeGen::Stmt(cg, CodeGen::CallWithArguments(cg, Id(t, fn_name) as *mut Expression, 2) as *mut Expression);
        Push(
            out,
            CountedLoop(
                t,
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"i".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                Num(t, LoopCount(r)) as *mut Expression,
                call_fn,
            ) as *mut Statement,
        );
    }
    true
}

pub static kCrossContextPrivateStoreLoopChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCrossContextPrivateStoreLoopChance() {
    Tunable::ctor(
        kCrossContextPrivateStoreLoopChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.CrossContextPrivateStore.loop_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to wrap in a loop".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kCrossContextPrivateStoreAccessCheckedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kCrossContextPrivateStoreAccessCheckedChance() {
    Tunable::ctor(
        kCrossContextPrivateStoreAccessCheckedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.CrossContextPrivateStore.access_checked_chance".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to use access-checked receiver".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenCrossContextPrivateStore(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let r = GenContext::rng(ctx);
    let cls_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"PrivClass".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    );
    let mut members = __Cr_vector_Node_ptr_bfb49::new();
    let _members = rt::guard(&raw mut members);
    let num_fields = Random::Range(r, 1, 4) as i32;
    let mut private_names = vector_string_view::new();
    let _private_names = rt::guard(&raw mut private_names);
    // Class bodies are strict, and field initializers have no `arguments`.
    rt::local!(field_ctx, GenContext);
    ClassFieldContext(field_ctx, ctx);
    let _field_ctx = rt::guard(field_ctx);
    let mut fcg = CodeGen::new(field_ctx);
    rt::local!(method_ctx, GenContext);
    ClassMethodContext(method_ctx, ctx);
    let _method_ctx = rt::guard(method_ctx);
    let mut mcg = CodeGen::new(method_ctx);
    for _ in 0..num_fields {
        let p_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"p".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        vector_string_view::__Cr_push_back_T_7444b(&raw mut private_names, p_name);
        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
            &raw mut members,
            ClassField_Expression_ptr(
                t,
                PrivateId(t, p_name) as *mut Expression,
                CodeGen::Value(&raw mut fcg, js_type::kUnknown, 0),
                false,
            ) as *mut Node,
        );
    }
    let num_methods = Random::Range(r, 1, 3) as i32;
    let mut method_names = vector_string_view::new();
    let _method_names = rt::guard(&raw mut method_names);
    for _ in 0..num_methods {
        let m_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"m".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        vector_string_view::__Cr_push_back_T_7444b(&raw mut method_names, m_name);
        let obj_param = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let val_param = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let p_name = *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut private_names);
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        let target_obj: *mut Expression =
            if Random::Chance(r, 0.5) { Id(t, obj_param) as *mut Expression } else { This(t) as *mut Expression };
        if Random::Chance(r, 0.5) {
            let assign = ExprStmt(
                t,
                Assign(
                    t,
                    PrivateMember(t, target_obj, p_name) as *mut Expression,
                    Id(t, val_param) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ) as *mut Statement;
            if Random::Chance(r, 0.5) {
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                    rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_2 = [assign];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        &raw mut body,
                        Try(
                            t,
                            t_1.live(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"e".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_3.p() = __Cr_vector_Statement_ptr_35b77::new();
                                t_3.live()
                            },
                            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                        ) as *mut Statement,
                    );
                }
            } else {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut body, assign);
            }
        } else {
            let ret_ = Return(t, PrivateMember(t, target_obj, p_name) as *mut Expression) as *mut Statement;
            if Random::Chance(r, 0.5) {
                {
                    let mut t_6 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
                    let mut t_7 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_4.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_6 = [ret_];
                                &raw const t_6
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        &raw mut body,
                        Try(
                            t,
                            t_4.live(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"e".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                            {
                                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                    t_5.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin_: {
                                            t_7 = [Return(t, CodeGen::Value(&raw mut mcg, js_type::kUnknown, 0))
                                                as *mut Statement];
                                            &raw const t_7
                                        } as *const *mut Statement,
                                        __size_: 1,
                                    },
                                );
                                t_5.live()
                            },
                            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                        ) as *mut Statement,
                    );
                }
            } else {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut body, ret_);
            }
        }
        {
            let mut t_9 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_8, vector_string_view);
            rt::temp!(t_10, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                &raw mut members,
                ClassMethod(
                    t,
                    m_name,
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_8.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_9 = [obj_param, val_param];
                                        &raw const t_9
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 2,
                                },
                            );
                            t_8.live()
                        },
                        {
                            *t_10.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
                            t_10.live()
                        },
                        false,
                        false,
                    ),
                    method_kind::kMethod,
                    Random::Chance(r, 0.5),
                ) as *mut Node,
            );
        }
    }
    let mut base_expr: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, 0.5) {
        let base_name = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Base".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        let base_o = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let base_ctor: *mut FunctionExpression = {
            let mut t_13 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_11, vector_string_view);
            let mut t_14 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_12, __Cr_vector_Statement_ptr_35b77);
            Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_11.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_13 = [base_o];
                                &raw const t_13
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_11.live()
                },
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_12.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_14 = [if Random::Chance(r, 0.5) {
                                    Return(t, Id(t, base_o) as *mut Expression)
                                } else {
                                    Return(t, CodeGen::ObjectLiteral(&raw mut mcg, 0))
                                } as *mut Statement];
                                &raw const t_14
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_12.live()
                },
                false,
                false,
            )
        };
        let base_ctor_method = ClassMethod(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"constructor".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            base_ctor,
            method_kind::kConstructor,
            false,
        ) as *mut Node;
        {
            let mut t_16 = rt::room!([*mut Node; 1]);
            rt::temp!(t_15, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_15.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_16 = [base_ctor_method];
                        &raw const t_16
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            Push(out, ClassDecl(t, base_name, std::ptr::null_mut::<Expression>(), t_15.live()) as *mut Statement);
        }
        base_expr = Id(t, base_name) as *mut Expression;
    }
    Push(
        out,
        ClassDecl(
            t,
            cls_name,
            base_expr,
            &mut rt::scoped(__Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut members)).0,
        ) as *mut Statement,
    );
    GenContext::Declare(ctx, cls_name, js_type::kClass, false);
    let mut loop_body = __Cr_vector_Statement_ptr_35b77::new();
    let _loop_body = rt::guard(&raw mut loop_body);
    let rec_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"rec".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    );
    let rec_type = Random::Range(r, 0, 8) as i32;
    let mut receiver: *mut Expression;
    if rec_type == 0 {
        {
            let mut t_18 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_17, __Cr_vector_Expression_ptr_1a37f);
            receiver = CallMethod(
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
                    __data_: c"createAccessCheckedObject".as_ptr(),
                    __size_: 25,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_18 = [Bool(t, Random::Chance(r, 0.5)) as *mut Expression];
                                &raw const t_18
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_17.live()
                },
            ) as *mut Expression;
        }
    } else if rec_type == 1 {
        {
            let mut t_20 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_19, __Cr_vector_Expression_ptr_1a37f);
            receiver = New(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Proxy".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_19.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_20 = [CodeGen::ObjectLiteral(cg, 0), CodeGen::ObjectLiteral(cg, 0)];
                                &raw const t_20
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_19.live()
                },
            ) as *mut Expression;
        }
    } else if rec_type == 2 {
        receiver = CodeGen::ObjectLike(cg);
        if receiver.is_null() {
            receiver = CodeGen::ObjectLiteral(cg, 0);
        }
    } else if rec_type == 3 {
        {
            let mut t_22 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_21, __Cr_vector_Expression_ptr_1a37f);
            receiver = New(t, Id(t, cls_name) as *mut Expression, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_21.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_22 = [CodeGen::Value(cg, js_type::kUnknown, 0)];
                            &raw const t_22
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_21.live()
            }) as *mut Expression;
        }
    } else if rec_type == 4 {
        receiver = CodeGen::ArrayLiteral(cg, 0);
    } else if rec_type == 5 {
        receiver = CodeGen::String_(cg);
    } else if rec_type == 6 {
        receiver = CodeGen::Number(cg);
    } else {
        receiver = CodeGen::Value(cg, js_type::kUnknown, 0);
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut loop_body,
        Let(t, rec_name, receiver) as *mut Statement,
    );
    if Random::Chance(r, 0.5) {
        {
            let mut t_24 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_23, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                CodeGen::Stmt(
                    cg,
                    New(t, Id(t, cls_name) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_23.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_24 = [Id(t, rec_name) as *mut Expression];
                                    &raw const t_24
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_23.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
    let num_calls = Random::Range(r, 1, 4) as i32;
    for _ in 0..num_calls {
        let m = *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, &raw mut method_names);
        {
            let mut t_26 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_25, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut loop_body,
                CodeGen::Stmt(
                    cg,
                    CallMethod(t, Id(t, cls_name) as *mut Expression, m, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_25.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_26 =
                                        [Id(t, rec_name) as *mut Expression, CodeGen::Value(cg, js_type::kUnknown, 0)];
                                    &raw const t_26
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_25.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
    Push(
        out,
        CountedLoop(
            t,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"i".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            Num(t, LoopCount(r)) as *mut Expression,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut loop_body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

/// `{ using x = <disposable, null or undefined>; ... }`: see
/// generators/values_generators.cc.
pub unsafe fn GenUsingDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    GenUsingBlock(ctx, cg, out, /* is_await= */ false)
}

pub unsafe fn GenAwaitUsingDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    GenUsingBlock(ctx, cg, out, /* is_await= */ true)
}

pub static kRawThrowConditionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRawThrowConditionChance() {
    Tunable::ctor(
        kRawThrowConditionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RawThrow.condition_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to wrap throw in an if statement".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kRawThrowRuntimeConditionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kRawThrowRuntimeConditionChance() {
    Tunable::ctor(
        kRawThrowRuntimeConditionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.RawThrow.runtime_condition_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that the condition of a wrapped throw is a runtime value rather than a boolean literal"
                    .as_ptr(),
            __size_: 98,
            _of: std::marker::PhantomData,
        },
    );
}

/// The condition of a wrapped throw is a runtime boolean or its negation, as
/// in Fuzzilli's ConditionalThrowGenerator (CodeGenerators.swift:3123).
pub unsafe fn GenRawThrow(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let t = T(ctx);
    let r = GenContext::rng(ctx);
    let th = Throw(t, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Statement;
    if Random::Chance(r, Tunable::call(kRawThrowConditionChance.p())) {
        let mut condition: *mut Expression;
        if Random::Chance(r, Tunable::call(kRawThrowRuntimeConditionChance.p())) {
            condition = CodeGen::Variable(cg, js_type::kBoolean) as *mut Expression;
            if condition.is_null() {
                condition = CodeGen::Condition(cg, 1);
            }
            if Random::Coin(r) {
                condition = Unary(t, unary_op::kNot, condition) as *mut Expression;
            }
        } else {
            condition = CodeGen::Boolean(cg);
        }
        Push(out, If(t, condition, th, std::ptr::null_mut::<Statement>()) as *mut Statement);
    } else {
        Push(out, th);
    }
    true
}

pub unsafe fn GenNewTargetExpr(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    Push(
        out,
        Let(
            t,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"nt".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ),
            NewTarget(t) as *mut Expression,
        ) as *mut Statement,
    );
    true
}

pub static kWorkerTerminateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kWorkerTerminateChance() {
    Tunable::ctor(
        kWorkerTerminateChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.WorkerSpawn.terminate_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"chance to terminate the worker immediately".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn GenWorkerSpawn(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let r = GenContext::rng(ctx);
    let w_name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"w".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let worker_src = Str(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"onmessage = function(e) { postMessage(e.data); }".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    let worker_opts: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_2 = [Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"type".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                        Str(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"string".as_ptr(),
                                __size_: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_1.live()) as *mut Expression
    };
    {
        let mut t_4 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            Let(
                t,
                w_name,
                New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Worker".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [worker_src, worker_opts];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, w_name, js_type::kUnknown, false);
    {
        let mut t_6 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                CallMethod(
                    t,
                    Id(t, w_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"postMessage".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_6 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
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
    if Random::Chance(r, Tunable::call(kWorkerTerminateChance.p())) {
        Push(
            out,
            CodeGen::Stmt(
                cg,
                CallMethod(
                    t,
                    Id(t, w_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"terminate".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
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

        if Random::Coin(r) {
            Push(
                out,
                CodeGen::Stmt(
                    cg,
                    CallMethod(
                        t,
                        Id(t, w_name) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"getMessage".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                    ) as *mut Expression,
                ),
            );
        }
        Push(
            out,
            CodeGen::Stmt(
                cg,
                CallMethod(
                    t,
                    Id(t, w_name) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"terminate".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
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
    pub unsafe fn CreateDefault() -> unique_ptr_GeneratorSet {
        let mut set = make_unique_T_712::<Self>(Self::new());
        let _set = rt::guard(&raw mut set);
        let add = GeneratorSet_CreateDefault_Lambda { set: &raw mut set };
        // Values.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"IntegerDecl".as_ptr(),
            c"let v = <integer>".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenIntegerDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"FloatDecl".as_ptr(),
            c"let v = <number>".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenFloatDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"StringDecl".as_ptr(),
            c"let s = <string>".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenStringDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BooleanDecl".as_ptr(),
            c"let b = <boolean>".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenBooleanDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BigIntDecl".as_ptr(),
            c"let n = <bigint>".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenBigIntDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"RegExpDecl".as_ptr(),
            c"let re = /.../".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenRegExpDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"NullishDecl".as_ptr(),
            c"let v = null | undefined".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenNullishDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"UninitializedDecl".as_ptr(),
            c"let v; with a number type guess, maybe if (c) v = n".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenUninitializedDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"SymbolDecl".as_ptr(),
            c"let sym = Symbol(...)".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenSymbolDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ArrayDecl".as_ptr(),
            c"let arr = [...]".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenArrayDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ObjectDecl".as_ptr(),
            c"let obj = {...}".as_ptr(),
            3.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenObjectDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ConstructDecl".as_ptr(),
            c"let o = new Builtin(...)".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenConstructDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TypedArrayDecl".as_ptr(),
            c"let ta = new XArray(...)".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenTypedArrayDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ComputedDecl".as_ptr(),
            c"let v = <expression>".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenComputedDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TemplateDecl".as_ptr(),
            c"let s = `...${}...`".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenTemplateDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Destructuring".as_ptr(),
            c"let {a, b} = obj / let [x, y] = arr".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenDestructuring),
        );
        // Functions and classes.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"FunctionDecl".as_ptr(),
            c"function f(a, b) {...} f();".as_ptr(),
            4.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenFunctionDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ArrowDecl".as_ptr(),
            c"const f = (a) => {...}".as_ptr(),
            2.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenArrowDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ClassDecl".as_ptr(),
            c"class C extends ... {...}; new C()".as_ptr(),
            2.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenClassDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PrivateAccess".as_ptr(),
            c"o.#x / o.#x = v / o.#x op= v / o.#m() / #x in o".as_ptr(),
            8.0,
            kNeedsPrivate,
            Some(GenPrivateAccess),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"SuperAccess".as_ptr(),
            c"super.p / super[k] / super.p = v / super.p op= v / super.m(...)".as_ptr(),
            4.0,
            kNeedsMethod,
            Some(GenSuperAccess),
        );
        // Member slots only: the CodeGen mutator inserts their output into an
        // existing class body or object literal.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ClassMember".as_ptr(),
            c"a field, method or accessor for an existing class".as_ptr(),
            1.0,
            kClassSlot,
            Some(GenClassMember),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"LiteralMember".as_ptr(),
            c"a property, method, accessor, spread or __proto__ for an existing object literal".as_ptr(),
            1.0,
            kLiteralSlot,
            Some(GenLiteralMember),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Iife".as_ptr(),
            c"(function() {...})()".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenIife),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Closure".as_ptr(),
            c"captured variable mutated by an arrow, called repeatedly".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenClosure),
        );
        // Operations.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BinaryOp".as_ptr(),
            c"let v = a <op> b".as_ptr(),
            4.0,
            kNoRequirement,
            Some(GenBinaryOp),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Compare".as_ptr(),
            c"let b = a <cmp> b".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenCompare),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"UnaryOp".as_ptr(),
            c"let v = <op> a / a++ / delete o.p".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenUnaryOp),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Update".as_ptr(),
            c"x++ / --o.p".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenUpdate),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Assignment".as_ptr(),
            c"target (op)= value".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenAssignment),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PropertyLoad".as_ptr(),
            c"let v = obj.p".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenPropertyLoad),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PropertyStore".as_ptr(),
            c"obj.p = v".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenPropertyStore),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ElementLoad".as_ptr(),
            c"let v = arr[i]".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenElementLoad),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ElementStore".as_ptr(),
            c"arr[i] = v".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenElementStore),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PropertyDelete".as_ptr(),
            c"delete obj.p".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenPropertyDelete),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"MethodCall".as_ptr(),
            c"let v = obj.method(args)".as_ptr(),
            4.0,
            kNoRequirement,
            Some(GenMethodCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"FunctionCall".as_ptr(),
            c"let v = f(args) / f.call / f.apply".as_ptr(),
            4.0,
            kNoRequirement,
            Some(GenFunctionCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BuiltinCall".as_ptr(),
            c"let v = Math.max(...) / JSON.stringify(...) ...".as_ptr(),
            3.0,
            kNoRequirement,
            Some(GenBuiltinCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Construct".as_ptr(),
            c"let o = new C(args)".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenConstruct),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TypeCheck".as_ptr(),
            c"typeof / instanceof / in".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenTypeCheck),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"SpreadCall".as_ptr(),
            c"f(...arr) / o.m(...arr)".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenSpreadCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"StringOps".as_ptr(),
            c"string concatenation, indexing, cons/flat strings".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenStringOps),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TypedArrayOps".as_ptr(),
            c"typed array element access, detach, views".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenTypedArrayOps),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"MapSetOps".as_ptr(),
            c"Map/Set set/get/has/delete".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenMapSetOps),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"IntlOps".as_ptr(),
            c"Intl services with valid locales and options, locale-aware primitive methods".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenIntlOps),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"FrozenArrayOps".as_ptr(),
            c"sealed and frozen arrays with includes/indexOf/concat".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenFrozenArrayOps),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TemporalOps".as_ptr(),
            c"Temporal with valid arguments and options".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenTemporalOps),
        );
        // Weight 0: the A/B experiment compares JavaScript-only runs (Fuzzilli runs
        // without --wasm). The `wasm` preset enables it.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"WasmModule".as_ptr(),
            c"WebAssembly module from building blocks, instantiated and called".as_ptr(),
            0.0,
            kNoRequirement,
            Some(GenWasmModule),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Iteration".as_ptr(),
            c"Array.from / [...x] / Object.keys".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenIteration),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"DiscoveredApi".as_ptr(),
            c"new X()/X.m()/ns.f() for builtins the target reported".as_ptr(),
            6.0,
            kNoRequirement,
            Some(GenDiscoveredApi),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PrototypeMethodCall".as_ptr(),
            c"Builtin.prototype.m.call(otherReceiver, ...)".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenPrototypeMethodCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"UnboundMethodCall".as_ptr(),
            c"const m = obj.method; m.call/apply/bind(other, ...)".as_ptr(),
            1.5,
            kNoRequirement,
            Some(GenUnboundMethodCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BuiltinOverwrite".as_ptr(),
            c"Builtin.prototype.m = function...; Math.max = ...; Array.prototype[i] = v".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenBuiltinOverwrite),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ConstructorFunction".as_ptr(),
            c"function C(a, b) { if (!new.target) ...; this.x = a; }; new C()".as_ptr(),
            1.5,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenConstructorFunction),
        );
        // Control flow.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"CountedLoop".as_ptr(),
            c"for (let i = 0; i < N; i++) {...}".as_ptr(),
            3.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenCountedLoop),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"WhileLoop".as_ptr(),
            c"bounded while / do-while".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenWhileLoop),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ForOf".as_ptr(),
            c"for (const e of iterable) {...}".as_ptr(),
            2.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenForOf),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ForIn".as_ptr(),
            c"for (let k in obj) {...}".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenForIn),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"IfElse".as_ptr(),
            c"if (cond) {...} else {...}".as_ptr(),
            3.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenIfElse),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Switch".as_ptr(),
            c"switch (v) { case ...: }".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenSwitch),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"TryCatch".as_ptr(),
            c"try {...} catch (e) {...} finally {...}".as_ptr(),
            2.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenTryCatch),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Throw".as_ptr(),
            c"try { throw ... } catch {}".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenThrow),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"LabeledBlock".as_ptr(),
            c"L: { ... break L; }".as_ptr(),
            0.5,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenLabeledBlock),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Return".as_ptr(),
            c"if (cond) return v;".as_ptr(),
            1.0,
            kNeedsFunction,
            Some(GenReturn),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"BreakContinue".as_ptr(),
            c"if (cond) break/continue;".as_ptr(),
            0.5,
            kNeedsBreak,
            Some(GenBreakContinue),
        );
        // JIT.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"JitOptimize".as_ptr(),
            c"%PrepareFunctionForOptimization(f); f(); %OptimizeFunctionOnNextCall(f); f();".as_ptr(),
            4.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenJitOptimize),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"JitBaseline".as_ptr(),
            c"%CompileBaseline(f); f();".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenJitBaseline),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Deopt".as_ptr(),
            c"%DeoptimizeNow() / %DeoptimizeFunction(f)".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenDeopt),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"OsrLoop".as_ptr(),
            c"loop with %OptimizeOsr()".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenOsrLoop),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"JitTricky".as_ptr(),
            c"function f(i, ...) { if (i === k) {...} } called in a loop of i, optimized, sometimes twice".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenJitTricky),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"LazyDeopt".as_ptr(),
            c"active optimized frame deoptimized by a callback, a coercion hook or a bounded recursion".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenLazyDeopt),
        );
        // Typed functions, destructuring and scopes (typing_generators.cc).
        {
            rt::temp!(t_1, function_fn);
            function_fn::ctor_Lambda_void(t_1.p(), add);
            RegisterTypingGenerators(t_1.live());
        }
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"NativeCall".as_ptr(),
            c"%Native(...) from the environment table".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenNativeCall),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Gc".as_ptr(),
            c"gc() / %SimulateNewspaceFull()".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenGc),
        );
        // Object model.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PrototypeSet".as_ptr(),
            c"Object.setPrototypeOf / __proto__ =".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenPrototypeSet),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"DefineProperty".as_ptr(),
            c"Object.defineProperty(obj, k, {get/value...})".as_ptr(),
            1.5,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenDefineProperty),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ValueOfOverride".as_ptr(),
            c"obj.valueOf / toString / Symbol.toPrimitive = () => ...".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenValueOfOverride),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ElementsKind".as_ptr(),
            c"array elements kind transitions".as_ptr(),
            2.0,
            kNoRequirement,
            Some(GenElementsKind),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"FreezeSeal".as_ptr(),
            c"Object.freeze/seal/preventExtensions".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenFreezeSeal),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ProxyDecl".as_ptr(),
            c"let p = new Proxy(target, {traps})".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenProxyDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"With".as_ptr(),
            c"with (obj) {...}".as_ptr(),
            0.3,
            kNeedsSloppy | crate::experimental::redline::generators::generator::kRecursive,
            Some(GenWith),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ShapeChange".as_ptr(),
            c"add/delete properties on an object".as_ptr(),
            1.5,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenShapeChange),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Eval".as_ptr(),
            c"eval / indirect eval of a snippet".as_ptr(),
            0.3,
            kNoRequirement,
            Some(GenEval),
        );
        // Stress patterns.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Recursion".as_ptr(),
            c"f calls itself under try/catch, bounded or until a caught stack overflow".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenRecursion),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"WrapperChain".as_ptr(),
            c"w = wrap(w) N times (bind, Object.create, [w], proxy, string), then consumed".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenWrapperChain),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ManyProperties".as_ptr(),
            c"N distinct property names via stores, defineProperty or eval'd literals".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenManyProperties),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ReturnOverride".as_ptr(),
            c"class B { constructor(o) { return o; } } class D extends B { #p; static get(o) {...} }; new D(x)"
                .as_ptr(),
            1.5,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenReturnOverride),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ArgumentsUse".as_ptr(),
            c"arguments.length / arguments[i] / [...arguments]".as_ptr(),
            0.5,
            kNeedsArguments,
            Some(GenArgumentsUse),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ThisUse".as_ptr(),
            c"this.p load/store".as_ptr(),
            1.0,
            kNeedsThis,
            Some(GenThisUse),
        );
        // Async and generators.
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Await".as_ptr(),
            c"let v = await ...".as_ptr(),
            2.0,
            kNeedsAsync,
            Some(GenAwait),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"Yield".as_ptr(),
            c"let v = yield ...".as_ptr(),
            2.0,
            kNeedsGenerator,
            Some(GenYield),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"AsyncIife".as_ptr(),
            c"(async () => { ... await ... })()".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenAsyncIife),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"GeneratorIterate".as_ptr(),
            c"function* g(a) {...}; for (const x of g(v)) / it.next(), sometimes optimized".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenGeneratorIterate),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"PromiseThen".as_ptr(),
            c"promise.then(v => ..., e => ...)".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenPromiseThen),
        );
        // Typed builtin APIs that need several calls (api_generators.h).
        {
            rt::local!(range_1, vector_ApiGenerator);
            ApiGenerators(range_1);
            let _range_1 = rt::guard(range_1);
            for g in rt::each(vector_ApiGenerator::begin(range_1).__i_, vector_ApiGenerator::end(range_1).__i_) {
                GeneratorSet_CreateDefault_Lambda::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"WorkerSpawn".as_ptr(),
            c"spawn a WebWorker".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenWorkerSpawn),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"ArrowStore".as_ptr(),
            c"store an object or smi to an arrow function".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenArrowStore),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"DynamicFunctionTransition".as_ptr(),
            c"dynamic function with map transition".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenDynamicFunctionTransition),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"CrossContextPrivateStore".as_ptr(),
            c"cross-context private field store".as_ptr(),
            1.0,
            kNoRequirement,
            Some(GenCrossContextPrivateStore),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"UsingDecl".as_ptr(),
            c"{ using x = <disposable>; ... }".as_ptr(),
            1.0,
            crate::experimental::redline::generators::generator::kRecursive,
            Some(GenUsingDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"AwaitUsingDecl".as_ptr(),
            c"{ await using x = <disposable>; ... }".as_ptr(),
            1.0,
            kNeedsAsync | crate::experimental::redline::generators::generator::kRecursive,
            Some(GenAwaitUsingDecl),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"RawThrow".as_ptr(),
            c"throw ...".as_ptr(),
            0.5,
            kNoRequirement,
            Some(GenRawThrow),
        );
        GeneratorSet_CreateDefault_Lambda::call(
            &raw const add,
            c"NewTargetExpr".as_ptr(),
            c"let nt = new.target".as_ptr(),
            1.0,
            kNeedsArguments,
            Some(GenNewTargetExpr),
        );
        // generators/values_generators.cc: builtin instances, constructor
        // functions, iterables, disposables, resizable buffers, special values.
        {
            rt::temp!(t_2, function_fn);
            function_fn::ctor_Lambda_void(t_2.p(), add);
            AddValueGenerators(t_2.live());
        }
        // Program shapes and templates from Fuzzilli (shapes_generators.h).
        {
            rt::local!(range_2, vector_ShapesGenerator);
            ShapesGenerators(range_2);
            let _range_2 = rt::guard(range_2);
            for g in rt::each(vector_ShapesGenerator::begin(range_2).__i_, vector_ShapesGenerator::end(range_2).__i_) {
                GeneratorSet_CreateDefault_Lambda::call(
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
            rt::local!(range_3, vector_ShapesGenerator);
            TemplateGenerators(range_3);
            let _range_3 = rt::guard(range_3);
            for g in rt::each(vector_ShapesGenerator::begin(range_3).__i_, vector_ShapesGenerator::end(range_3).__i_) {
                GeneratorSet_CreateDefault_Lambda::call(
                    &raw const add,
                    (*g).name,
                    (*g).description,
                    (*g).weight,
                    (*g).requirements,
                    (*g).fn_,
                );
            }
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !Self::SetSelector(
            set.op_arrow(),
            unique_ptr_Selector_Generator::__Cr_new_T_192_5224d::<WeightedSelector<Generator>>(
                &mut rt::scoped(make_unique_7a94(
                    c"generator".as_ptr() as *const [i8; 10],
                    &mut rt::scoped(vector_pair_string_f64::new()).0,
                ))
                .0,
            ),
            error,
        ) {
            Log(
                log_level::kError,
                c"generators".as_ptr(),
                c"default generator strategy: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return unique_ptr_GeneratorSet::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_GeneratorSet::new(&raw mut set)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorSet_CreateDefault_Lambda {
    pub set: *mut unique_ptr_GeneratorSet,
}

impl GeneratorSet_CreateDefault_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: *const i8,
        mut description: *const i8,
        mut weight: f64,
        mut requirements: u32,
        mut fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
    ) {
        vector_unique_ptr_Generator::__Cr_push_back_T_73067(
            &raw mut (*(*(*this).set).op_arrow()).generators_,
            &mut rt::scoped(unique_ptr_Generator::__Cr_new_T_192_5224d::<FnGenerator>(
                &mut rt::scoped(make_unique_FnGenerator_36db(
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
        vector_Generator_ptr::__Cr_push_back_T_780bf(
            &raw mut (*(*(*this).set).op_arrow()).candidates_,
            (*vector_unique_ptr_Generator::back(&raw mut (*(*(*this).set).op_arrow()).generators_)).get(),
        );
    }
}

impl GeneratorSet {
    /// Installs a selection strategy and initializes it with the generators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn SetSelector(
        this: *mut Self,
        mut selector: unique_ptr_Selector_Generator,
        error: *mut basic_string<i8>,
    ) -> bool {
        let _selector = rt::guard(&raw mut selector);
        let this_1 = selector.op_arrow();
        if !((**(this_1 as *const *const Selector_vtable<Generator>)).Initialize)(
            this_1,
            &raw const (*this).candidates_,
            error,
        ) {
            return false;
        }
        unique_ptr_Selector_Generator::__Cr_op_assign_T_19d95::<*mut Generator>(
            &raw mut (*this).selector_,
            &raw mut selector,
        );
        true
    }

    pub unsafe fn Find(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *mut Generator {
        for g in rt::each(
            vector_unique_ptr_Generator::begin_const(&raw const (*this).generators_).__i_,
            vector_unique_ptr_Generator::end_const(&raw const (*this).generators_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                name,
                <basic_string<i8>>::to_string_view(Component::name((*g).op_arrow() as *const Component)),
            ) {
                return (*g).get();
            }
        }
        std::ptr::null_mut::<Generator>()
    }

    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_4df19(ret, vector_unique_ptr_Generator::size(&raw const (*this).generators_));
        for g in rt::each(
            vector_unique_ptr_Generator::begin_const(&raw const (*this).generators_).__i_,
            vector_unique_ptr_Generator::end_const(&raw const (*this).generators_).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, Component::name((*g).op_arrow() as *const Component));
        }
        core::mem::forget(_names);
    }

    /// Picks an applicable generator with the strategy, or nullptr.
    pub unsafe fn Pick(this: *const Self, ctx: *const GenContext) -> *mut Generator {
        let index: usize = {
            rt::temp!(t_2, __Cr_function_8eaa9<*const Generator>);
            let this_1 = (*this).selector_.op_arrow();
            ((**(this_1 as *const *const Selector_vtable<Generator>)).Pick)(
                this_1,
                &raw const (*this).candidates_,
                Builder::rng((*ctx).builder),
                {
                    <__Cr_function_8eaa9<*const Generator>>::__Cr_ctor_Lambda_void_Lambda_647_8ce56(
                        t_2.p(),
                        GeneratorSet_Pick_Lambda { ctx },
                    );
                    t_2.live()
                },
            )
        };
        if index == kNoChoice {
            std::ptr::null_mut::<Generator>()
        } else {
            *vector_Generator_ptr::op_index_const(&raw const (*this).candidates_, index)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorSet_Pick_Lambda {
    pub ctx: *const GenContext,
}

impl GeneratorSet_Pick_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *const Generator) -> bool { Generator::Applicable(g, (*this).ctx) }
}

// --- selection strategies for generators -----------------------------------
//
// To add one: derive from Selector<Generator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn RegisterBuiltinSelectors_Generator(registry: *mut SelectorRegistry<Generator>) {
    {
        rt::temp!(t_1, SelectorRegistry_Entry<Generator>);
        let v_2 = t_1.p();
        <basic_string<i8>>::ctor_string_view_0(
            &raw mut (*v_2).name,
            *AdaptiveSelector_kName.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_2).doc,
            c"weighted draw whose weights follow each generator's recent yield".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelector::<Generator>::Specs(&raw mut (*v_2).params);
        let t_3 = RegisterBuiltinSelectors_Generator_Lambda_6167 { _empty: 0 };
        (*v_2).factory = RegisterBuiltinSelectors_Generator_Lambda_6167::to_fn(&raw const t_3);
        SelectorRegistry::<Generator>::Register(registry, t_1.live());
    }
    {
        rt::temp!(t_4, SelectorRegistry_Entry<Generator>);
        let v_5 = t_4.p();
        <basic_string<i8>>::ctor_string_view_0(
            &raw mut (*v_5).name,
            *WeightedSelector_kName.p(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::ctor_0(
            &raw mut (*v_5).doc,
            c"one weighted random draw among the applicable generators".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        WeightedSelector::<Generator>::Specs(&raw mut (*v_5).params);
        let t_6 = RegisterBuiltinSelectors_Generator_Lambda_6184 { _empty: 0 };
        (*v_5).factory = RegisterBuiltinSelectors_Generator_Lambda_6184::to_fn(&raw const t_6);
        SelectorRegistry::<Generator>::Register(registry, t_4.live());
    }
    SelectorRegistry::<Generator>::SetDefault(registry, *WeightedSelector_kName.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_Generator_Lambda_6167 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_Generator_Lambda_6167 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> unique_ptr_Selector_Generator {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_Generator> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_Generator {
        let mut overrides = vector_pair_string_f64::new();
        let _overrides = rt::guard(&raw mut overrides);
        if !ReadWeightOverrides(params, &raw mut overrides, error) {
            return unique_ptr_Selector_Generator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let mut p = AdaptiveSelector::<Generator>::ReadParams(params);
        if !AdaptiveSelector::<Generator>::Validate(&raw const p, error) {
            return unique_ptr_Selector_Generator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_Selector_Generator::__Cr_new_T_192_5224d::<AdaptiveSelector<Generator>>(
            &mut rt::scoped(make_unique_c558(c"generator".as_ptr() as *const [i8; 10], &raw mut overrides, &raw mut p))
                .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterBuiltinSelectors_Generator_Lambda_6184 {
    pub _empty: u8,
}

impl RegisterBuiltinSelectors_Generator_Lambda_6184 {
    #[inline]
    pub unsafe fn __invoke(params: *const JsonValue, error: *mut basic_string<i8>) -> unique_ptr_Selector_Generator {
        Self::call(std::ptr::null::<Self>(), params, error)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*const JsonValue, *mut basic_string<i8>) -> unique_ptr_Selector_Generator> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        params: *const JsonValue,
        error: *mut basic_string<i8>,
    ) -> unique_ptr_Selector_Generator {
        let mut overrides = vector_pair_string_f64::new();
        let _overrides = rt::guard(&raw mut overrides);
        if !ReadWeightOverrides(params, &raw mut overrides, error) {
            return unique_ptr_Selector_Generator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // Names are checked against the generators in
        // Initialize().
        unique_ptr_Selector_Generator::__Cr_new_T_192_5224d::<WeightedSelector<Generator>>(
            &mut rt::scoped(make_unique_7a94(c"generator".as_ptr() as *const [i8; 10], &raw mut overrides)).0,
        )
    }
}

impl GeneratorSet {
    /// Generates roughly `count` statements at ctx.slot, appending them to
    /// `out`. Returns the number of generator invocations that produced code.
    pub unsafe fn Generate(
        this: *const Self,
        ctx: *mut GenContext,
        count: i32,
        out: *mut __Cr_vector_Statement_ptr_35b77,
    ) -> i32 {
        let mut produced: i32 = 0;
        let saved_out = (*ctx).out;
        for _ in 0..count {
            let g = Self::Pick(this, ctx);
            if g.is_null() {
                break;
            }
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                &raw mut (*Component::stats(g as *mut Component)).invocations.base,
                0,
            );
            let before = __Cr_vector_Statement_ptr_35b77::size(out);
            (*ctx).out = out;
            if FnGenerator::Generate(g as *mut FnGenerator, ctx, out)
                && __Cr_vector_Statement_ptr_35b77::size(out) > before
            {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Component::stats(g as *mut Component)).produced.base,
                    0,
                );
                produced = produced.wrapping_add(1);
            } else {
                __Cr_vector_Statement_ptr_35b77::__Cr_resize_usize_7584b(out, before);
            }
        }
        (*ctx).out = saved_out;
        produced
    }

    pub unsafe fn Components(ret: *mut vector_const_Component_ptr, this: *const Self) {
        *ret = vector_const_Component_ptr::new();
        let _components = rt::guard(ret);
        vector_const_Component_ptr::__Cr_reserve_usize_4df19(
            ret,
            vector_unique_ptr_Generator::size(&raw const (*this).generators_),
        );
        for g in rt::each(
            vector_unique_ptr_Generator::begin_const(&raw const (*this).generators_).__i_,
            vector_unique_ptr_Generator::end_const(&raw const (*this).generators_).__i_,
        ) {
            vector_const_Component_ptr::__Cr_push_back_T_780bf(ret, (*g).get() as *const Component);
        }
        core::mem::forget(_components);
    }
}

/// A generation context for inserting statements at `slot`: syntactic
/// context and visible variables are computed from the builder.
pub unsafe fn MakeGenContext(
    ret: *mut GenContext,
    builder: *mut Builder,
    slot: *const Builder_Slot,
    generators: *const GeneratorSet,
    env: *const Environment,
) {
    GenContext::ctor_Builder_ref(ret, builder, generators, env);
    let _ctx = rt::guard(ret);
    (*ret).slot = *slot;
    {
        rt::temp!(t_1, Builder_Context);
        Builder::ContextAtSlot(t_1.p(), builder, slot);
        Builder_Context::redline_op_assign_Context_ref_bc580(&raw mut (*ret).syntax, t_1.live());
    }
    {
        rt::temp!(t_2, vector_Variable);
        Builder::VisibleAtSlot(t_2.p(), builder, slot);
        vector_Variable::__Cr_op_assign_T_3184f(&raw mut (*ret).visible, t_2.live());
    }
    core::mem::forget(_ctx);
}

/// One list for each thread. The list is never deleted, so that the thread has
/// no destructor to run when it exits.
pub unsafe fn UsedGenerators() -> *mut vector_Generator_ptr {
    if !*UsedGenerators_used_guard.p() {
        *UsedGenerators_used.p() = rt::new_at(
            rt::operator_new(size_of::<vector_Generator_ptr>()) as *mut vector_Generator_ptr,
            vector_Generator_ptr::new(),
        );
        *UsedGenerators_used_guard.p() = true;
    }
    *UsedGenerators_used.p()
}

rt::thread_local! { pub static UsedGenerators_used: *mut vector_Generator_ptr; }

rt::thread_local! { pub static UsedGenerators_used_guard: bool; }

/// The generators that produced output on this thread since the last
/// BeginGeneratorUsage() (deduplicated). The engine credits them with the
/// execution of the mutation result and with its coverage, which feeds the
/// "adaptive" generator strategy.
pub unsafe fn BeginGeneratorUsage() { vector_Generator_ptr::__Cr_clear_b473f(UsedGenerators()); }

pub unsafe fn NoteGeneratorUsed(g: *mut Generator) {
    let used = UsedGenerators();
    if __Cr_op_eq_T_T_bc68b::<*mut Generator>(
        __Cr_find_T_T_T_232_a6d55::<Generator>(
            vector_Generator_ptr::begin(used),
            vector_Generator_ptr::end(used),
            &raw const g,
        ),
        vector_Generator_ptr::end(used),
    ) {
        vector_Generator_ptr::__Cr_push_back_T_7444b(used, g);
    }
}

pub unsafe fn GeneratorsUsed(ret: *mut vector_Generator_ptr) {
    vector_Generator_ptr::__Cr_ctor_T_b7b0f(ret, UsedGenerators());
}
