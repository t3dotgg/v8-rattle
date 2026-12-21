// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/members.cc, experimental/redline/generators/members.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::copies::lib::algorithm;
use crate::experimental::redline::copies::lib::algorithm::remove_if_private_name;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    assign, binary, chain, class_field_expression, class_method_expression, function, id, index, member, null, num,
    private_id, private_member, prop, prop_expression, return_, spread, str_, this_, try_, update,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, KnownKey, PrivateName, js_type};
use crate::experimental::redline::core_::known_keys::{
    add_class_keys, add_instance_keys, add_known_key, add_object_literal_keys, key_name,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, ClassBody, ClassData, ClassDeclaration, ClassExpression, Expression, FunctionExpression,
    Identifier, MemberExpression, MethodKind, NewExpression, Node, ObjectExpression, Property, PropertyKind, Statement,
    UpdateOp, VariableDeclaration, as_class_data_mut,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::GenContext;
use crate::imports::strtod;
use crate::lib::algorithm::{all_of, any_of, none_of};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, size_array_4};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::string::{add_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// --- class bodies ------------------------------------------------------------

/// The settings of class_decl that its member list uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberSettings {
    /// number of members
    pub count: i32,
    /// `super.x` reaches a superclass
    pub has_super_class: bool,
    pub static_chance: f64,
    pub method_async_chance: f64,
    pub method_generator_chance: f64,
    pub method_max_params: i32,
    pub method_max_statements: i32,
    pub method_this_store_chance: f64,
    pub super_call_chance: f64,
}

impl ClassMemberSettings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            count: 1,
            has_super_class: false,
            static_chance: 0.0,
            method_async_chance: 0.0,
            method_generator_chance: 0.0,
            method_max_params: 0,
            method_max_statements: 1,
            method_this_store_chance: 0.0,
            super_call_chance: 0.0,
        }
    }
}

/// The plan of the member list of a new class: its kinds and keys. The
/// private names are known before any body exists, so that the constructor,
/// the methods and the static block can all use them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberPlan {
    pub members: vector<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>,
    /// The private names that the class declares.
    pub private_names: vector<PrivateName, allocator<PrivateName>>,
}

impl ClassMemberPlan {
    #[inline]
    pub unsafe fn new() -> Self { Self { members: vector::new(), private_names: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.private_names.destroy();
        self.members.destroy();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassMemberPlanKind {
    Field,
    Method,
    Getter,
    Setter,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Name,
    Private,
    Computed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberPlanMember {
    pub kind: ClassMemberPlanKind,
    pub key_kind: KeyKind,
    pub is_static: bool,
    /// for kName and Private keys
    pub name: string_view,
}

impl ClassMemberPlanMember {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { kind: ClassMemberPlanKind::Field, key_kind: KeyKind::Name, is_static: false, name: string_view::new() }
    }
}

impl rt::Destroy for ClassMemberPlan {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassMemberPlan) { ClassMemberPlan::destroy(&*this) }
}

/// Adds the private names of a class to ctx.syntax.private_names while the
/// class body is generated, and restores the previous list at the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrivateNames {
    pub ctx: Ptr<GenContext>,
    pub saved: vector<PrivateName, allocator<PrivateName>>,
    pub restored: bool,
}

impl rt::Destroy for ScopedPrivateNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrivateNames) { ScopedPrivateNames::destroy(&*this) }
}

// --- object literal members --------------------------------------------------
//
// Fuzzilli makes object literal members with 12 generators
// (CodeGen/CodeGenerators.swift:861-1078). CodeGen::ObjectLiteral uses these.

/// The settings of CodeGen::ObjectLiteral that its methods use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralMemberSettings {
    /// nesting depth of the literal
    pub depth: i32,
    /// a getter rather than a method
    pub getter_chance: f64,
    /// body statements beyond the first one
    pub max_extra_statements: i32,
}

impl LiteralMemberSettings {
    #[inline]
    pub unsafe fn new() -> Self { Self { depth: 0, getter_chance: 0.0, max_extra_statements: 0 } }
}

pub unsafe fn gen_private_access_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_private_access(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_super_access_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_super_access(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_class_member_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_class_member(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_literal_member_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_literal_member(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// Fuzzilli: Environment/JavaScriptEnvironment.swift:307-310.
pub static PROPERTY_NAMES: rt::Const<[string_view; 8]> = rt::Const::new([
    string_view::of(c"a"),
    string_view::of(c"b"),
    string_view::of(c"c"),
    string_view::of(c"d"),
    string_view::of(c"e"),
    string_view::of(c"f"),
    string_view::of(c"!"),
    string_view::of(c"42"),
]);

pub static METHOD_NAMES: rt::Const<[string_view; 7]> = rt::Const::new([
    string_view::of(c"m"),
    string_view::of(c"n"),
    string_view::of(c"o"),
    string_view::of(c"?"),
    string_view::of(c"67"),
    string_view::of(c"valueOf"),
    string_view::of(c"toString"),
]);

pub static PRIVATE_FIELD_NAMES: rt::Const<[string_view; 6]> = rt::Const::new([
    string_view::of(c"a"),
    string_view::of(c"b"),
    string_view::of(c"c"),
    string_view::of(c"d"),
    string_view::of(c"e"),
    string_view::of(c"f"),
]);

pub static PRIVATE_METHOD_NAMES: rt::Const<[string_view; 4]> =
    rt::Const::new([string_view::of(c"m"), string_view::of(c"n"), string_view::of(c"o"), string_view::of(c"p")]);

pub unsafe fn pick_name<const N: usize>(r: Ptr<Random>, names: Ptr<[string_view; N]>) -> string_view {
    *names.cast::<string_view>().add(r.index(N))
}

/// True for a canonical array index such as "42": a numeric literal key.
pub unsafe fn is_index_name(name: string_view) -> bool {
    if name.empty() || name.size() > 9 || (name.size() > 1 && *name.index(0) as u8 == b'0') {
        return false;
    }
    all_of::<_, i8>(name.begin(), name.end(), |c: i8| c >= b'0' as i8 && c <= b'9' as i8)
}

// Members of classes and object literals, and the accesses to them. This
// file has the shared pools of member names and the members of class_decl.
// It also has the known keys of values and the member access generators.

// --- member names ------------------------------------------------------------
//
// Small pools of member names, after Fuzzilli's custom names
// (Environment/JavaScriptEnvironment.swift:307-310). Classes, object literals
// and the accesses draw from the same pools. Thus accesses often find a real
// member.

// --- member names ------------------------------------------------------------

/// A property name: a-f, "!" or "42".
pub unsafe fn random_member_property_name(r: Ptr<Random>) -> string_view { pick_name::<8>(r, PROPERTY_NAMES.p()) }

/// A method name: m, n, o, "?", "67", valueOf or toString.
pub unsafe fn random_member_method_name(r: Ptr<Random>) -> string_view { pick_name::<7>(r, METHOD_NAMES.p()) }

/// The name of a private field or accessor, without the '#': a-f.
pub unsafe fn random_private_field_name(r: Ptr<Random>) -> string_view { pick_name::<6>(r, PRIVATE_FIELD_NAMES.p()) }

/// The name of a private method, without the '#': m, n, o or p.
pub unsafe fn random_private_method_name(r: Ptr<Random>) -> string_view { pick_name::<4>(r, PRIVATE_METHOD_NAMES.p()) }

/// The key node for the member name `name`: an identifier, a numeric literal
/// or a string literal.
pub unsafe fn member_key(t: Ptr<Tree>, name: string_view) -> Ptr<Expression> {
    if is_identifier_name(name) {
        return id(t, name).cast();
    }
    if is_index_name(name) {
        return num(
            t,
            strtod(
                rt::scoped(string::with_string_view(name, rt::zeroed!(allocator<i8>))).0.c_str().raw(),
                ptr::null_mut(),
            ),
        )
        .cast();
    }
    str_(t, name).cast()
}

// --- class bodies ------------------------------------------------------------
//
// Fuzzilli makes class members with 22 generators that run inside a class
// definition (CodeGen/CodeGenerators.swift:1080-1594). class_decl draws the
// same kinds here: fields, methods, getters and setters, each one static or
// not, with a plain, private or computed key.

pub static CLASS_MEMBER_FIELD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_field_weight() {
    CLASS_MEMBER_FIELD_WEIGHT.p().construct(
        string_view::of(c"generators.ClassDecl.field_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a field among the members"),
    );
}

pub static CLASS_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_weight() {
    CLASS_MEMBER_METHOD_WEIGHT.p().construct(
        string_view::of(c"generators.ClassDecl.method_weight"),
        3.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a method among the members"),
    );
}

pub static CLASS_MEMBER_GETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_getter_weight() {
    CLASS_MEMBER_GETTER_WEIGHT.p().construct(
        string_view::of(c"generators.ClassDecl.getter_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a getter among the members"),
    );
}

pub static CLASS_MEMBER_SETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_weight() {
    CLASS_MEMBER_SETTER_WEIGHT.p().construct(
        string_view::of(c"generators.ClassDecl.setter_weight"),
        0.3,
        0.0,
        1e02,
        string_view::of(c"relative weight of a setter without a getter among the members"),
    );
}

pub static CLASS_MEMBER_ACCESSOR_PAIR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_pair_chance() {
    CLASS_MEMBER_ACCESSOR_PAIR_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.accessor_pair_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a getter gets a setter with the same key"),
    );
}

pub static CLASS_MEMBER_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_chance() {
    CLASS_MEMBER_PRIVATE_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.private_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that a member has a private name (#x)"),
    );
}

pub static CLASS_MEMBER_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_chance() {
    CLASS_MEMBER_COMPUTED_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.computed_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a member without a private name has a computed key ([k])"),
    );
}

pub static CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_variable_chance() {
    CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.computed_variable_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a computed key is a visible variable, not a symbol or a literal"),
    );
}

pub static CLASS_MEMBER_FIELD_INIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_field_init_chance() {
    CLASS_MEMBER_FIELD_INIT_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.field_init_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that a field has an initializer"),
    );
}

