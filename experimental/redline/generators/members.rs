// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/members.cc, experimental/redline/generators/members.h

use crate::experimental::redline::copies::lib::algorithm::{any_of_private_name, none_of_known_key, remove_if_private_name};
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    assign, binary, chain, class_field_expression, class_method_expression, function, id, index, member, null, num,
    private_id, private_member, prop, prop_expression, return_, spread, str_, this_, try_, update,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, KnownKey, PrivateName};
use crate::experimental::redline::core_::known_keys::{
    add_class_keys, add_instance_keys, add_known_key, add_object_literal_keys, key_name,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, ClassBody, ClassData, ClassDeclaration, ClassExpression, Expression, FunctionExpression,
    Identifier, MemberExpression, MethodKind, NewExpression, Node, ObjectExpression, Property, PropertyKind, Statement,
    Super, UpdateOp, VariableDeclaration, VariableDeclarator, as_class_data_mut,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::GenContext;
use crate::imports::strtod;
use crate::lib::algorithm::{all_of_str_wrap_iter_2, any_of_class_member_plan_member, none_of};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, size_array_3};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{add_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;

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
    pub unsafe fn new() -> Self {
        Self {
            members: vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::new(),
            private_names: vector::<PrivateName, allocator<PrivateName>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<PrivateName, allocator<PrivateName>>::destroy(&raw mut (*this).private_names);
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::destroy(&raw mut (*this).members);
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
    unsafe fn destroy(this: *mut ClassMemberPlan) { ClassMemberPlan::destroy(this) }
}

/// Adds the private names of a class to ctx.syntax.private_names while the
/// class body is generated, and restores the previous list at the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrivateNames {
    pub ctx: *mut GenContext,
    pub saved: vector<PrivateName, allocator<PrivateName>>,
    pub restored: bool,
}

impl rt::Destroy for ScopedPrivateNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrivateNames) { ScopedPrivateNames::destroy(this) }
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

pub unsafe fn pick_name<const N: usize>(r: *mut Random, names: *const [string_view; N]) -> string_view {
    *(names as *const string_view).add(Random::index(r, N))
}

/// True for a canonical array index such as "42": a numeric literal key.
pub unsafe fn is_index_name(name: string_view) -> bool {
    if name.empty() || name.size() > 9 || (name.size() > 1 && *name.index(0) as u8 == b'0') {
        return false;
    }
    all_of_str_wrap_iter_2(name.begin(), name.end(), |c: i8| c >= b'0' as i8 && c <= b'9' as i8)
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
pub unsafe fn random_member_property_name(r: *mut Random) -> string_view { pick_name::<8>(r, PROPERTY_NAMES.p()) }

/// A method name: m, n, o, "?", "67", valueOf or toString.
pub unsafe fn random_member_method_name(r: *mut Random) -> string_view { pick_name::<7>(r, METHOD_NAMES.p()) }

/// The name of a private field or accessor, without the '#': a-f.
pub unsafe fn random_private_field_name(r: *mut Random) -> string_view { pick_name::<6>(r, PRIVATE_FIELD_NAMES.p()) }

/// The name of a private method, without the '#': m, n, o or p.
pub unsafe fn random_private_method_name(r: *mut Random) -> string_view { pick_name::<4>(r, PRIVATE_METHOD_NAMES.p()) }

/// The key node for the member name `name`: an identifier, a numeric literal
/// or a string literal.
pub unsafe fn member_key(t: *mut Tree, name: string_view) -> *mut Expression {
    if is_identifier_name(name) {
        return id(t, name) as *mut Expression;
    }
    if is_index_name(name) {
        return num(
            t,
            strtod(
                string::c_str(&rt::scoped(string::with_t(name, rt::zeroed!(allocator<i8>))).0),
                std::ptr::null_mut::<*mut i8>(),
            ),
        ) as *mut Expression;
    }
    str_(t, name) as *mut Expression
}

// --- class bodies ------------------------------------------------------------
//
// Fuzzilli makes class members with 22 generators that run inside a class
// definition (CodeGen/CodeGenerators.swift:1080-1594). class_decl draws the
// same kinds here: fields, methods, getters and setters, each one static or
// not, with a plain, private or computed key.

pub static CLASS_MEMBER_FIELD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_field_weight() {
    Tunable::construct(
        CLASS_MEMBER_FIELD_WEIGHT.p(),
        string_view::of(c"generators.ClassDecl.field_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a field among the members"),
    );
}

pub static CLASS_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_weight() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_WEIGHT.p(),
        string_view::of(c"generators.ClassDecl.method_weight"),
        3.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a method among the members"),
    );
}

pub static CLASS_MEMBER_GETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_getter_weight() {
    Tunable::construct(
        CLASS_MEMBER_GETTER_WEIGHT.p(),
        string_view::of(c"generators.ClassDecl.getter_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a getter among the members"),
    );
}

pub static CLASS_MEMBER_SETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_weight() {
    Tunable::construct(
        CLASS_MEMBER_SETTER_WEIGHT.p(),
        string_view::of(c"generators.ClassDecl.setter_weight"),
        0.3,
        0.0,
        1e02,
        string_view::of(c"relative weight of a setter without a getter among the members"),
    );
}

pub static CLASS_MEMBER_ACCESSOR_PAIR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_pair_chance() {
    Tunable::construct(
        CLASS_MEMBER_ACCESSOR_PAIR_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.accessor_pair_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a getter gets a setter with the same key"),
    );
}

pub static CLASS_MEMBER_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_chance() {
    Tunable::construct(
        CLASS_MEMBER_PRIVATE_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.private_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that a member has a private name (#x)"),
    );
}

pub static CLASS_MEMBER_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_chance() {
    Tunable::construct(
        CLASS_MEMBER_COMPUTED_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.computed_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a member without a private name has a computed key ([k])"),
    );
}

pub static CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_variable_chance() {
    Tunable::construct(
        CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.computed_variable_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a computed key is a visible variable, not a symbol or a literal"),
    );
}

pub static CLASS_MEMBER_FIELD_INIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_field_init_chance() {
    Tunable::construct(
        CLASS_MEMBER_FIELD_INIT_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.field_init_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability that a field has an initializer"),
    );
}

pub static CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_max_statements() {
    Tunable::construct(
        CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ClassDecl.accessor_max_statements"),
        2.0,
        0.0,
        64.0,
        string_view::of(c"most statements in a getter or setter body before its return or store"),
    );
}

pub static CLASS_MEMBER_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_store_chance() {
    Tunable::construct(
        CLASS_MEMBER_SETTER_STORE_CHANCE.p(),
        string_view::of(c"generators.ClassDecl.setter_store_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a setter stores its argument to a property of this"),
    );
}

pub static CLASS_MEMBER_PRIVATE_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_use_chance() {
    Tunable::construct(CLASS_MEMBER_PRIVATE_USE_CHANCE.p(), string_view::of(c"generators.ClassDecl.private_use_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a getter returns, or a method or setter stores to, a private field of this when the class has one"));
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
pub unsafe fn computed_key(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if !(*ctx).cannot_throw && Random::chance(r, Tunable::call(CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE.p())) {
        let id = CodeGen::variable(cg, JsType::Unknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::coin(r) {
        return member(
            t,
            ast_builder::id(t, string_view::of(c"Symbol")) as *mut Expression,
            pick_name::<13>(r, WELL_KNOWN_SYMBOLS.p()),
        ) as *mut Expression;
    }
    CodeGen::key(cg)
}

/// A private name of the pool that `taken` does not hold yet, or "".
pub unsafe fn free_private_name<const N: usize>(
    r: *mut Random,
    names: *const [string_view; N],
    taken: *const vector<PrivateName, allocator<PrivateName>>,
) -> string_view {
    let start = Random::index(r, N);
    for i in 0..N {
        let name = *(names as *const string_view).add(start.wrapping_add(i) % N);
        if none_of(
            vector::<PrivateName, allocator<PrivateName>>::begin(taken),
            vector::<PrivateName, allocator<PrivateName>>::end(taken),
            move |p: *const PrivateName| eq((*p).name, name),
        ) {
            return name;
        }
    }
    string_view::new()
}

/// The context of a method, getter or setter body of the class.
pub unsafe fn member_body_context(
    ret: *mut GenContext,
    ctx: *const GenContext,
    is_static: bool,
    has_super_class: bool,
    is_async: bool,
    is_generator: bool,
) {
    GenContext::nested(ret, ctx, true, false, is_async, is_generator);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = has_super_class;
    (*ret).syntax.static_member = is_static;
    (*ret).syntax.class_this = true;
    core::mem::forget(_nested);
}

/// The context of a field initializer: strict code with `this`, without
/// `arguments`.
pub unsafe fn field_init_context(ret: *mut GenContext, ctx: *const GenContext, is_static: bool, has_super_class: bool) {
    GenContext::nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = has_super_class;
    (*ret).syntax.static_member = is_static;
    (*ret).syntax.class_this = true;
    core::mem::forget(_nested);
}

/// A private field of the class with the given staticness, or nullptr. Only
/// fields: an accessor that reads or writes another accessor could call
/// itself through it.
pub unsafe fn own_private_field(r: *mut Random, plan: *const ClassMemberPlan, is_static: bool) -> *const PrivateName {
    rt::scoped!(
        vector<*const PrivateName, allocator<*const PrivateName>>,
        candidates = vector::<*const PrivateName, allocator<*const PrivateName>>::new()
    );
    for p in rt::each(
        vector::<PrivateName, allocator<PrivateName>>::begin(&raw const (*plan).private_names).__i,
        vector::<PrivateName, allocator<PrivateName>>::end(&raw const (*plan).private_names).__i,
    ) {
        let field = any_of_class_member_plan_member(
            vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::begin(&raw const (*plan).members),
            vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::end(&raw const (*plan).members),
            move |m: *const ClassMemberPlanMember| {
                matches!((*m).key_kind, KeyKind::Private)
                    && eq((*m).name, (*p).name)
                    && matches!((*m).kind, ClassMemberPlanKind::Field)
            },
        );
        if field && (*p).is_static == is_static {
            vector::<*const PrivateName, allocator<*const PrivateName>>::push_back_move(&raw mut candidates, p);
        }
    }
    if vector::<*const PrivateName, allocator<*const PrivateName>>::empty(&raw const candidates) {
        std::ptr::null::<PrivateName>()
    } else {
        *Random::pick_mut::<*const PrivateName>(r, &raw mut candidates)
    }
}

/// `this.<name> = value` for a method or a setter. The name is never the key
/// of an accessor of the class, so that a setter cannot call itself.
pub unsafe fn this_store(
    ctx: *mut GenContext,
    inner: *mut CodeGen,
    plan: *const ClassMemberPlan,
    is_static: bool,
    value: *mut Expression,
) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::chance(r, Tunable::call(CLASS_MEMBER_PRIVATE_USE_CHANCE.p())) {
        let p = own_private_field(r, plan, is_static);
        if !p.is_null() {
            return CodeGen::stmt(
                inner,
                assign(
                    t,
                    private_member(t, this_(t) as *mut Expression, (*p).name) as *mut Expression,
                    value,
                    AssignOp::Assign,
                ) as *mut Expression,
            );
        }
    }
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for name in rt::values_in(PROPERTY_NAMES.p()) {
        let accessor = any_of_class_member_plan_member(
            vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::begin(&raw const (*plan).members),
            vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::end(&raw const (*plan).members),
            {
                let name = &raw const name;
                move |m: *const ClassMemberPlanMember| {
                    matches!((*m).key_kind, KeyKind::Name)
                        && eq((*m).name, *name)
                        && matches!((*m).kind, ClassMemberPlanKind::Getter | ClassMemberPlanKind::Setter)
                }
            },
        );
        if !accessor {
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut names, name);
        }
    }
    if vector::<string_view, allocator<string_view>>::empty(&raw const names) {
        return std::ptr::null_mut::<Statement>();
    }
    CodeGen::stmt(
        inner,
        assign(
            t,
            CodeGen::property_with_name(
                inner,
                this_(t) as *mut Expression,
                *Random::pick_mut::<string_view>(r, &raw mut names),
            ),
            value,
            AssignOp::Assign,
        ) as *mut Expression,
    )
}

pub unsafe fn build_member(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
    plan: *const ClassMemberPlan,
    m: *const ClassMemberPlanMember,
) -> *mut Node {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut computed = false;
    let key: *mut Expression;
    match (*m).key_kind {
        KeyKind::Name => {
            key = member_key(t, (*m).name);
        }
        KeyKind::Private => {
            key = private_id(t, (*m).name) as *mut Expression;
        }
        KeyKind::Computed => {
            key = computed_key(ctx, cg);
            computed = true;
        }
    }
    match (*m).kind {
        ClassMemberPlanKind::Field => {
            rt::object!(GenContext, nested = field_init_context(ctx, (*m).is_static, (*settings).has_super_class));
            let mut inner = CodeGen::new(nested);
            let value: *mut Expression = if Random::chance(r, Tunable::call(CLASS_MEMBER_FIELD_INIT_CHANCE.p())) {
                CodeGen::value(&raw mut inner, JsType::Unknown, 1)
            } else {
                std::ptr::null_mut::<Expression>()
            };
            let field = class_field_expression(t, key, value, (*m).is_static);
            (*field).computed = computed;
            field as *mut Node
        }
        ClassMemberPlanKind::Method => {
            rt::object!(
                GenContext,
                nested = member_body_context(
                    ctx,
                    (*m).is_static,
                    (*settings).has_super_class,
                    Random::chance(r, (*settings).method_async_chance),
                    Random::chance(r, (*settings).method_generator_chance)
                )
            );
            let np = Random::range(r, 0, (*settings).method_max_params as isize) as i32;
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
                    1i32.wrapping_add(Random::small_count(r, (*settings).method_max_statements.wrapping_sub(1), 0.5))
                )
            );
            if Random::chance(r, (*settings).method_this_store_chance) {
                let s = this_store(
                    ctx,
                    &raw mut inner,
                    plan,
                    (*m).is_static,
                    CodeGen::value(&raw mut inner, JsType::Unknown, 1),
                );
                if !s.is_null() {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(body, s);
                }
            }
            if (*settings).has_super_class && Random::chance(r, (*settings).super_call_chance) {
                super_method_call(nested, &raw mut inner, body);
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                return_(
                    t,
                    if Random::coin(r) {
                        this_(t) as *mut Expression
                    } else {
                        CodeGen::value(&raw mut inner, JsType::Unknown, 1)
                    },
                ) as *mut Statement,
            );
            let fn_ = function(
                t,
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                (*nested).syntax.in_async,
                (*nested).syntax.in_generator,
            );
            vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                &raw mut (*fn_).base_function_data.params,
                params,
            );
            let method = class_method_expression(t, key, fn_, MethodKind::Method, (*m).is_static);
            (*method).computed = computed;
            method as *mut Node
        }
        ClassMemberPlanKind::Getter => {
            rt::object!(
                GenContext,
                nested = member_body_context(ctx, (*m).is_static, (*settings).has_super_class, false, false)
            );
            let mut inner = CodeGen::new(nested);
            rt::object!(
                vector<*mut Statement, allocator<*mut Statement>>,
                body = CodeGen::body(
                    &raw mut inner,
                    nested,
                    Random::small_count(r, Tunable::as_int(CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p()), 0.5)
                )
            );
            let mut result: *mut Expression = std::ptr::null_mut::<Expression>();
            if Random::chance(r, Tunable::call(CLASS_MEMBER_PRIVATE_USE_CHANCE.p())) {
                let p = own_private_field(r, plan, (*m).is_static);
                if !p.is_null() {
                    result = private_member(t, this_(t) as *mut Expression, (*p).name) as *mut Expression;
                }
            }
            if result.is_null() {
                result = CodeGen::value(&raw mut inner, JsType::Unknown, 1);
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                return_(t, result) as *mut Statement,
            );
            let getter = class_method_expression(
                t,
                key,
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                    false,
                    false,
                ),
                MethodKind::Get,
                (*m).is_static,
            );
            (*getter).computed = computed;
            getter as *mut Node
        }
        ClassMemberPlanKind::Setter => {
            let param = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
            rt::object!(
                GenContext,
                nested = member_body_context(ctx, (*m).is_static, (*settings).has_super_class, false, false)
            );
            GenContext::declare(nested, param, JsType::Unknown, false);
            let mut inner = CodeGen::new(nested);
            rt::object!(
                vector<*mut Statement, allocator<*mut Statement>>,
                body = CodeGen::body(
                    &raw mut inner,
                    nested,
                    Random::small_count(r, Tunable::as_int(CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p()), 0.5)
                )
            );
            if Random::chance(r, Tunable::call(CLASS_MEMBER_SETTER_STORE_CHANCE.p())) {
                let s = this_store(ctx, &raw mut inner, plan, (*m).is_static, id(t, param) as *mut Expression);
                if !s.is_null() {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(body, s);
                }
            }
            let setter = class_method_expression(
                t,
                key,
                function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[param]),
                    ))
                    .0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                    false,
                    false,
                ),
                MethodKind::Set,
                (*m).is_static,
            );
            (*setter).computed = computed;
            setter as *mut Node
        }
    }
}