pub static CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_max_statements() {
    CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ClassDecl.accessor_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in a getter or setter body before its return or store"),
    );
}

pub static CLASS_MEMBER_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_store_chance() {
    CLASS_MEMBER_SETTER_STORE_CHANCE.p().construct(
        string_view::of(c"generators.ClassDecl.setter_store_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a setter stores its argument to a property of this"),
    );
}

pub static CLASS_MEMBER_PRIVATE_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_use_chance() {
    CLASS_MEMBER_PRIVATE_USE_CHANCE.p().construct(string_view::of(c"generators.ClassDecl.private_use_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a getter returns, or a method or setter stores to, a private field of this when the class has one"));
}

/// The well-known symbols, as keys of computed members.
pub static WELL_KNOWN_SYMBOLS: rt::Const<[string_view; 13]> = rt::Const::new([
    string_view::of(c"iterator"),
    string_view::of(c"asyncIterator"),
    string_view::of(c"toPrimitive"),
    string_view::of(c"hasInstance"),
    string_view::of(c"toStringTag"),
    string_view::of(c"species"),
    string_view::of(c"isConcatSpreadable"),
    string_view::of(c"unscopables"),
    string_view::of(c"match"),
    string_view::of(c"matchAll"),
    string_view::of(c"replace"),
    string_view::of(c"search"),
    string_view::of(c"split"),
]);

/// A key for a computed member: a visible variable, a well-known symbol or a
/// literal. Fuzzilli uses a random variable (CodeGenerators.swift:1164).
pub unsafe fn computed_key(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    if !ctx.cannot_throw && r.chance(CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE.p().call()) {
        let id = cg.variable(js_type::UNKNOWN);
        if !id.is_null() {
            return id.cast();
        }
    }
    if r.coin() {
        return member(
            t,
            ast_builder::id(t, string_view::of(c"Symbol")).cast(),
            pick_name::<13>(r, WELL_KNOWN_SYMBOLS.p()),
        )
        .cast();
    }
    cg.key()
}

/// A private name of the pool that `taken` does not hold yet, or "".
pub unsafe fn free_private_name<const N: usize>(
    r: Ptr<Random>,
    names: Ptr<[string_view; N]>,
    taken: Ptr<vector<PrivateName, allocator<PrivateName>>>,
) -> string_view {
    let start = r.index(N);
    for i in 0..N {
        let name = *names.cast::<string_view>().add(start.wrapping_add(i) % N);
        if none_of(taken.begin(), taken.end(), move |p: Ptr<PrivateName>| eq(p.name, name)) {
            return name;
        }
    }
    string_view::new()
}

/// The context of a method, getter or setter body of the class.
pub unsafe fn member_body_context(
    ret: Ptr<GenContext>,
    ctx: Ptr<GenContext>,
    is_static: bool,
    has_super_class: bool,
    is_async: bool,
    is_generator: bool,
) {
    ctx.nested(ret, true, false, is_async, is_generator);
    let _nested = rt::guard(ret);
    ret.m().syntax.strict = true;
    ret.m().syntax.in_method = true;
    ret.m().syntax.has_super_class = has_super_class;
    ret.m().syntax.static_member = is_static;
    ret.m().syntax.class_this = true;
    core::mem::forget(_nested);
}

/// The context of a field initializer: strict code with `this`, without
/// `arguments`.
pub unsafe fn field_init_context(ret: Ptr<GenContext>, ctx: Ptr<GenContext>, is_static: bool, has_super_class: bool) {
    ctx.nested(ret, true, true, false, false);
    let _nested = rt::guard(ret);
    ret.m().syntax.strict = true;
    ret.m().syntax.in_class_field = true;
    ret.m().syntax.has_arguments = false;
    ret.m().syntax.in_method = true;
    ret.m().syntax.has_super_class = has_super_class;
    ret.m().syntax.static_member = is_static;
    ret.m().syntax.class_this = true;
    core::mem::forget(_nested);
}

/// A private field of the class with the given staticness, or nullptr. Only
/// fields: an accessor that reads or writes another accessor could call
/// itself through it.
pub unsafe fn own_private_field(r: Ptr<Random>, plan: Ptr<ClassMemberPlan>, is_static: bool) -> Ptr<PrivateName> {
    rt::scoped!(
        vector<Ptr<PrivateName>, allocator<Ptr<PrivateName>>>,
        candidates = vector::<Ptr<PrivateName>, allocator<Ptr<PrivateName>>>::new()
    );
    for p in rt::each(plan.private_names.begin().__i, plan.private_names.end().__i) {
        let field = any_of(plan.members.begin(), plan.members.end(), move |m: Ptr<ClassMemberPlanMember>| {
            matches!(m.key_kind, KeyKind::Private) && eq(m.name, p.name) && matches!(m.kind, ClassMemberPlanKind::Field)
        });
        if field && p.is_static == is_static {
            candidates.push_back_move(p);
        }
    }
    if candidates.empty() { Ptr::null() } else { *r.pick_mut(candidates.p()) }
}

/// `this.<name> = value` for a method or a setter. The name is never the key
/// of an accessor of the class, so that a setter cannot call itself.
pub unsafe fn this_store(
    ctx: Ptr<GenContext>,
    inner: Ptr<CodeGen>,
    plan: Ptr<ClassMemberPlan>,
    is_static: bool,
    value: Ptr<Expression>,
) -> Ptr<Statement> {
    let r = ctx.rng();
    let t = ctx.tree();
    if r.chance(CLASS_MEMBER_PRIVATE_USE_CHANCE.p().call()) {
        let p = own_private_field(r, plan, is_static);
        if !p.is_null() {
            return inner
                .stmt(assign(t, private_member(t, this_(t).cast(), p.name).cast(), value, AssignOp::Assign).cast());
        }
    }
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for name in rt::values_in(PROPERTY_NAMES.p()) {
        let accessor = any_of(plan.members.begin(), plan.members.end(), {
            let name = name.p();
            move |m: Ptr<ClassMemberPlanMember>| {
                matches!(m.key_kind, KeyKind::Name)
                    && eq(m.name, *name)
                    && matches!(m.kind, ClassMemberPlanKind::Getter | ClassMemberPlanKind::Setter)
            }
        });
        if !accessor {
            names.push_back_copy(name);
        }
    }
    if names.empty() {
        return Ptr::null();
    }
    inner.stmt(
        assign(t, inner.property_with_name(this_(t).cast(), *r.pick_mut(names.p())), value, AssignOp::Assign).cast(),
    )
}

pub unsafe fn build_member(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    settings: Ptr<ClassMemberSettings>,
    plan: Ptr<ClassMemberPlan>,
    m: Ptr<ClassMemberPlanMember>,
) -> Ptr<Node> {
    let r = ctx.rng();
    let t = ctx.tree();
    let mut computed = false;
    let key: Ptr<Expression>;
    match m.key_kind {
        KeyKind::Name => {
            key = member_key(t, m.name);
        }
        KeyKind::Private => {
            key = private_id(t, m.name).cast();
        }
        KeyKind::Computed => {
            key = computed_key(ctx, cg);
            computed = true;
        }
    }
    match m.kind {
        ClassMemberPlanKind::Field => {
            rt::object!(GenContext, nested = field_init_context(ctx, m.is_static, settings.has_super_class));
            let mut inner = CodeGen::new(nested);
            let value: Ptr<Expression> = if r.chance(CLASS_MEMBER_FIELD_INIT_CHANCE.p().call()) {
                inner.value(js_type::UNKNOWN, 1)
            } else {
                Ptr::null()
            };
            let field = class_field_expression(t, key, value, m.is_static);
            field.m().computed = computed;
            field.cast()
        }
        ClassMemberPlanKind::Method => {
            rt::object!(
                GenContext,
                nested = member_body_context(
                    ctx,
                    m.is_static,
                    settings.has_super_class,
                    r.chance(settings.method_async_chance),
                    r.chance(settings.method_generator_chance)
                )
            );
            let np = r.range(0, settings.method_max_params as isize) as i32;
            rt::object!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                params = cg.parameters(nested, np, string_view::of(c"a"), Ptr::null(), Ptr::null())
            );
            let mut inner = CodeGen::new(nested);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = inner.body(
                    nested,
                    1i32.wrapping_add(r.small_count(settings.method_max_statements.wrapping_sub(1), 0.5))
                )
            );
            if r.chance(settings.method_this_store_chance) {
                let s = this_store(ctx, inner.p(), plan, m.is_static, inner.value(js_type::UNKNOWN, 1));
                if !s.is_null() {
                    body.push_back_copy(s);
                }
            }
            if settings.has_super_class && r.chance(settings.super_call_chance) {
                super_method_call(nested, inner.p(), body);
            }
            body.push_back_move(
                return_(t, if r.coin() { this_(t).cast() } else { inner.value(js_type::UNKNOWN, 1) }).cast(),
            );
            let fn_ = function(
                t,
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                nested.syntax.in_async,
                nested.syntax.in_generator,
            );
            fn_.base_function_data.params.assign_move(params);
            let method = class_method_expression(t, key, fn_, MethodKind::Method, m.is_static);
            method.m().computed = computed;
            method.cast()
        }
        ClassMemberPlanKind::Getter => {
            rt::object!(
                GenContext,
                nested = member_body_context(ctx, m.is_static, settings.has_super_class, false, false)
            );
            let mut inner = CodeGen::new(nested);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = inner.body(nested, r.small_count(CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p().as_int(), 0.5))
            );
            let mut result: Ptr<Expression> = Ptr::null();
            if r.chance(CLASS_MEMBER_PRIVATE_USE_CHANCE.p().call()) {
                let p = own_private_field(r, plan, m.is_static);
                if !p.is_null() {
                    result = private_member(t, this_(t).cast(), p.name).cast();
                }
            }
            if result.is_null() {
                result = inner.value(js_type::UNKNOWN, 1);
            }
            body.push_back_move(return_(t, result).cast());
            let getter = class_method_expression(
                t,
                key,
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                    false,
                    false,
                ),
                MethodKind::Get,
                m.is_static,
            );
            getter.m().computed = computed;
            getter.cast()
        }
        ClassMemberPlanKind::Setter => {
            let param = ctx.builder.fresh_name(string_view::of(c"v"));
            rt::object!(
                GenContext,
                nested = member_body_context(ctx, m.is_static, settings.has_super_class, false, false)
            );
            nested.declare(param, js_type::UNKNOWN, false);
            let mut inner = CodeGen::new(nested);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = inner.body(nested, r.small_count(CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p().as_int(), 0.5))
            );
            if r.chance(CLASS_MEMBER_SETTER_STORE_CHANCE.p().call()) {
                let s = this_store(ctx, inner.p(), plan, m.is_static, id(t, param).cast());
                if !s.is_null() {
                    body.push_back_copy(s);
                }
            }
            let setter = class_method_expression(
                t,
                key,
                function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                    false,
                    false,
                ),
                MethodKind::Set,
                m.is_static,
            );
            setter.m().computed = computed;
            setter.cast()
        }
    }
}

pub unsafe fn plan_class_members(
    ret: Ptr<ClassMemberPlan>,
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    settings: Ptr<ClassMemberSettings>,
) {
    let r = ctx.rng();
    *ret.m() = ClassMemberPlan::new();
    let _plan = rt::guard(ret);
    rt::scoped!(vector<f64, allocator<f64>>, weights = vector::from_initializer_list(initializer_list::of(&[CLASS_MEMBER_FIELD_WEIGHT.p().call(), CLASS_MEMBER_METHOD_WEIGHT.p().call(), CLASS_MEMBER_GETTER_WEIGHT.p().call(), CLASS_MEMBER_SETTER_WEIGHT.p().call()])));
    let mut i: i32 = 0;
    while i < settings.count {
        let mut m = ClassMemberPlanMember::new();
        match r.weighted(weights.p()) {
            0 => {
                m.kind = ClassMemberPlanKind::Field;
            }
            1 => {
                m.kind = ClassMemberPlanKind::Method;
            }
            2 => {
                m.kind = ClassMemberPlanKind::Getter;
            }
            _ => {
                m.kind = ClassMemberPlanKind::Setter;
            }
        }
        m.is_static = r.chance(settings.static_chance);
        let pair =
            matches!(m.kind, ClassMemberPlanKind::Getter) && r.chance(CLASS_MEMBER_ACCESSOR_PAIR_CHANCE.p().call());
        if r.chance(CLASS_MEMBER_PRIVATE_CHANCE.p().call()) {
            let name: string_view = if matches!(m.kind, ClassMemberPlanKind::Method) {
                free_private_name::<4>(r, PRIVATE_METHOD_NAMES.p(), ret.private_names.p())
            } else {
                free_private_name::<6>(r, PRIVATE_FIELD_NAMES.p(), ret.private_names.p())
            };
            if !name.empty() {
                m.key_kind = KeyKind::Private;
                m.name = name;
                let mut p = PrivateName::new();
                p.name = name;
                p.is_static = m.is_static;
                p.readable = !matches!(m.kind, ClassMemberPlanKind::Setter);
                p.writable = matches!(m.kind, ClassMemberPlanKind::Field | ClassMemberPlanKind::Setter) || pair;
                p.callable = matches!(m.kind, ClassMemberPlanKind::Method);
                ret.private_names.push_back_copy_3(p.p());
            }
        }
        if !matches!(m.key_kind, KeyKind::Private) {
            if r.chance(CLASS_MEMBER_COMPUTED_CHANCE.p().call()) {
                m.key_kind = KeyKind::Computed;
            } else {
                m.name = if matches!(m.kind, ClassMemberPlanKind::Method) {
                    random_member_method_name(r)
                } else {
                    random_member_property_name(r)
                };
            }
        }
        ret.members.push_back_copy_3(m.p());
        if pair && !matches!(m.key_kind, KeyKind::Computed) {
            let mut setter = m;
            setter.kind = ClassMemberPlanKind::Setter;
            ret.members.push_back_copy_3(setter.p());
        }
        i += 1;
    }
    core::mem::forget(_plan);
}