pub unsafe fn plan_class_members(
    ret: *mut ClassMemberPlan,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
) {
    let r = GenContext::rng(ctx);
    *ret = ClassMemberPlan::new();
    let _plan = rt::guard(ret);
    rt::scoped!(vector<f64, allocator<f64>>, weights = vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[Tunable::call(CLASS_MEMBER_FIELD_WEIGHT.p()), Tunable::call(CLASS_MEMBER_METHOD_WEIGHT.p()), Tunable::call(CLASS_MEMBER_GETTER_WEIGHT.p()), Tunable::call(CLASS_MEMBER_SETTER_WEIGHT.p())])));
    let mut i: i32 = 0;
    while i < (*settings).count {
        let mut m = ClassMemberPlanMember::new();
        match Random::weighted(r, &raw const weights) {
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
        m.is_static = Random::chance(r, (*settings).static_chance);
        let pair = matches!(m.kind, ClassMemberPlanKind::Getter)
            && Random::chance(r, Tunable::call(CLASS_MEMBER_ACCESSOR_PAIR_CHANCE.p()));
        if Random::chance(r, Tunable::call(CLASS_MEMBER_PRIVATE_CHANCE.p())) {
            let name: string_view = if matches!(m.kind, ClassMemberPlanKind::Method) {
                free_private_name::<4>(r, PRIVATE_METHOD_NAMES.p(), &raw const (*ret).private_names)
            } else {
                free_private_name::<6>(r, PRIVATE_FIELD_NAMES.p(), &raw const (*ret).private_names)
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
                vector::<PrivateName, allocator<PrivateName>>::push_back_copy_6(
                    &raw mut (*ret).private_names,
                    &raw const p,
                );
            }
        }
        if !matches!(m.key_kind, KeyKind::Private) {
            if Random::chance(r, Tunable::call(CLASS_MEMBER_COMPUTED_CHANCE.p())) {
                m.key_kind = KeyKind::Computed;
            } else {
                m.name = if matches!(m.kind, ClassMemberPlanKind::Method) {
                    random_member_method_name(r)
                } else {
                    random_member_property_name(r)
                };
            }
        }
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::push_back_copy_6(
            &raw mut (*ret).members,
            &raw const m,
        );
        if pair && !matches!(m.key_kind, KeyKind::Computed) {
            let mut setter = m;
            setter.kind = ClassMemberPlanKind::Setter;
            vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::push_back_copy_6(
                &raw mut (*ret).members,
                &raw const setter,
            );
        }
        i += 1;
    }
    core::mem::forget(_plan);
}

/// Appends the members of `plan` to `members`. ctx.syntax.private_names must
/// contain the private names of the plan.
pub unsafe fn build_class_members(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
    plan: *const ClassMemberPlan,
    members: *mut vector<*mut Node, allocator<*mut Node>>,
) {
    for m in rt::each(
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::begin(&raw const (*plan).members).__i,
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::end(&raw const (*plan).members).__i,
    ) {
        let member = build_member(ctx, cg, settings, plan, m);
        if !member.is_null() {
            vector::<*mut Node, allocator<*mut Node>>::push_back_copy(members, member);
        }
    }
}