/// Appends the members of `plan` to `members`. ctx.syntax.private_names must
/// contain the private names of the plan.
pub unsafe fn build_class_members(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    settings: Ptr<ClassMemberSettings>,
    plan: Ptr<ClassMemberPlan>,
    members: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
) {
    for m in rt::each(plan.members.begin().__i, plan.members.end().__i) {
        let member = build_member(ctx, cg, settings, plan, m);
        if !member.is_null() {
            members.push_back_copy(member);
        }
    }
}

impl ScopedPrivateNames {
    pub unsafe fn construct(&self, ctx: Ptr<GenContext>, names: Ptr<vector<PrivateName, allocator<PrivateName>>>) {
        self.m().ctx = ctx;
        self.m().saved = vector::new_copy_vector_2::<21>(ctx.syntax.private_names.p());
        self.m().restored = false;
        rt::scoped!(vector<PrivateName, allocator<PrivateName>>, all = vector::new_copy_vector_2::<21>(names));
        for p in rt::each(self.saved.begin_mut().__i, self.saved.end_mut().__i) {
            if none_of(names.begin(), names.end(), move |own: Ptr<PrivateName>| eq(own.name, p.name)) {
                let mut outer = *p;
                outer.outer = true;
                all.push_back_copy_3(outer.p());
            }
        }
        self.ctx.syntax.private_names.assign_move(all.p());
    }

    pub unsafe fn destroy(&self) {
        self.restore();
        self.saved.destroy();
    }

    /// Restores the previous list before the end of the scope.
    pub unsafe fn restore(&self) {
        if !self.restored {
            self.ctx.syntax.private_names.assign_move(self.saved.p());
            self.m().restored = true;
        }
    }
}

// --- object literal members --------------------------------------------------
//
// Fuzzilli: ObjectLiteralMethod-, ObjectLiteralComputedMethod-,
// ObjectLiteralGetter-, ObjectLiteralSetter-, ObjectLiteralComputedGetter-,
// ObjectLiteralComputedSetter- and ObjectLiteralPrototypeGenerator
// (CodeGen/CodeGenerators.swift:917-1078).

pub static LITERAL_SETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_setter_chance() {
    LITERAL_SETTER_CHANCE.p().construct(
        string_view::of(c"codegen.object.setter_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is a setter"),
    );
}

pub static LITERAL_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_computed_chance() {
    LITERAL_COMPUTED_CHANCE.p().construct(string_view::of(c"codegen.object.computed_method_chance"), 0.25, 0.0, 1.0, string_view::of(c"probability that an object-literal method or accessor has a computed key (a symbol, a variable or a literal)"));
}

pub static LITERAL_METHOD_POOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_pool_chance() {
    LITERAL_METHOD_POOL_CHANCE.p().construct(
        string_view::of(c"codegen.object.method_pool_name_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method takes its name from the method name pool"),
    );
}

pub static LITERAL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_max_params() {
    LITERAL_METHOD_MAX_PARAMS.p().construct(
        string_view::of(c"codegen.object.method_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of an object-literal method"),
    );
}

/// Fuzzilli: randomAsyncAndGeneratorFlags(), CodeGenerators.swift:256-263.
pub static LITERAL_METHOD_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_async_chance() {
    LITERAL_METHOD_ASYNC_CHANCE.p().construct(
        string_view::of(c"codegen.object.method_async_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is async only"),
    );
}

pub static LITERAL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_generator_chance() {
    LITERAL_METHOD_GENERATOR_CHANCE.p().construct(
        string_view::of(c"codegen.object.method_generator_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is a generator only"),
    );
}

pub static LITERAL_METHOD_ASYNC_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_async_generator_chance() {
    LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p().construct(
        string_view::of(c"codegen.object.method_async_generator_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is an async generator"),
    );
}

pub static LITERAL_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_setter_store_chance() {
    LITERAL_SETTER_STORE_CHANCE.p().construct(
        string_view::of(c"codegen.object.setter_store_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal setter stores its argument to a backing property of this"),
    );
}

pub static LITERAL_PROTO_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_proto_null_chance() {
    LITERAL_PROTO_NULL_CHANCE.p().construct(
        string_view::of(c"codegen.object.proto_null_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a __proto__ entry is null"),
    );
}

pub static PROTOTYPE_TYPES: rt::Const<[JsType; 10]> = rt::Const::new([
    js_type::OBJECT,
    js_type::ARRAY,
    js_type::FUNCTION,
    js_type::CLASS,
    js_type::MAP,
    js_type::SET,
    js_type::REGEXP,
    js_type::DATE,
    js_type::ERROR,
    js_type::PROMISE,
]);

/// The key node of an object literal property named `name`: a plain key, or
/// a computed well-known symbol for "Symbol.x".
pub unsafe fn literal_key(t: Ptr<Tree>, name: string_view, computed: Ptr<bool>) -> Ptr<Expression> {
    *computed.m() = false;
    if name.starts_with_str_2(c"Symbol.".p()) {
        *computed.m() = true;
        return member(t, id(t, string_view::of(c"Symbol")).cast(), name.substr_i8(7, usize::MAX)).cast();
    }
    member_key(t, name)
}

/// A method, getter or setter of an object literal. Its key is `name` or a
/// computed key. A method has parameters and can be async, a generator or
/// both. A setter stores its argument.
pub unsafe fn literal_method(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    mut name: string_view,
    settings: Ptr<LiteralMemberSettings>,
) -> Ptr<Node> {
    let r = ctx.rng();
    let t = ctx.tree();
    let mut kind = METHOD;
    if r.chance(settings.getter_chance) {
        kind = GETTER;
    } else if r.chance(LITERAL_SETTER_CHANCE.p().call()) {
        kind = SETTER;
    }
    if kind == METHOD && r.chance(LITERAL_METHOD_POOL_CHANCE.p().call()) {
        name = random_member_method_name(r);
    }
    let mut computed = false;
    let key: Ptr<Expression>;
    if r.chance(LITERAL_COMPUTED_CHANCE.p().call()) {
        key = computed_key(ctx, cg);
        computed = true;
    } else {
        key = literal_key(t, name, computed.p());
    }
    let mut is_async = false;
    let mut is_generator = false;
    if kind == METHOD {
        match {
            r.weighted(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    LITERAL_METHOD_ASYNC_CHANCE.p().call(),
                    LITERAL_METHOD_GENERATOR_CHANCE.p().call(),
                    LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p().call(),
                    1.0 - LITERAL_METHOD_ASYNC_CHANCE.p().call()
                        - LITERAL_METHOD_GENERATOR_CHANCE.p().call()
                        - LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p().call(),
                ])))
                .0,
            ))
        } {
            0 => {
                is_async = true;
            }
            1 => {
                is_generator = true;
            }
            2 => {
                is_async = true;
                is_generator = true;
            }
            _ => {}
        }
    }
    rt::object!(GenContext, nested = ctx.nested(true, false, is_async, is_generator));
    nested.m().syntax.in_method = true;
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let mut param = string_view::new();
    if kind == METHOD {
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_2 = cg.parameters(
                nested,
                r.range(0, LITERAL_METHOD_MAX_PARAMS.p().as_int() as isize) as i32,
                string_view::of(c"a"),
                Ptr::null(),
                Ptr::null()
            )
        );
        params.assign_move(t_2);
    } else if kind == SETTER {
        param = ctx.builder.fresh_name(string_view::of(c"v"));
        nested.declare(param, js_type::UNKNOWN, false);
    }
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(
            nested,
            (if kind == SETTER { 0i32 } else { 1i32 }).wrapping_add(r.small_count(settings.max_extra_statements, 0.5))
        )
    );
    if kind == SETTER {
        // A backing property that no accessor of the pools has: the setter
        // cannot call itself.
        if r.chance(LITERAL_SETTER_STORE_CHANCE.p().call()) {
            rt::object!(string, mut backing = add_str(c"_".p(), Ptr::to(&mut rt::scoped(string::with_string_view(if is_identifier_name(name) { name } else { string_view::of(c"p") }, rt::zeroed!(allocator<i8>))).0)));
            body.push_back_move(
                inner.stmt(
                    assign(
                        t,
                        member(t, this_(t).cast(), t.intern(backing.to_basic_string_view())).cast(),
                        id(t, param).cast(),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
        }
    } else {
        body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, settings.depth.wrapping_add(1))).cast());
    }
    let fn_: Ptr<FunctionExpression> = {
        let mut t_2 = rt::room!([string_view; 1]);
        function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(
                &mut rt::scoped(if kind == SETTER {
                    t_2 = [param];
                    vector::from_initializer_list(initializer_list::<string_view>::of(t_2.p().raw()))
                } else {
                    vector::<string_view, allocator<string_view>>::new()
                })
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            is_async,
            is_generator,
        )
    };
    if kind == METHOD {
        fn_.base_function_data.params.assign_move(params.p());
    }
    let property = prop_expression(t, key, fn_.cast(), computed);
    if kind == METHOD {
        property.m().method = true;
    } else {
        property.m().property_kind = if kind == GETTER { PropertyKind::Get } else { PropertyKind::Set };
    }
    property.cast()
}

pub type LiteralMethodEnum = u32;
pub const METHOD: LiteralMethodEnum = 0;
pub const GETTER: LiteralMethodEnum = 1;
pub const SETTER: LiteralMethodEnum = 2;

/// `__proto__: v` with an object (or null) as v.
pub unsafe fn literal_prototype(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>, depth: i32) -> Ptr<Node> {
    let r = ctx.rng();
    let t = ctx.tree();
    let mut value: Ptr<Expression>;
    if r.chance(LITERAL_PROTO_NULL_CHANCE.p().call()) {
        value = null(t).cast();
    } else {
        value = cg
            .variable(
                *PROTOTYPE_TYPES.p().cast::<JsType>().add(r.index(size_array_4::<JsType, 10>(PROTOTYPE_TYPES.p()))),
            )
            .cast();
        if value.is_null() {
            value = cg.variable(js_type::OBJECT).cast();
        }
        if value.is_null() {
            value = cg.object_literal(depth.wrapping_add(1));
        }
    }
    prop(t, string_view::of(c"__proto__"), value).cast()
}

// --- known keys --------------------------------------------------------------

/// The variable name of `expression`, or "".
pub unsafe fn variable_name(expression: Ptr<Expression>) -> string_view {
    let id: Ptr<Identifier> =
        if !expression.is_null() { expression.as_::<Identifier, { Identifier::KIND as u8 }>() } else { Ptr::null() };
    if !id.is_null() { id.name } else { string_view::new() }
}

pub unsafe fn record_keys(ctx: Ptr<GenContext>, name: string_view, keys: Ptr<vector<KnownKey, allocator<KnownKey>>>) {
    if keys.empty() {
        return;
    }
    let recorded = ctx.builder.record_info(name).keys.p();
    for key in rt::each(keys.begin().__i, keys.end().__i) {
        add_known_key(recorded, key);
    }
}

// --- known keys --------------------------------------------------------------
//
// Generators record the keys of the values that they make (see
// BindingInfo::keys). Property() and method_call() then use real members.

/// Records the keys of the value that `init` makes for the new variable
/// `name`. The value is an object literal, a class expression, or
/// `new C(...)` of a class with known keys.
pub unsafe fn record_declared_keys(ctx: Ptr<GenContext>, name: string_view, init: Ptr<Expression>) {
    if init.is_null() {
        return;
    }
    let t = ctx.tree();
    rt::scoped!(vector<KnownKey, allocator<KnownKey>>, keys = vector::<KnownKey, allocator<KnownKey>>::new());
    let object = init.as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>();
    if !object.is_null() {
        add_object_literal_keys(t, object, keys.p());
    } else {
        let cls = init.as_::<ClassExpression, { ClassExpression::KIND as u8 }>();
        if !cls.is_null() {
            add_class_keys(t, rt::base_after!(cls, Expression, ClassData).body, keys.p());
        } else {
            let construct = init.as_::<NewExpression, { NewExpression::KIND as u8 }>();
            if !construct.is_null() {
                let callee = variable_name(construct.callee);
                if !callee.empty() {
                    let info = ctx.builder.info_of(callee);
                    if !info.is_null() {
                        add_instance_keys(info.keys.p(), keys.p());
                    }
                }
            }
        }
    }
    record_keys(ctx, name, keys.p());
}

/// Records the keys of the class that `statement` declares. The statement is
/// a class declaration, or a const bound to a class expression. The keys that
/// the class inherits from a known superclass are recorded too.
pub unsafe fn record_class_keys(ctx: Ptr<GenContext>, name: string_view, statement: Ptr<Statement>) {
    let mut cls: Ptr<ClassData> = Ptr::null();
    let declaration = statement.as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>();
    if !declaration.is_null() {
        cls = if declaration.is_null() {
            Ptr::null()
        } else {
            declaration.cast::<u8>().add(size_of::<Statement>()).cast()
        };
    } else {
        let variable = statement.as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
        if !variable.is_null() {
            if variable.declarations.size() == 1 && !(*variable.declarations.index(0)).init.is_null() {
                let p_ =
                    (*variable.declarations.index(0)).init.as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>();
                cls = if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() };
            }
        }
    }
    if cls.is_null() {
        return;
    }
    rt::scoped!(vector<KnownKey, allocator<KnownKey>>, keys = vector::<KnownKey, allocator<KnownKey>>::new());
    add_class_keys(ctx.tree(), cls.body, keys.p());
    // The members of a known superclass, unless the class replaces them.
    let super_name = variable_name(cls.super_class);
    if !super_name.empty() {
        let info = ctx.builder.info_of(super_name);
        if !info.is_null() {
            for key in rt::each(info.keys.begin().__i, info.keys.end().__i) {
                if algorithm::none_of(keys.begin_mut(), keys.end_mut(), move |own: Ptr<KnownKey>| {
                    eq(own.name, key.name) && own.on_instance == key.on_instance
                }) {
                    keys.push_back_copy_3(key);
                }
            }
        }
    }
    record_keys(ctx, name, keys.p());
}

/// Records the key and the value type of the store `target = value` when
/// `target` is `x.p` or `x["p"]` on a variable `x`.
pub unsafe fn record_store(ctx: Ptr<GenContext>, target: Ptr<Expression>, value: Ptr<Expression>) {
    let member = target.as_::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if member.is_null() {
        return;
    }
    let object = variable_name(member.object);
    let key = key_name(ctx.tree(), member.property, member.computed);
    if object.empty() || key.empty() {
        return;
    }
    record_keys(
        ctx,
        object,
        Ptr::to(
            &mut rt::scoped(vector::<KnownKey, allocator<KnownKey>>::from_initializer_list_known_key(
                initializer_list::of(&[KnownKey {
                    name: key,
                    type_: Builder::guess_type(value),
                    arity: -1,
                    on_instance: false,
                }]),
            ))
            .0,
        ),
    );
}

/// A random own key of the value of the variable that `object` names, or
/// nothing. With `methods_only`, only a method.
pub unsafe fn random_known_key(
    ctx: Ptr<GenContext>,
    object: Ptr<Expression>,
    methods_only: bool,
) -> optional_3<KnownKey> {
    let name = variable_name(object);
    if name.empty() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let info = ctx.builder.info_of(name);
    if info.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    rt::scoped!(
        vector<Ptr<KnownKey>, allocator<Ptr<KnownKey>>>,
        candidates = vector::<Ptr<KnownKey>, allocator<Ptr<KnownKey>>>::new()
    );
    for key in rt::each(info.keys.begin().__i, info.keys.end().__i) {
        if !key.on_instance && (!methods_only || key.arity >= 0) {
            candidates.push_back_move(key);
        }
    }
    if candidates.empty() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    optional_3::from_value_4(*ctx.rng().pick_mut(candidates.p()))
}

/// The known key that the member expression `target` reads or writes, or
/// nothing.
pub unsafe fn known_key_of(ctx: Ptr<GenContext>, target: Ptr<Expression>) -> optional_3<KnownKey> {
    let member = target.as_::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if member.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let object = variable_name(member.object);
    let key = key_name(ctx.tree(), member.property, member.computed);
    if object.empty() || key.empty() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let info = ctx.builder.info_of(object);
    if info.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    for known in rt::each(info.keys.begin().__i, info.keys.end().__i) {
        if !known.on_instance && eq(known.name, key) {
            return optional_3::from_value_4(known);
        }
    }
    optional_3::from_nullopt_t(NULLOPT)
}