impl ScopedPrivateNames {
    pub unsafe fn construct(
        this: *mut Self,
        ctx: *mut GenContext,
        names: *const vector<PrivateName, allocator<PrivateName>>,
    ) {
        (*this).ctx = ctx;
        (*this).saved = vector::<PrivateName, allocator<PrivateName>>::new_copy_vector_3::<21>(
            &raw const (*ctx).syntax.private_names,
        );
        (*this).restored = false;
        rt::scoped!(vector<PrivateName, allocator<PrivateName>>, all = vector::<PrivateName, allocator<PrivateName>>::new_copy_vector_3::<21>(names));
        for p in rt::each(
            vector::<PrivateName, allocator<PrivateName>>::begin_mut(&raw mut (*this).saved).__i,
            vector::<PrivateName, allocator<PrivateName>>::end_mut(&raw mut (*this).saved).__i,
        ) {
            if none_of(
                vector::<PrivateName, allocator<PrivateName>>::begin(names),
                vector::<PrivateName, allocator<PrivateName>>::end(names),
                move |own: *const PrivateName| eq((*own).name, (*p).name),
            ) {
                let mut outer = *p;
                outer.outer = true;
                vector::<PrivateName, allocator<PrivateName>>::push_back_copy_6(&raw mut all, &raw const outer);
            }
        }
        vector::<PrivateName, allocator<PrivateName>>::assign_move(
            &raw mut (*(*this).ctx).syntax.private_names,
            &raw mut all,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::restore(this);
        vector::<PrivateName, allocator<PrivateName>>::destroy(&raw mut (*this).saved);
    }

    /// Restores the previous list before the end of the scope.
    pub unsafe fn restore(this: *mut Self) {
        if !(*this).restored {
            vector::<PrivateName, allocator<PrivateName>>::assign_move(
                &raw mut (*(*this).ctx).syntax.private_names,
                &raw mut (*this).saved,
            );
            (*this).restored = true;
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
    Tunable::construct(
        LITERAL_SETTER_CHANCE.p(),
        string_view::of(c"codegen.object.setter_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is a setter"),
    );
}

pub static LITERAL_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_computed_chance() {
    Tunable::construct(LITERAL_COMPUTED_CHANCE.p(), string_view::of(c"codegen.object.computed_method_chance"), 0.25, 0.0, 1.0, string_view::of(c"probability that an object-literal method or accessor has a computed key (a symbol, a variable or a literal)"));
}

pub static LITERAL_METHOD_POOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_pool_chance() {
    Tunable::construct(
        LITERAL_METHOD_POOL_CHANCE.p(),
        string_view::of(c"codegen.object.method_pool_name_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method takes its name from the method name pool"),
    );
}

pub static LITERAL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_max_params() {
    Tunable::construct(
        LITERAL_METHOD_MAX_PARAMS.p(),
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
    Tunable::construct(
        LITERAL_METHOD_ASYNC_CHANCE.p(),
        string_view::of(c"codegen.object.method_async_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is async only"),
    );
}

pub static LITERAL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_generator_chance() {
    Tunable::construct(
        LITERAL_METHOD_GENERATOR_CHANCE.p(),
        string_view::of(c"codegen.object.method_generator_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is a generator only"),
    );
}

pub static LITERAL_METHOD_ASYNC_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_async_generator_chance() {
    Tunable::construct(
        LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p(),
        string_view::of(c"codegen.object.method_async_generator_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal method is an async generator"),
    );
}

pub static LITERAL_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_setter_store_chance() {
    Tunable::construct(
        LITERAL_SETTER_STORE_CHANCE.p(),
        string_view::of(c"codegen.object.setter_store_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that an object-literal setter stores its argument to a backing property of this"),
    );
}

pub static LITERAL_PROTO_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_proto_null_chance() {
    Tunable::construct(
        LITERAL_PROTO_NULL_CHANCE.p(),
        string_view::of(c"codegen.object.proto_null_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a __proto__ entry is null"),
    );
}

pub static PROTOTYPE_TYPES: rt::Const<[JsType; 10]> = rt::Const::new([
    JsType::Object,
    JsType::Array,
    JsType::Function,
    JsType::Class,
    JsType::Map,
    JsType::Set,
    JsType::RegExp,
    JsType::Date,
    JsType::Error,
    JsType::Promise,
]);

/// The key node of an object literal property named `name`: a plain key, or
/// a computed well-known symbol for "Symbol.x".
pub unsafe fn literal_key(t: *mut Tree, name: string_view, computed: *mut bool) -> *mut Expression {
    *computed = false;
    if name.starts_with_str_2(c"Symbol.".as_ptr()) {
        *computed = true;
        return member(t, id(t, string_view::of(c"Symbol")) as *mut Expression, name.substr_i8(7, usize::MAX))
            as *mut Expression;
    }
    member_key(t, name)
}

/// A method, getter or setter of an object literal. Its key is `name` or a
/// computed key. A method has parameters and can be async, a generator or
/// both. A setter stores its argument.
pub unsafe fn literal_method(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut name: string_view,
    settings: *const LiteralMemberSettings,
) -> *mut Node {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut kind = METHOD;
    if Random::chance(r, (*settings).getter_chance) {
        kind = GETTER;
    } else if Random::chance(r, Tunable::call(LITERAL_SETTER_CHANCE.p())) {
        kind = SETTER;
    }
    if kind == METHOD && Random::chance(r, Tunable::call(LITERAL_METHOD_POOL_CHANCE.p())) {
        name = random_member_method_name(r);
    }
    let mut computed = false;
    let key: *mut Expression;
    if Random::chance(r, Tunable::call(LITERAL_COMPUTED_CHANCE.p())) {
        key = computed_key(ctx, cg);
        computed = true;
    } else {
        key = literal_key(t, name, &raw mut computed);
    }
    let mut is_async = false;
    let mut is_generator = false;
    if kind == METHOD {
        match {
            Random::weighted(
                r,
                &rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[
                    Tunable::call(LITERAL_METHOD_ASYNC_CHANCE.p()),
                    Tunable::call(LITERAL_METHOD_GENERATOR_CHANCE.p()),
                    Tunable::call(LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p()),
                    1.0 - Tunable::call(LITERAL_METHOD_ASYNC_CHANCE.p())
                        - Tunable::call(LITERAL_METHOD_GENERATOR_CHANCE.p())
                        - Tunable::call(LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p()),
                ])))
                .0,
            )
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
    rt::object!(nested = GenContext::nested(ctx, true, false, is_async, is_generator));
    (*nested).syntax.in_method = true;
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    let mut param = string_view::new();
    if kind == METHOD {
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            CodeGen::parameters(
                t_2.p(),
                cg,
                nested,
                Random::range(r, 0, Tunable::as_int(LITERAL_METHOD_MAX_PARAMS.p()) as isize) as i32,
                string_view::of(c"a"),
                std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                std::ptr::null_mut::<vector<JsType, allocator<JsType>>>(),
            );
            vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut params, t_2.live());
        }
    } else if kind == SETTER {
        param = Builder::fresh_name((*ctx).builder, string_view::of(c"v"));
        GenContext::declare(nested, param, JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            (if kind == SETTER { 0i32 } else { 1i32 }).wrapping_add(Random::small_count(
                r,
                (*settings).max_extra_statements,
                0.5
            ))
        )
    );
    if kind == SETTER {
        // A backing property that no accessor of the pools has: the setter
        // cannot call itself.
        if Random::chance(r, Tunable::call(LITERAL_SETTER_STORE_CHANCE.p())) {
            let mut backing = rt::room!(string);
            add_str(
                &raw mut backing,
                c"_".as_ptr(),
                &mut rt::scoped(string::with_t(
                    if is_identifier_name(name) { name } else { string_view::of(c"p") },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            let _backing = rt::guard(&raw mut backing);
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                CodeGen::stmt(
                    &raw mut inner,
                    assign(
                        t,
                        member(
                            t,
                            this_(t) as *mut Expression,
                            Tree::intern(t, string::to_string_view(&raw const backing)),
                        ) as *mut Expression,
                        id(t, param) as *mut Expression,
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
    } else {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            body,
            return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, (*settings).depth.wrapping_add(1)))
                as *mut Statement,
        );
    }
    let fn_: *mut FunctionExpression = {
        let mut t_2 = rt::room!([string_view; 1]);
        function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(if kind == SETTER {
                t_2 = [param];
                vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of(&raw const t_2),
                )
            } else {
                vector::<string_view, allocator<string_view>>::new()
            })
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            is_async,
            is_generator,
        )
    };
    if kind == METHOD {
        vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
            &raw mut (*fn_).base_function_data.params,
            &raw mut params,
        );
    }
    let property = prop_expression(t, key, fn_ as *mut Expression, computed);
    if kind == METHOD {
        (*property).method = true;
    } else {
        (*property).property_kind = if kind == GETTER { PropertyKind::Get } else { PropertyKind::Set };
    }
    property as *mut Node
}

pub type LiteralMethodEnum = u32;
pub const METHOD: LiteralMethodEnum = 0;
pub const GETTER: LiteralMethodEnum = 1;
pub const SETTER: LiteralMethodEnum = 2;

/// `__proto__: v` with an object (or null) as v.
pub unsafe fn literal_prototype(ctx: *mut GenContext, cg: *mut CodeGen, depth: i32) -> *mut Node {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut value: *mut Expression;
    if Random::chance(r, Tunable::call(LITERAL_PROTO_NULL_CHANCE.p())) {
        value = null(t) as *mut Expression;
    } else {
        value = CodeGen::variable(
            cg,
            *(PROTOTYPE_TYPES.p() as *const JsType)
                .add(Random::index(r, size_array_3::<JsType, 10>(PROTOTYPE_TYPES.p()))),
        ) as *mut Expression;
        if value.is_null() {
            value = CodeGen::variable(cg, JsType::Object) as *mut Expression;
        }
        if value.is_null() {
            value = CodeGen::object_literal(cg, depth.wrapping_add(1));
        }
    }
    prop(t, string_view::of(c"__proto__"), value) as *mut Node
}

// --- known keys --------------------------------------------------------------

/// The variable name of `expression`, or "".
pub unsafe fn variable_name(expression: *const Expression) -> string_view {
    let id: *const Identifier = if !expression.is_null() {
        Node::as_::<Identifier, { Identifier::KIND as u8 }>(expression as *const Node)
    } else {
        std::ptr::null::<Identifier>()
    };
    if !id.is_null() { (*id).name } else { string_view::new() }
}

pub unsafe fn record_keys(ctx: *mut GenContext, name: string_view, keys: *const vector<KnownKey, allocator<KnownKey>>) {
    if vector::<KnownKey, allocator<KnownKey>>::empty(keys) {
        return;
    }
    let recorded = &raw mut (*Builder::record_info((*ctx).builder, name)).keys;
    for key in rt::each(
        vector::<KnownKey, allocator<KnownKey>>::begin(keys).__i,
        vector::<KnownKey, allocator<KnownKey>>::end(keys).__i,
    ) {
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
pub unsafe fn record_declared_keys(ctx: *mut GenContext, name: string_view, init: *const Expression) {
    if init.is_null() {
        return;
    }
    let t = GenContext::tree(ctx);
    rt::scoped!(vector<KnownKey, allocator<KnownKey>>, keys = vector::<KnownKey, allocator<KnownKey>>::new());
    let object = Node::as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>(init as *const Node);
    if !object.is_null() {
        add_object_literal_keys(t, object, &raw mut keys);
    } else {
        let cls = Node::as_::<ClassExpression, { ClassExpression::KIND as u8 }>(init as *const Node);
        if !cls.is_null() {
            add_class_keys(t, (*cls).base_class_data.body, &raw mut keys);
        } else {
            let construct = Node::as_::<NewExpression, { NewExpression::KIND as u8 }>(init as *const Node);
            if !construct.is_null() {
                let callee = variable_name((*construct).callee);
                if !callee.empty() {
                    let info = Builder::info_of((*ctx).builder, callee);
                    if !info.is_null() {
                        add_instance_keys(&raw const (*info).keys, &raw mut keys);
                    }
                }
            }
        }
    }
    record_keys(ctx, name, &raw const keys);
}

/// Records the keys of the class that `statement` declares. The statement is
/// a class declaration, or a const bound to a class expression. The keys that
/// the class inherits from a known superclass are recorded too.
pub unsafe fn record_class_keys(ctx: *mut GenContext, name: string_view, statement: *const Statement) {
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let declaration = Node::as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(statement as *const Node);
    if !declaration.is_null() {
        cls = if declaration.is_null() {
            std::ptr::null::<ClassData>()
        } else {
            &raw const (*declaration).base_class_data
        };
    } else {
        let variable = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(statement as *const Node);
        if !variable.is_null() {
            if vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::size(
                &raw const (*variable).declarations,
            ) == 1
                && !(**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index(
                    &raw const (*variable).declarations,
                    0,
                ))
                .init
                .is_null()
            {
                let p_ = Node::as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>(
                    (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index(
                        &raw const (*variable).declarations,
                        0,
                    ))
                    .init as *mut Node,
                );
                cls = if p_.is_null() {
                    std::ptr::null_mut::<ClassData>()
                } else {
                    rt::base_after::<Expression, _, _>(p_)
                };
            }
        }
    }
    if cls.is_null() {
        return;
    }
    rt::scoped!(vector<KnownKey, allocator<KnownKey>>, keys = vector::<KnownKey, allocator<KnownKey>>::new());
    add_class_keys(GenContext::tree(ctx), (*cls).body, &raw mut keys);
    // The members of a known superclass, unless the class replaces them.
    let super_name = variable_name((*cls).super_class);
    if !super_name.empty() {
        let info = Builder::info_of((*ctx).builder, super_name);
        if !info.is_null() {
            for key in rt::each(
                vector::<KnownKey, allocator<KnownKey>>::begin(&raw const (*info).keys).__i,
                vector::<KnownKey, allocator<KnownKey>>::end(&raw const (*info).keys).__i,
            ) {
                if none_of_known_key(
                    vector::<KnownKey, allocator<KnownKey>>::begin_mut(&raw mut keys),
                    vector::<KnownKey, allocator<KnownKey>>::end_mut(&raw mut keys),
                    move |own: *const KnownKey| {
                        eq((*own).name, (*key).name) && (*own).on_instance == (*key).on_instance
                    },
                ) {
                    vector::<KnownKey, allocator<KnownKey>>::push_back_copy_6(&raw mut keys, key);
                }
            }
        }
    }
    record_keys(ctx, name, &raw const keys);
}

/// Records the key and the value type of the store `target = value` when
/// `target` is `x.p` or `x["p"]` on a variable `x`.
pub unsafe fn record_store(ctx: *mut GenContext, target: *const Expression, value: *const Expression) {
    let member = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>(target as *const Node);
    if member.is_null() {
        return;
    }
    let object = variable_name((*member).object);
    let key = key_name(GenContext::tree(ctx), (*member).property, (*member).computed);
    if object.empty() || key.empty() {
        return;
    }
    record_keys(
        ctx,
        object,
        &rt::scoped(vector::<KnownKey, allocator<KnownKey>>::from_initializer_list_known_key(initializer_list::of(&[
            KnownKey { name: key, type_: Builder::guess_type(value), arity: -1, on_instance: false },
        ])))
        .0,
    );
}

/// A random own key of the value of the variable that `object` names, or
/// nothing. With `methods_only`, only a method.
pub unsafe fn random_known_key(
    ctx: *mut GenContext,
    object: *const Expression,
    methods_only: bool,
) -> optional<KnownKey> {
    let name = variable_name(object);
    if name.empty() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let info = Builder::info_of((*ctx).builder, name);
    if info.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    rt::scoped!(
        vector<*const KnownKey, allocator<*const KnownKey>>,
        candidates = vector::<*const KnownKey, allocator<*const KnownKey>>::new()
    );
    for key in rt::each(
        vector::<KnownKey, allocator<KnownKey>>::begin(&raw const (*info).keys).__i,
        vector::<KnownKey, allocator<KnownKey>>::end(&raw const (*info).keys).__i,
    ) {
        if !(*key).on_instance && (!methods_only || (*key).arity >= 0) {
            vector::<*const KnownKey, allocator<*const KnownKey>>::push_back_move(&raw mut candidates, key);
        }
    }
    if vector::<*const KnownKey, allocator<*const KnownKey>>::empty(&raw const candidates) {
        return optional::from_nullopt_t(NULLOPT);
    }
    optional::from_v_6(*Random::pick_mut::<*const KnownKey>(GenContext::rng(ctx), &raw mut candidates))
}

/// The known key that the member expression `target` reads or writes, or
/// nothing.
pub unsafe fn known_key_of(ctx: *mut GenContext, target: *const Expression) -> optional<KnownKey> {
    let member = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>(target as *const Node);
    if member.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let object = variable_name((*member).object);
    let key = key_name(GenContext::tree(ctx), (*member).property, (*member).computed);
    if object.empty() || key.empty() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let info = Builder::info_of((*ctx).builder, object);
    if info.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    for known in rt::each(
        vector::<KnownKey, allocator<KnownKey>>::begin(&raw const (*info).keys).__i,
        vector::<KnownKey, allocator<KnownKey>>::end(&raw const (*info).keys).__i,
    ) {
        if !(*known).on_instance && eq((*known).name, key) {
            return optional::from_v_6(known);
        }
    }
    optional::from_nullopt_t(NULLOPT)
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
    Tunable::construct(
        PRIVATE_ACCESS_THIS_CHANCE.p(),
        string_view::of(c"generators.PrivateAccess.this_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that the receiver is this when this has the private name"),
    );
}

pub static PRIVATE_ACCESS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_guard_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_GUARD_CHANCE.p(),
        string_view::of(c"generators.PrivateAccess.guard_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an access on this is in a try block too"),
    );
}

pub static PRIVATE_ACCESS_BRAND_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_brand_check_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p(),
        string_view::of(c"generators.PrivateAccess.brand_check_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability of a brand check (#x in o) instead of an access"),
    );
}

pub static PRIVATE_ACCESS_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_optional_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_OPTIONAL_CHANCE.p(),
        string_view::of(c"generators.PrivateAccess.optional_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a load is an optional chain (o?.#x)"),
    );
}

pub static PRIVATE_ACCESS_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_update_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_UPDATE_CHANCE.p(),
        string_view::of(c"generators.PrivateAccess.update_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a store to a readable name is a compound assignment or an increment"),
    );
}

pub static PRIVATE_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_max_args() {
    Tunable::construct(
        PRIVATE_ACCESS_MAX_ARGS.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if vector::<PrivateName, allocator<PrivateName>>::empty(&raw const (*ctx).syntax.private_names) {
        return false;
    }
    let name = *Random::pick_mut::<PrivateName>(r, &raw mut (*ctx).syntax.private_names);
    let s = &raw const (*ctx).syntax;
    // `this` before super() in a derived constructor is a reference_error.
    let this_usable = (*s).has_this && (*s).class_this && !((*s).in_constructor && (*s).has_super_class);
    let this_fits = this_usable && !name.outer && name.is_static == (*s).static_member;
    let guarded = move |statement: *mut Statement, guard: bool| {
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
        rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            out,
            if guard {
                t_4 = [statement];
                *t_2.p() =
                    vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::<
                        *mut Statement,
                    >::of(
                        &raw const t_4
                    ));
                try_(
                    t,
                    t_2.live(),
                    string_view::of(c"e"),
                    {
                        *t_3.p() = vector::<*mut Statement, allocator<*mut Statement>>::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                ) as *mut Statement
            } else {
                statement
            },
        );
    };
    if Random::chance(r, Tunable::call(PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p())) {
        // `#x in o` throws only if o is not an object.
        let on_this = this_usable && Random::coin(r);
        let object: *mut Expression = if on_this { this_(t) as *mut Expression } else { CodeGen::object_like(cg) };
        let check = binary(t, BinaryOp::In, private_id(t, name.name) as *mut Expression, object) as *mut Expression;
        if on_this {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                out,
                CodeGen::declare(cg, check, JsType::Boolean, string_view::of(c"b")),
            );
        } else {
            {
                rt::object!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    range = CodeGen::declare_guarded(cg, check, JsType::Boolean, string_view::of(c"b"))
                );
                for st in rt::values(
                    vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range).__i,
                    vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range).__i,
                ) {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, st);
                }
            }
        }
        return true;
    }
    let on_this = this_fits && Random::chance(r, Tunable::call(PRIVATE_ACCESS_THIS_CHANCE.p()));
    let receiver: *mut Expression = if on_this { this_(t) as *mut Expression } else { CodeGen::object_like(cg) };
    let guard = !on_this || Random::chance(r, Tunable::call(PRIVATE_ACCESS_GUARD_CHANCE.p()));
    // Choose an operation that the kind of the name allows.
    rt::scoped!(vector<i32, allocator<i32>>, ops = vector::<i32, allocator<i32>>::new()); // 0 load, 1 store, 2 call
    if name.readable {
        vector::<i32, allocator<i32>>::push_back_move(&raw mut ops, 0);
    }
    if name.writable {
        vector::<i32, allocator<i32>>::push_back_move(&raw mut ops, 1);
    }
    if name.callable {
        vector::<i32, allocator<i32>>::push_back_move(&raw mut ops, 2);
        vector::<i32, allocator<i32>>::push_back_move(&raw mut ops, 2);
    }
    if vector::<i32, allocator<i32>>::empty(&raw const ops) {
        return false;
    }
    match *Random::pick_mut::<i32>(r, &raw mut ops) {
        0 => {
            let mut load = private_member(t, receiver, name.name) as *mut Expression;
            if Random::chance(r, Tunable::call(PRIVATE_ACCESS_OPTIONAL_CHANCE.p())) {
                (*Node::cast_mut::<MemberExpression>(load as *mut Node)).optional = true;
                load = chain(t, load) as *mut Expression;
            }
            if guard {
                {
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        range = CodeGen::declare_guarded(cg, load, JsType::Unknown, string_view::of(c"v"))
                    );
                    for st in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range).__i,
                    ) {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, st);
                    }
                }
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    out,
                    CodeGen::declare(cg, load, JsType::Unknown, string_view::of(c"v")),
                );
            }
            true
        }
        1 => {
            let target = private_member(t, receiver, name.name) as *mut Expression;
            let store: *mut Expression =
                if name.readable && Random::chance(r, Tunable::call(PRIVATE_ACCESS_UPDATE_CHANCE.p())) {
                    if Random::coin(r) {
                        update(
                            t,
                            if Random::coin(r) { UpdateOp::Increment } else { UpdateOp::Decrement },
                            Random::coin(r),
                            target,
                        ) as *mut Expression
                    } else {
                        assign(t, target, CodeGen::value(cg, JsType::Number, 0), CodeGen::random_compound_assign_op(r))
                            as *mut Expression
                    }
                } else {
                    assign(t, target, CodeGen::value(cg, JsType::Unknown, 0), AssignOp::Assign) as *mut Expression
                };
            guarded(CodeGen::stmt(cg, store), guard);
            true
        }
        _ => {
            let call: *mut Expression = {
                rt::temp!(t_4, vector<*mut Expression, allocator<*mut Expression>>);
                ast_builder::call(t, private_member(t, receiver, name.name) as *mut Expression, {
                    CodeGen::arguments_i32(t_4.p(), cg, 0, Tunable::as_int(PRIVATE_ACCESS_MAX_ARGS.p()));
                    t_4.live()
                }) as *mut Expression
            };
            if guard {
                {
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        range = CodeGen::declare_guarded(cg, call, JsType::Unknown, string_view::of(c"v"))
                    );
                    for st in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range).__i,
                    ) {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, st);
                    }
                }
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    out,
                    CodeGen::declare(cg, call, JsType::Unknown, string_view::of(c"v")),
                );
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
    Tunable::construct(
        SUPER_ACCESS_LOAD_WEIGHT.p(),
        string_view::of(c"generators.SuperAccess.load_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p and super[k] loads"),
    );
}