// --- PrivateAccess -----------------------------------------------------------
//
// Fuzzilli: PrivatePropertyRetrievalGenerator, PrivatePropertyAssignment-,
// PrivatePropertyUpdate- and PrivateMethodCallGenerator
// (CodeGen/CodeGenerators.swift:2597-2655). Fuzzilli puts every access in a
// try block. Here an access on `this` in a member of the declaring class
// cannot throw, so it is guarded only sometimes.

pub static PRIVATE_ACCESS_THIS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_this_chance() {
    PRIVATE_ACCESS_THIS_CHANCE.p().construct(
        string_view::of(c"generators.PrivateAccess.this_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that the receiver is this when this has the private name"),
    );
}

pub static PRIVATE_ACCESS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_guard_chance() {
    PRIVATE_ACCESS_GUARD_CHANCE.p().construct(
        string_view::of(c"generators.PrivateAccess.guard_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an access on this is in a try block too"),
    );
}

pub static PRIVATE_ACCESS_BRAND_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_brand_check_chance() {
    PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p().construct(
        string_view::of(c"generators.PrivateAccess.brand_check_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability of a brand check (#x in o) instead of an access"),
    );
}

pub static PRIVATE_ACCESS_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_optional_chance() {
    PRIVATE_ACCESS_OPTIONAL_CHANCE.p().construct(
        string_view::of(c"generators.PrivateAccess.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a load is an optional chain (o?.#x)"),
    );
}

pub static PRIVATE_ACCESS_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_update_chance() {
    PRIVATE_ACCESS_UPDATE_CHANCE.p().construct(
        string_view::of(c"generators.PrivateAccess.update_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a store to a readable name is a compound assignment or an increment"),
    );
}

pub static PRIVATE_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_max_args() {
    PRIVATE_ACCESS_MAX_ARGS.p().construct(
        string_view::of(c"generators.PrivateAccess.max_args"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most arguments of a private method call"),
    );
}

// --- generators --------------------------------------------------------------
//
// GeneratorSet::CreateDefault() registers these.

/// `o.#x`, `o.#x = v`, `o.#x op= v`, `o.#m(...)` and `#x in o`, with the
/// private names of the enclosing classes.
pub unsafe fn gen_private_access(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = ctx.tree();
    if ctx.syntax.private_names.empty() {
        return false;
    }
    let name = *r.pick_mut(ctx.syntax.private_names.p());
    let s = ctx.syntax.p();
    // `this` before super() in a derived constructor is a reference_error.
    let this_usable = s.has_this && s.class_this && !(s.in_constructor && s.has_super_class);
    let this_fits = this_usable && !name.outer && name.is_static == s.static_member;
    let guarded = move |statement: Ptr<Statement>, guard: bool| {
        let mut t_4 = rt::room!([Ptr<Statement>; 1]);
        rt::temp!(t_2, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        rt::temp!(t_3, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        out.push_back_move(if guard {
            t_4 = [statement];
            *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(t_4.p().raw()));
            let a = t_2.live();
            let a_2 = string_view::of(c"e");
            *t_3.p().m() = vector::new();
            try_(t, a, a_2, t_3.live(), Ptr::null()).cast()
        } else {
            statement
        });
    };
    if r.chance(PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p().call()) {
        // `#x in o` throws only if o is not an object.
        let on_this = this_usable && r.coin();
        let object: Ptr<Expression> = if on_this { this_(t).cast() } else { cg.object_like() };
        let check = binary(t, BinaryOp::In, private_id(t, name.name).cast(), object).cast::<Expression>();
        if on_this {
            out.push_back_move(cg.declare(check, js_type::BOOLEAN, string_view::of(c"b")));
        } else {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                range = cg.declare_guarded(check, js_type::BOOLEAN, string_view::of(c"b"))
            );
            for st in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                out.push_back_copy(st);
            }
        }
        return true;
    }
    let on_this = this_fits && r.chance(PRIVATE_ACCESS_THIS_CHANCE.p().call());
    let receiver: Ptr<Expression> = if on_this { this_(t).cast() } else { cg.object_like() };
    let guard = !on_this || r.chance(PRIVATE_ACCESS_GUARD_CHANCE.p().call());
    // Choose an operation that the kind of the name allows.
    rt::scoped!(vector<i32, allocator<i32>>, ops = vector::<i32, allocator<i32>>::new()); // 0 load, 1 store, 2 call
    if name.readable {
        ops.push_back_move(0);
    }
    if name.writable {
        ops.push_back_move(1);
    }
    if name.callable {
        ops.push_back_move(2);
        ops.push_back_move(2);
    }
    if ops.empty() {
        return false;
    }
    match *r.pick_mut(ops.p()) {
        0 => {
            let mut load = private_member(t, receiver, name.name).cast::<Expression>();
            if r.chance(PRIVATE_ACCESS_OPTIONAL_CHANCE.p().call()) {
                (*load).cast_mut::<MemberExpression>().m().optional = true;
                load = chain(t, load).cast();
            }
            if guard {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    range = cg.declare_guarded(load, js_type::UNKNOWN, string_view::of(c"v"))
                );
                for st in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    out.push_back_copy(st);
                }
            } else {
                out.push_back_move(cg.declare(load, js_type::UNKNOWN, string_view::of(c"v")));
            }
            true
        }
        1 => {
            let target = private_member(t, receiver, name.name).cast::<Expression>();
            let store: Ptr<Expression> = if name.readable && r.chance(PRIVATE_ACCESS_UPDATE_CHANCE.p().call()) {
                if r.coin() {
                    update(t, if r.coin() { UpdateOp::Increment } else { UpdateOp::Decrement }, r.coin(), target).cast()
                } else {
                    assign(t, target, cg.value(js_type::NUMBER, 0), CodeGen::random_compound_assign_op(r)).cast()
                }
            } else {
                assign(t, target, cg.value(js_type::UNKNOWN, 0), AssignOp::Assign).cast()
            };
            guarded(cg.stmt(store), guard);
            true
        }
        _ => {
            let call: Ptr<Expression> = {
                let a = private_member(t, receiver, name.name).cast::<Expression>();
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    t_4 = cg.arguments_i32(0, PRIVATE_ACCESS_MAX_ARGS.p().as_int())
                );
                ast_builder::call(t, a, t_4).cast()
            };
            if guard {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    range = cg.declare_guarded(call, js_type::UNKNOWN, string_view::of(c"v"))
                );
                for st in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    out.push_back_copy(st);
                }
            } else {
                out.push_back_move(cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
            }
            true
        }
    }
}

// --- SuperAccess -------------------------------------------------------------
//
// Fuzzilli: SuperPropertyRetrieval-, SuperPropertyAssignment-,
// ComputedSuperPropertyRetrieval-, ComputedSuperPropertyAssignment-,
// SuperPropertyUpdate- and SuperMethodCallGenerator
// (CodeGen/CodeGenerators.swift:2579-2704). They run in every method with a
// home object: class members and object literal methods and accessors. The
// names come from the shared member pools, so that they often find a member
// of the superclass.

pub static SUPER_ACCESS_LOAD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_load_weight() {
    SUPER_ACCESS_LOAD_WEIGHT.p().construct(
        string_view::of(c"generators.SuperAccess.load_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p and super[k] loads"),
    );
}

pub static SUPER_ACCESS_STORE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_store_weight() {
    SUPER_ACCESS_STORE_WEIGHT.p().construct(
        string_view::of(c"generators.SuperAccess.store_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p = v and super[k] = v stores"),
    );
}

pub static SUPER_ACCESS_UPDATE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_update_weight() {
    SUPER_ACCESS_UPDATE_WEIGHT.p().construct(
        string_view::of(c"generators.SuperAccess.update_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p op= v updates"),
    );
}

pub static SUPER_ACCESS_CALL_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_call_weight() {
    SUPER_ACCESS_CALL_WEIGHT.p().construct(
        string_view::of(c"generators.SuperAccess.call_weight"),
        2.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.m(...) calls"),
    );
}