pub static SUPER_ACCESS_STORE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_store_weight() {
    Tunable::construct(
        SUPER_ACCESS_STORE_WEIGHT.p(),
        string_view::of(c"generators.SuperAccess.store_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p = v and super[k] = v stores"),
    );
}

pub static SUPER_ACCESS_UPDATE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_update_weight() {
    Tunable::construct(
        SUPER_ACCESS_UPDATE_WEIGHT.p(),
        string_view::of(c"generators.SuperAccess.update_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.p op= v updates"),
    );
}

pub static SUPER_ACCESS_CALL_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_call_weight() {
    Tunable::construct(
        SUPER_ACCESS_CALL_WEIGHT.p(),
        string_view::of(c"generators.SuperAccess.call_weight"),
        2.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of super.m(...) calls"),
    );
}

pub static SUPER_ACCESS_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_computed_chance() {
    Tunable::construct(
        SUPER_ACCESS_COMPUTED_CHANCE.p(),
        string_view::of(c"generators.SuperAccess.computed_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a load or a store has a computed key (super[k])"),
    );
}

pub static SUPER_ACCESS_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_variable_key_chance() {
    Tunable::construct(
        SUPER_ACCESS_VARIABLE_KEY_CHANCE.p(),
        string_view::of(c"generators.SuperAccess.variable_key_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a computed key is a visible variable rather than a key literal"),
    );
}

pub static SUPER_ACCESS_METHOD_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_method_name_chance() {
    Tunable::construct(
        SUPER_ACCESS_METHOD_NAME_CHANCE.p(),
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
    Tunable::construct(SUPER_ACCESS_COMMON_METHOD_CHANCE.p(), string_view::of(c"generators.SuperAccess.common_method_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a call uses a method that every object has, rather than a method name of the pool in a try block"));
}

pub static SUPER_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_max_args() {
    Tunable::construct(
        SUPER_ACCESS_MAX_ARGS.p(),
        string_view::of(c"generators.SuperAccess.max_args"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most arguments of a super method call"),
    );
}

pub static SUPER_ACCESS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_declare_chance() {
    Tunable::construct(
        SUPER_ACCESS_DECLARE_CHANCE.p(),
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
pub unsafe fn super_member(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::chance(r, Tunable::call(SUPER_ACCESS_COMPUTED_CHANCE.p())) {
        let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::chance(r, Tunable::call(SUPER_ACCESS_VARIABLE_KEY_CHANCE.p())) {
            key = CodeGen::variable(cg, JsType::Unknown) as *mut Expression;
        }
        if key.is_null() {
            key = CodeGen::key(cg);
        }
        return index(t, Tree::make::<Super>(t, -1, -1) as *mut Expression, key) as *mut Expression;
    }
    let name: string_view = if Random::chance(r, Tunable::call(SUPER_ACCESS_METHOD_NAME_CHANCE.p())) {
        random_member_method_name(r)
    } else {
        random_member_property_name(r)
    };
    CodeGen::property_with_name(cg, Tree::make::<Super>(t, -1, -1) as *mut Expression, name)
}

/// Appends `super.m(...)` to `out`. A method that every object has cannot
/// throw. Another method name of the pool is called in a try block.
pub unsafe fn super_method_call(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let common = Random::chance(r, Tunable::call(SUPER_ACCESS_COMMON_METHOD_CHANCE.p()));
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    let name: string_view;
    if common {
        let method = (COMMON_METHODS.p() as *const CommonMethod)
            .add(Random::index(r, size_array_3::<CommonMethod, 6>(COMMON_METHODS.p())));
        name = (*method).name;
        let mut i: i32 = 0;
        while i < (*method).arity {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut args,
                CodeGen::value(cg, JsType::Unknown, 1),
            );
            i += 1;
        }
    } else {
        name = random_member_method_name(r);
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            CodeGen::arguments_i32(t_2.p(), cg, 0, Tunable::as_int(SUPER_ACCESS_MAX_ARGS.p()));
            vector::<*mut Expression, allocator<*mut Expression>>::assign_move(&raw mut args, t_2.live());
        }
    }
    let call = ast_builder::call(
        t,
        CodeGen::property_with_name(cg, Tree::make::<Super>(t, -1, -1) as *mut Expression, name),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression;
    // Before super() in a derived constructor, the call throws too.
    if !common || ((*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class) {
        {
            rt::object!(
                vector<*mut Statement, allocator<*mut Statement>>,
                range = CodeGen::declare_guarded(cg, call, JsType::Unknown, string_view::of(c"v"))
            );
            for s in rt::values(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range).__i,
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range).__i,
            ) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, s);
            }
        }
    } else if Random::chance(r, Tunable::call(SUPER_ACCESS_DECLARE_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            out,
            CodeGen::declare(cg, call, JsType::Unknown, string_view::of(c"v")),
        );
    } else {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(out, CodeGen::stmt(cg, call));
    }
}

/// `super.p`, `super[k]`, `super.p = v`, `super[k] = v`, `super.p op= v` and
/// `super.m(...)` in a method with a home object.
pub unsafe fn gen_super_access(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if !(*ctx).syntax.in_method {
        return false;
    }
    // In a derived constructor, code before super() cannot use `super.x`:
    // the access reads `this`. Such code goes into a try block.
    let guard = (*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class;
    let statement =
        move |e: *mut Expression| {
            let s = CodeGen::stmt(cg, e);
            {
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    out,
                    if guard {
                        t_4 = [s];
                        *t_2.p() = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::<*mut Statement>::of(&raw const t_4),
                        );
                        try_(
                            t,
                            t_2.live(),
                            string_view::of(c"e"),
                            {
                                *t_3.p() = vector::<*mut Statement, allocator<*mut Statement>>::new();
                                t_3.live()
                            },
                            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                        ) as *mut Statement
                    } else {
                        s
                    },
                );
            }
        };
    match {
        Random::weighted(
            r,
            &rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[
                Tunable::call(SUPER_ACCESS_LOAD_WEIGHT.p()),
                Tunable::call(SUPER_ACCESS_STORE_WEIGHT.p()),
                Tunable::call(SUPER_ACCESS_UPDATE_WEIGHT.p()),
                Tunable::call(SUPER_ACCESS_CALL_WEIGHT.p()),
            ])))
            .0,
        )
    } {
        0 => {
            if guard {
                {
                    rt::object!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        range =
                            CodeGen::declare_guarded(cg, super_member(ctx, cg), JsType::Unknown, string_view::of(c"v"))
                    );
                    for s in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range).__i,
                    ) {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, s);
                    }
                }
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    out,
                    CodeGen::declare(cg, super_member(ctx, cg), JsType::Unknown, string_view::of(c"v")),
                );
            }
            true
        }
        1 => {
            // Sets the property on `this` unless a setter of the superclass
            // takes the value.
            statement(assign(t, super_member(ctx, cg), CodeGen::value(cg, JsType::Unknown, 0), AssignOp::Assign)
                as *mut Expression);
            true
        }
        2 => {
            // Fuzzilli updates with a number.
            let target = CodeGen::property_with_name(
                cg,
                Tree::make::<Super>(t, -1, -1) as *mut Expression,
                random_member_property_name(r),
            );
            statement(assign(t, target, CodeGen::value(cg, JsType::Number, 0), CodeGen::random_compound_assign_op(r))
                as *mut Expression);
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
    Tunable::construct(
        CLASS_MEMBER_STATIC_CHANCE.p(),
        string_view::of(c"generators.ClassMember.static_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the new member is static"),
    );
}

pub static CLASS_MEMBER_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_params() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_MAX_PARAMS.p(),
        string_view::of(c"generators.ClassMember.method_max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a new method"),
    );
}

pub static CLASS_MEMBER_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_statements() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ClassMember.method_max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most statements in the body of a new method before its return"),
    );
}

pub static CLASS_MEMBER_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_async_chance() {
    Tunable::construct(
        CLASS_MEMBER_ASYNC_CHANCE.p(),
        string_view::of(c"generators.ClassMember.async_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is async"),
    );
}

pub static CLASS_MEMBER_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_generator_chance() {
    Tunable::construct(
        CLASS_MEMBER_GENERATOR_CHANCE.p(),
        string_view::of(c"generators.ClassMember.generator_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is a generator"),
    );
}

pub static CLASS_MEMBER_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_this_store_chance() {
    Tunable::construct(
        CLASS_MEMBER_THIS_STORE_CHANCE.p(),
        string_view::of(c"generators.ClassMember.this_store_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method stores to a property of this"),
    );
}

pub static CLASS_MEMBER_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_super_call_chance() {
    Tunable::construct(
        CLASS_MEMBER_SUPER_CALL_CHANCE.p(),
        string_view::of(c"generators.ClassMember.super_call_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method of a derived class calls a super method"),
    );
}

pub static LITERAL_MEMBER_PROPERTY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_property_weight() {
    Tunable::construct(
        LITERAL_MEMBER_PROPERTY_WEIGHT.p(),
        string_view::of(c"generators.LiteralMember.property_weight"),
        4.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a plain property"),
    );
}

pub static LITERAL_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_method_weight() {
    Tunable::construct(
        LITERAL_MEMBER_METHOD_WEIGHT.p(),
        string_view::of(c"generators.LiteralMember.method_weight"),
        3.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a method or an accessor"),
    );
}

pub static LITERAL_MEMBER_COMPUTED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_computed_weight() {
    Tunable::construct(
        LITERAL_MEMBER_COMPUTED_WEIGHT.p(),
        string_view::of(c"generators.LiteralMember.computed_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a property with a visible variable as computed key"),
    );
}