pub static SUPER_ACCESS_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_computed_chance() {
    SUPER_ACCESS_COMPUTED_CHANCE.p().construct(
        string_view::of(c"generators.SuperAccess.computed_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a load or a store has a computed key (super[k])"),
    );
}

pub static SUPER_ACCESS_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_variable_key_chance() {
    SUPER_ACCESS_VARIABLE_KEY_CHANCE.p().construct(
        string_view::of(c"generators.SuperAccess.variable_key_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a computed key is a visible variable rather than a key literal"),
    );
}

pub static SUPER_ACCESS_METHOD_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_method_name_chance() {
    SUPER_ACCESS_METHOD_NAME_CHANCE.p().construct(
        string_view::of(c"generators.SuperAccess.method_name_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that a load or a store uses a method name of the pool rather than a property name",
        ),
    );
}

pub static SUPER_ACCESS_COMMON_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_common_method_chance() {
    SUPER_ACCESS_COMMON_METHOD_CHANCE.p().construct(string_view::of(c"generators.SuperAccess.common_method_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a call uses a method that every object has, rather than a method name of the pool in a try block"));
}

pub static SUPER_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_max_args() {
    SUPER_ACCESS_MAX_ARGS.p().construct(
        string_view::of(c"generators.SuperAccess.max_args"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most arguments of a super method call"),
    );
}

pub static SUPER_ACCESS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_declare_chance() {
    SUPER_ACCESS_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.SuperAccess.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the result of a call is bound to a variable"),
    );
}

/// The methods of Object.prototype: every super chain ends there, unless a
/// prototype is null. Their arities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonMethod {
    pub name: string_view,
    pub arity: i32,
}

pub static COMMON_METHODS: rt::Const<[CommonMethod; 6]> = rt::Const::new([
    CommonMethod { name: string_view::of(c"toString"), arity: 0 },
    CommonMethod { name: string_view::of(c"valueOf"), arity: 0 },
    CommonMethod { name: string_view::of(c"toLocaleString"), arity: 0 },
    CommonMethod { name: string_view::of(c"hasOwnProperty"), arity: 1 },
    CommonMethod { name: string_view::of(c"isPrototypeOf"), arity: 1 },
    CommonMethod { name: string_view::of(c"propertyIsEnumerable"), arity: 1 },
]);

/// `super.<name>` or `super[key]`.
pub unsafe fn super_member(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    if r.chance(SUPER_ACCESS_COMPUTED_CHANCE.p().call()) {
        let mut key: Ptr<Expression> = Ptr::null();
        if r.chance(SUPER_ACCESS_VARIABLE_KEY_CHANCE.p().call()) {
            key = cg.variable(js_type::UNKNOWN).cast();
        }
        if key.is_null() {
            key = cg.key();
        }
        return index(t, t.make_super(-1, -1).cast(), key).cast();
    }
    let name: string_view = if r.chance(SUPER_ACCESS_METHOD_NAME_CHANCE.p().call()) {
        random_member_method_name(r)
    } else {
        random_member_property_name(r)
    };
    cg.property_with_name(t.make_super(-1, -1).cast(), name)
}

/// Appends `super.m(...)` to `out`. A method that every object has cannot
/// throw. Another method name of the pool is called in a try block.
pub unsafe fn super_method_call(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    let common = r.chance(SUPER_ACCESS_COMMON_METHOD_CHANCE.p().call());
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let name: string_view;
    if common {
        let method =
            COMMON_METHODS.p().cast::<CommonMethod>().add(r.index(size_array_4::<CommonMethod, 6>(COMMON_METHODS.p())));
        name = method.name;
        let mut i: i32 = 0;
        while i < method.arity {
            args.push_back_move(cg.value(js_type::UNKNOWN, 1));
            i += 1;
        }
    } else {
        name = random_member_method_name(r);
        rt::object!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            t_2 = cg.arguments_i32(0, SUPER_ACCESS_MAX_ARGS.p().as_int())
        );
        args.assign_move(t_2);
    }
    let call = ast_builder::call(
        t,
        cg.property_with_name(t.make_super(-1, -1).cast(), name),
        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
    )
    .cast::<Expression>();
    // Before super() in a derived constructor, the call throws too.
    if !common || (ctx.syntax.in_constructor && ctx.syntax.has_super_class) {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            range = cg.declare_guarded(call, js_type::UNKNOWN, string_view::of(c"v"))
        );
        for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            out.push_back_copy(s);
        }
    } else if r.chance(SUPER_ACCESS_DECLARE_CHANCE.p().call()) {
        out.push_back_move(cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    } else {
        out.push_back_move(cg.stmt(call));
    }
}

/// `super.p`, `super[k]`, `super.p = v`, `super[k] = v`, `super.p op= v` and
/// `super.m(...)` in a method with a home object.
pub unsafe fn gen_super_access(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = ctx.tree();
    if !ctx.syntax.in_method {
        return false;
    }
    // In a derived constructor, code before super() cannot use `super.x`:
    // the access reads `this`. Such code goes into a try block.
    let guard = ctx.syntax.in_constructor && ctx.syntax.has_super_class;
    let statement = move |e: Ptr<Expression>| {
        let s = cg.stmt(e);
        let mut t_4 = rt::room!([Ptr<Statement>; 1]);
        rt::temp!(t_2, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        rt::temp!(t_3, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        out.push_back_move(if guard {
            t_4 = [s];
            *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(t_4.p().raw()));
            let a = t_2.live();
            let a_2 = string_view::of(c"e");
            *t_3.p().m() = vector::new();
            try_(t, a, a_2, t_3.live(), Ptr::null()).cast()
        } else {
            s
        });
    };
    match {
        r.weighted(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                SUPER_ACCESS_LOAD_WEIGHT.p().call(),
                SUPER_ACCESS_STORE_WEIGHT.p().call(),
                SUPER_ACCESS_UPDATE_WEIGHT.p().call(),
                SUPER_ACCESS_CALL_WEIGHT.p().call(),
            ])))
            .0,
        ))
    } {
        0 => {
            if guard {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    range = cg.declare_guarded(super_member(ctx, cg), js_type::UNKNOWN, string_view::of(c"v"))
                );
                for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    out.push_back_copy(s);
                }
            } else {
                out.push_back_move(cg.declare(super_member(ctx, cg), js_type::UNKNOWN, string_view::of(c"v")));
            }
            true
        }
        1 => {
            // Sets the property on `this` unless a setter of the superclass
            // takes the value.
            statement(assign(t, super_member(ctx, cg), cg.value(js_type::UNKNOWN, 0), AssignOp::Assign).cast());
            true
        }
        2 => {
            // Fuzzilli updates with a number.
            let target = cg.property_with_name(t.make_super(-1, -1).cast(), random_member_property_name(r));
            statement(assign(t, target, cg.value(js_type::NUMBER, 0), CodeGen::random_compound_assign_op(r)).cast());
            true
        }
        _ => {
            super_method_call(ctx, cg, out);
            true
        }
    }
}

// --- member generators -------------------------------------------------------

pub static CLASS_MEMBER_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_static_chance() {
    CLASS_MEMBER_STATIC_CHANCE.p().construct(
        string_view::of(c"generators.ClassMember.static_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the new member is static"),
    );
}

pub static CLASS_MEMBER_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_params() {
    CLASS_MEMBER_METHOD_MAX_PARAMS.p().construct(
        string_view::of(c"generators.ClassMember.method_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a new method"),
    );
}

pub static CLASS_MEMBER_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_statements() {
    CLASS_MEMBER_METHOD_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ClassMember.method_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the body of a new method before its return"),
    );
}

pub static CLASS_MEMBER_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_async_chance() {
    CLASS_MEMBER_ASYNC_CHANCE.p().construct(
        string_view::of(c"generators.ClassMember.async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is async"),
    );
}

pub static CLASS_MEMBER_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_generator_chance() {
    CLASS_MEMBER_GENERATOR_CHANCE.p().construct(
        string_view::of(c"generators.ClassMember.generator_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is a generator"),
    );
}