pub static LITERAL_MEMBER_SPREAD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_spread_weight() {
    Tunable::construct(
        LITERAL_MEMBER_SPREAD_WEIGHT.p(),
        string_view::of(c"generators.LiteralMember.spread_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a spread of a visible object"),
    );
}

pub static LITERAL_MEMBER_PROTO_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_proto_weight() {
    Tunable::construct(
        LITERAL_MEMBER_PROTO_WEIGHT.p(),
        string_view::of(c"generators.LiteralMember.proto_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"relative weight of a __proto__ entry, if the literal has none"),
    );
}

pub static LITERAL_MEMBER_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_getter_chance() {
    Tunable::construct(
        LITERAL_MEMBER_GETTER_CHANCE.p(),
        string_view::of(c"generators.LiteralMember.getter_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a new method is a getter"),
    );
}

pub static LITERAL_MEMBER_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_max_extra_statements() {
    Tunable::construct(
        LITERAL_MEMBER_MAX_EXTRA_STATEMENTS.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    if (*ctx).member_owner.is_null()
        || !(*(*ctx).member_owner).is::<{ ClassBody::KIND as u8 }>()
        || (*ctx).member_out.is_null()
    {
        return false;
    }
    let cls = Builder::parent_of((*ctx).builder, (*ctx).member_owner);
    let data =
        if !cls.is_null() { as_class_data_mut(cls) } else { std::ptr::null_mut::<ClassData>() } as *const ClassData;
    let mut settings = ClassMemberSettings::new();
    settings.count = 1;
    settings.has_super_class = !data.is_null() && !(*data).super_class.is_null();
    settings.static_chance = Tunable::call(CLASS_MEMBER_STATIC_CHANCE.p());
    settings.method_async_chance = Tunable::call(CLASS_MEMBER_ASYNC_CHANCE.p());
    settings.method_generator_chance = Tunable::call(CLASS_MEMBER_GENERATOR_CHANCE.p());
    settings.method_max_params = Tunable::as_int(CLASS_MEMBER_METHOD_MAX_PARAMS.p());
    settings.method_max_statements = Tunable::as_int(CLASS_MEMBER_METHOD_MAX_STATEMENTS.p());
    settings.method_this_store_chance = Tunable::call(CLASS_MEMBER_THIS_STORE_CHANCE.p());
    settings.super_call_chance = Tunable::call(CLASS_MEMBER_SUPER_CALL_CHANCE.p());
    rt::object!(ClassMemberPlan, plan = plan_class_members(ctx, cg, &raw const settings));
    // A private name that the class declares already gets a public name: a
    // second declaration is an early error.
    for m in rt::each(
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::begin_mut(&raw mut (*plan).members).__i,
        vector::<ClassMemberPlanMember, allocator<ClassMemberPlanMember>>::end_mut(&raw mut (*plan).members).__i,
    ) {
        if !matches!((*m).key_kind, KeyKind::Private) {
            continue;
        }
        let taken = any_of_private_name(
            vector::<PrivateName, allocator<PrivateName>>::begin_mut(&raw mut (*ctx).syntax.private_names),
            vector::<PrivateName, allocator<PrivateName>>::end_mut(&raw mut (*ctx).syntax.private_names),
            move |p: *const PrivateName| !(*p).outer && eq((*p).name, (*m).name),
        );
        if taken {
            vector::<PrivateName, allocator<PrivateName>>::erase_wrap_iter_ptr___wrap_iter_2::<21>(
                &raw mut (*plan).private_names,
                __wrap_iter::<*const PrivateName>::from_ptr(remove_if_private_name(
                    vector::<PrivateName, allocator<PrivateName>>::begin_mut(&raw mut (*plan).private_names),
                    vector::<PrivateName, allocator<PrivateName>>::end_mut(&raw mut (*plan).private_names),
                    move |p: *const PrivateName| eq((*p).name, (*m).name),
                )),
                __wrap_iter::<*const PrivateName>::from_ptr(vector::<PrivateName, allocator<PrivateName>>::end_mut(
                    &raw mut (*plan).private_names,
                )),
            );
            (*m).key_kind = KeyKind::Name;
            (*m).name = if matches!((*m).kind, ClassMemberPlanKind::Method) {
                random_member_method_name(GenContext::rng(ctx))
            } else {
                random_member_property_name(GenContext::rng(ctx))
            };
        }
    }
    rt::object!(private_names = ScopedPrivateNames::construct(ctx, &raw const (*plan).private_names));
    let before = vector::<*mut Node, allocator<*mut Node>>::size((*ctx).member_out);
    build_class_members(ctx, cg, &raw const settings, plan, (*ctx).member_out);
    vector::<*mut Node, allocator<*mut Node>>::size((*ctx).member_out) > before
}

/// A property, method, accessor, spread or `__proto__` entry for an existing
/// object literal.
pub unsafe fn gen_literal_member(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    if (*ctx).member_owner.is_null()
        || !(*(*ctx).member_owner).is::<{ ObjectExpression::KIND as u8 }>()
        || (*ctx).member_out.is_null()
    {
        return false;
    }
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let object = Node::cast_mut::<ObjectExpression>((*ctx).member_owner) as *const ObjectExpression;
    let mut has_proto = false;
    let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*object).properties);
    let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*object).properties);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let node = *begin.deref() as *const Node;
        let property = Node::as_::<Property, { Property::KIND as u8 }>(node);
        if !property.is_null()
            && !(*property).computed
            && matches!((*property).property_kind, PropertyKind::Init)
            && !(*property).method
            && !(*property).shorthand
            && eq(key_name(t, (*property).key, false), string_view::of(c"__proto__"))
        {
            has_proto = true;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    let member: *mut Node = match {
        Random::weighted(
            r,
            &rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[
                Tunable::call(LITERAL_MEMBER_PROPERTY_WEIGHT.p()),
                Tunable::call(LITERAL_MEMBER_METHOD_WEIGHT.p()),
                Tunable::call(LITERAL_MEMBER_COMPUTED_WEIGHT.p()),
                Tunable::call(LITERAL_MEMBER_SPREAD_WEIGHT.p()),
                if has_proto { 0.0 } else { Tunable::call(LITERAL_MEMBER_PROTO_WEIGHT.p()) },
            ])))
            .0,
        )
    } {
        0 => {
            let mut computed = false;
            let key = literal_key(t, CodeGen::property_name(cg), &raw mut computed);
            if !computed && eq(key_name(t, key, false), string_view::of(c"__proto__")) {
                // a second __proto__ entry is an early error
                return false;
            }
            prop_expression(t, key, CodeGen::value(cg, JsType::Unknown, 1), computed) as *mut Node
        }
        1 => {
            let mut settings = LiteralMemberSettings::new();
            settings.depth = 1;
            settings.getter_chance = Tunable::call(LITERAL_MEMBER_GETTER_CHANCE.p());
            settings.max_extra_statements = Tunable::as_int(LITERAL_MEMBER_MAX_EXTRA_STATEMENTS.p());
            literal_method(ctx, cg, random_member_property_name(r), &raw const settings)
        }
        2 => {
            let key = CodeGen::variable(cg, JsType::Unknown);
            if key.is_null() {
                return false;
            }
            prop_expression(t, key as *mut Expression, CodeGen::value(cg, JsType::Unknown, 1), true) as *mut Node
        }
        3 => {
            let source = CodeGen::variable(cg, JsType::Object);
            if source.is_null() {
                return false;
            }
            &raw mut (*spread(t, source as *mut Expression)).base.base
        }
        _ => literal_prototype(ctx, cg, 1),
    };
    vector::<*mut Node, allocator<*mut Node>>::push_back_copy((*ctx).member_out, member);
    true
}