pub static CLASS_MEMBER_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_this_store_chance() {
    CLASS_MEMBER_THIS_STORE_CHANCE.p().construct(
        string_view::of(c"generators.ClassMember.this_store_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method stores to a property of this"),
    );
}

pub static CLASS_MEMBER_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_super_call_chance() {
    CLASS_MEMBER_SUPER_CALL_CHANCE.p().construct(
        string_view::of(c"generators.ClassMember.super_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method of a derived class calls a super method"),
    );
}

pub static LITERAL_MEMBER_PROPERTY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_property_weight() {
    LITERAL_MEMBER_PROPERTY_WEIGHT.p().construct(
        string_view::of(c"generators.LiteralMember.property_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a plain property"),
    );
}

pub static LITERAL_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_method_weight() {
    LITERAL_MEMBER_METHOD_WEIGHT.p().construct(
        string_view::of(c"generators.LiteralMember.method_weight"),
        3.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a method or an accessor"),
    );
}

pub static LITERAL_MEMBER_COMPUTED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_computed_weight() {
    LITERAL_MEMBER_COMPUTED_WEIGHT.p().construct(
        string_view::of(c"generators.LiteralMember.computed_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a property with a visible variable as computed key"),
    );
}

pub static LITERAL_MEMBER_SPREAD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_spread_weight() {
    LITERAL_MEMBER_SPREAD_WEIGHT.p().construct(
        string_view::of(c"generators.LiteralMember.spread_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a spread of a visible object"),
    );
}

pub static LITERAL_MEMBER_PROTO_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_proto_weight() {
    LITERAL_MEMBER_PROTO_WEIGHT.p().construct(
        string_view::of(c"generators.LiteralMember.proto_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a __proto__ entry, if the literal has none"),
    );
}

pub static LITERAL_MEMBER_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_getter_chance() {
    LITERAL_MEMBER_GETTER_CHANCE.p().construct(
        string_view::of(c"generators.LiteralMember.getter_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is a getter"),
    );
}

pub static LITERAL_MEMBER_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_max_extra_statements() {
    LITERAL_MEMBER_MAX_EXTRA_STATEMENTS.p().construct(
        string_view::of(c"generators.LiteralMember.max_extra_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements a new method gets beyond its first one"),
    );
}

/// Member generators (ClassSlot, LiteralSlot) append one new member (or an
/// accessor pair) for ctx.member_owner to ctx.member_out. Fuzzilli's
/// CodeGenMutator also inserts code into class bodies and object literals
/// (Mutators/CodeGenMutator.swift:31-78).
///
/// A field, method, getter or setter for an existing class body.
pub unsafe fn gen_class_member(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    if ctx.member_owner.is_null() || !ctx.member_owner.is::<{ ClassBody::KIND as u8 }>() || ctx.member_out.is_null() {
        return false;
    }
    let cls = ctx.builder.parent_of(ctx.member_owner);
    let data: Ptr<ClassData> = if !cls.is_null() { as_class_data_mut(cls) } else { Ptr::null() };
    let mut settings = ClassMemberSettings::new();
    settings.count = 1;
    settings.has_super_class = !data.is_null() && !data.super_class.is_null();
    settings.static_chance = CLASS_MEMBER_STATIC_CHANCE.p().call();
    settings.method_async_chance = CLASS_MEMBER_ASYNC_CHANCE.p().call();
    settings.method_generator_chance = CLASS_MEMBER_GENERATOR_CHANCE.p().call();
    settings.method_max_params = CLASS_MEMBER_METHOD_MAX_PARAMS.p().as_int();
    settings.method_max_statements = CLASS_MEMBER_METHOD_MAX_STATEMENTS.p().as_int();
    settings.method_this_store_chance = CLASS_MEMBER_THIS_STORE_CHANCE.p().call();
    settings.super_call_chance = CLASS_MEMBER_SUPER_CALL_CHANCE.p().call();
    rt::object!(ClassMemberPlan, plan = plan_class_members(ctx, cg, settings.p()));
    // A private name that the class declares already gets a public name: a
    // second declaration is an early error.
    for m in rt::each(plan.members.begin_mut().__i, plan.members.end_mut().__i) {
        if !matches!(m.key_kind, KeyKind::Private) {
            continue;
        }
        let taken = algorithm::any_of(
            ctx.syntax.private_names.begin_mut(),
            ctx.syntax.private_names.end_mut(),
            move |p: Ptr<PrivateName>| !p.outer && eq(p.name, m.name),
        );
        if taken {
            plan.private_names.erase_wrap_iter_ptr___wrap_iter_2::<21>(
                __wrap_iter::from_ptr(remove_if_private_name(
                    plan.private_names.begin_mut(),
                    plan.private_names.end_mut(),
                    move |p: Ptr<PrivateName>| eq(p.name, m.name),
                )),
                __wrap_iter::from_ptr(plan.private_names.end_mut()),
            );
            m.m().key_kind = KeyKind::Name;
            m.m().name = if matches!(m.kind, ClassMemberPlanKind::Method) {
                random_member_method_name(ctx.rng())
            } else {
                random_member_property_name(ctx.rng())
            };
        }
    }
    rt::object!(private_names = ScopedPrivateNames::construct(ctx, plan.private_names.p()));
    let before = ctx.member_out.size();
    build_class_members(ctx, cg, settings.p(), plan, ctx.member_out);
    ctx.member_out.size() > before
}

/// A property, method, accessor, spread or `__proto__` entry for an existing
/// object literal.
pub unsafe fn gen_literal_member(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    if ctx.member_owner.is_null()
        || !ctx.member_owner.is::<{ ObjectExpression::KIND as u8 }>()
        || ctx.member_out.is_null()
    {
        return false;
    }
    let r = ctx.rng();
    let t = ctx.tree();
    let object = (*ctx.member_owner).cast_mut::<ObjectExpression>();
    let mut has_proto = false;
    let begin = object.properties.begin();
    let end = object.properties.end();
    while !eq_wrap_iter(begin, end) {
        let node = *begin.deref();
        let property = node.as_::<Property, { Property::KIND as u8 }>();
        if !property.is_null()
            && !property.computed
            && matches!(property.property_kind, PropertyKind::Init)
            && !property.method
            && !property.shorthand
            && eq(key_name(t, property.key, false), string_view::of(c"__proto__"))
        {
            has_proto = true;
        }
        begin.inc();
    }
    let member: Ptr<Node> = match {
        r.weighted(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                LITERAL_MEMBER_PROPERTY_WEIGHT.p().call(),
                LITERAL_MEMBER_METHOD_WEIGHT.p().call(),
                LITERAL_MEMBER_COMPUTED_WEIGHT.p().call(),
                LITERAL_MEMBER_SPREAD_WEIGHT.p().call(),
                if has_proto { 0.0 } else { LITERAL_MEMBER_PROTO_WEIGHT.p().call() },
            ])))
            .0,
        ))
    } {
        0 => {
            let mut computed = false;
            let key = literal_key(t, cg.property_name(), computed.p());
            if !computed && eq(key_name(t, key, false), string_view::of(c"__proto__")) {
                // a second __proto__ entry is an early error
                return false;
            }
            prop_expression(t, key, cg.value(js_type::UNKNOWN, 1), computed).cast()
        }
        1 => {
            let mut settings = LiteralMemberSettings::new();
            settings.depth = 1;
            settings.getter_chance = LITERAL_MEMBER_GETTER_CHANCE.p().call();
            settings.max_extra_statements = LITERAL_MEMBER_MAX_EXTRA_STATEMENTS.p().as_int();
            literal_method(ctx, cg, random_member_property_name(r), settings.p())
        }
        2 => {
            let key = cg.variable(js_type::UNKNOWN);
            if key.is_null() {
                return false;
            }
            prop_expression(t, key.cast(), cg.value(js_type::UNKNOWN, 1), true).cast()
        }
        3 => {
            let source = cg.variable(js_type::OBJECT);
            if source.is_null() {
                return false;
            }
            spread(t, source.cast()).base.base.p()
        }
        _ => literal_prototype(ctx, cg, 1),
    };
    ctx.member_out.push_back_copy(member);
    true
}
