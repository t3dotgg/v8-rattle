// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/members.cc, experimental/redline/generators/members.h

use crate::experimental::redline::copies::lib::__algorithm::all_of::all_of___wrap_iter_const_i8_ptr_Lambda;
use crate::experimental::redline::copies::lib::__algorithm::any_of::{any_of_166b, any_of_33c8, any_of_adce};
use crate::experimental::redline::copies::lib::__algorithm::none_of::{
    none_of_10ac, none_of_563e, none_of_87a1, none_of___wrap_iter_KnownKey_ptr_Lambda,
};
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if_e55b;
use crate::experimental::redline::copies::lib::__iterator::size::{size_CommonMethod_6, size_JsType_10};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Node_ptr_ptr, __wrap_iter_const_PrivateName_ptr, op_eq___wrap_iter_const_Node_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__optional::optional::optional_KnownKey;
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_JsType, vector_KnownKey, vector_Member, vector_Node_ptr, vector_PrivateName,
    vector_Statement_ptr, vector_VariableDeclarator_ptr, vector_const_KnownKey_ptr, vector_const_PrivateName_ptr,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_KnownKey, initializer_list_Statement_ptr,
};
use crate::experimental::redline::core_::ast_builder::{
    Assign, Binary, Call, Chain, ClassField_Expression_ptr, ClassMethod_Expression_ptr, Function, Id, Index, Member,
    Null, Num, PrivateId, PrivateMember, Prop, Prop_Expression_ptr, Return, Spread, Str, This, Try, Update,
};
use crate::experimental::redline::core_::builder::{Builder, Builder_Context, JsType, KnownKey, PrivateName, js_type};
use crate::experimental::redline::core_::known_keys::{
    AddClassKeys, AddInstanceKeys, AddKnownKey, AddObjectLiteralKeys, KeyName,
};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ClassData, Expression, FunctionExpression, Identifier, MethodDefinition, Node, ObjectExpression, Statement,
    assign_op, binary_op, fast_AsClassData_Node_ptr_755c8, method_kind, property_kind, update_op,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::GenContext;
use crate::imports::strtod;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_i32, vector_string_view};
use crate::src::copies::lib::initializer_list::initializer_list_f64;

// Fuzzilli: Environment/JavaScriptEnvironment.swift:307-310.
pub static kPropertyNames: rt::Const<[string_view; 8]> = rt::Const::new([
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
    string_view { __data_: c"b".as_ptr(), __size_: 1 },
    string_view { __data_: c"c".as_ptr(), __size_: 1 },
    string_view { __data_: c"d".as_ptr(), __size_: 1 },
    string_view { __data_: c"e".as_ptr(), __size_: 1 },
    string_view { __data_: c"f".as_ptr(), __size_: 1 },
    string_view { __data_: c"!".as_ptr(), __size_: 1 },
    string_view { __data_: c"42".as_ptr(), __size_: 2 },
]);

pub static kMethodNames: rt::Const<[string_view; 7]> = rt::Const::new([
    string_view { __data_: c"m".as_ptr(), __size_: 1 },
    string_view { __data_: c"n".as_ptr(), __size_: 1 },
    string_view { __data_: c"o".as_ptr(), __size_: 1 },
    string_view { __data_: c"?".as_ptr(), __size_: 1 },
    string_view { __data_: c"67".as_ptr(), __size_: 2 },
    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
]);

pub static kPrivateFieldNames: rt::Const<[string_view; 6]> = rt::Const::new([
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
    string_view { __data_: c"b".as_ptr(), __size_: 1 },
    string_view { __data_: c"c".as_ptr(), __size_: 1 },
    string_view { __data_: c"d".as_ptr(), __size_: 1 },
    string_view { __data_: c"e".as_ptr(), __size_: 1 },
    string_view { __data_: c"f".as_ptr(), __size_: 1 },
]);

pub static kPrivateMethodNames: rt::Const<[string_view; 4]> = rt::Const::new([
    string_view { __data_: c"m".as_ptr(), __size_: 1 },
    string_view { __data_: c"n".as_ptr(), __size_: 1 },
    string_view { __data_: c"o".as_ptr(), __size_: 1 },
    string_view { __data_: c"p".as_ptr(), __size_: 1 },
]);

pub unsafe fn PickName_13(r: *mut Random, names: *const [string_view; 13]) -> string_view {
    *(names as *const string_view).add(Random::Index(r, 13))
}

pub unsafe fn PickName_4(r: *mut Random, names: *const [string_view; 4]) -> string_view {
    *(names as *const string_view).add(Random::Index(r, 4))
}

pub unsafe fn PickName_6(r: *mut Random, names: *const [string_view; 6]) -> string_view {
    *(names as *const string_view).add(Random::Index(r, 6))
}

pub unsafe fn PickName_7(r: *mut Random, names: *const [string_view; 7]) -> string_view {
    *(names as *const string_view).add(Random::Index(r, 7))
}

pub unsafe fn PickName_8(r: *mut Random, names: *const [string_view; 8]) -> string_view {
    *(names as *const string_view).add(Random::Index(r, 8))
}

// True for a canonical array index such as "42": a numeric literal key.
pub unsafe fn IsIndexName(name: string_view) -> bool {
    if name.__Cr_empty_const_13357()
        || name.__Cr_size_const_ed89c() > 9
        || (name.__Cr_size_const_ed89c() > 1 && *name.__Cr_op_index_usize_const_fff00(0) as u8 == b'0')
    {
        return false;
    }
    all_of___wrap_iter_const_i8_ptr_Lambda(
        name.__Cr_begin_const_61e5c(),
        name.__Cr_end_const_25be7(),
        IsIndexName_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIndexName_Lambda {
    pub _empty: u8,
}

impl IsIndexName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c >= b'0' as i8 && c <= b'9' as i8 }
}

pub unsafe fn RandomMemberPropertyName(r: *mut Random) -> string_view { PickName_8(r, kPropertyNames.p()) }

pub unsafe fn RandomMemberMethodName(r: *mut Random) -> string_view { PickName_7(r, kMethodNames.p()) }

pub unsafe fn RandomPrivateFieldName(r: *mut Random) -> string_view { PickName_6(r, kPrivateFieldNames.p()) }

pub unsafe fn RandomPrivateMethodName(r: *mut Random) -> string_view { PickName_4(r, kPrivateMethodNames.p()) }

pub unsafe fn MemberKey(t: *mut Tree, name: string_view) -> *mut Expression {
    if IsIdentifierName(name) {
        return Id(t, name) as *mut Expression;
    }
    if IsIndexName(name) {
        return {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
            Num(t, strtod(string::c_str(t_1.live()), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        };
    }
    Str(t, name) as *mut Expression
}

pub static kClassMemberFieldWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberFieldWeight() {
    Tunable::ctor(
        kClassMemberFieldWeight.p(),
        string_view { __data_: c"generators.ClassDecl.field_weight".as_ptr(), __size_: 33 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a field among the members".as_ptr(), __size_: 44 },
    );
}

pub static kClassMemberMethodWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberMethodWeight() {
    Tunable::ctor(
        kClassMemberMethodWeight.p(),
        string_view { __data_: c"generators.ClassDecl.method_weight".as_ptr(), __size_: 34 },
        3.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a method among the members".as_ptr(), __size_: 45 },
    );
}

pub static kClassMemberGetterWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberGetterWeight() {
    Tunable::ctor(
        kClassMemberGetterWeight.p(),
        string_view { __data_: c"generators.ClassDecl.getter_weight".as_ptr(), __size_: 34 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a getter among the members".as_ptr(), __size_: 45 },
    );
}

pub static kClassMemberSetterWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberSetterWeight() {
    Tunable::ctor(
        kClassMemberSetterWeight.p(),
        string_view { __data_: c"generators.ClassDecl.setter_weight".as_ptr(), __size_: 34 },
        0.3,
        0.0,
        1e02,
        string_view {
            __data_: c"relative weight of a setter without a getter among the members".as_ptr(),
            __size_: 62,
        },
    );
}

pub static kClassMemberAccessorPairChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberAccessorPairChance() {
    Tunable::ctor(
        kClassMemberAccessorPairChance.p(),
        string_view { __data_: c"generators.ClassDecl.accessor_pair_chance".as_ptr(), __size_: 41 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that a getter gets a setter with the same key".as_ptr(), __size_: 57 },
    );
}

pub static kClassMemberPrivateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberPrivateChance() {
    Tunable::ctor(
        kClassMemberPrivateChance.p(),
        string_view { __data_: c"generators.ClassDecl.private_chance".as_ptr(), __size_: 35 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"probability that a member has a private name (#x)".as_ptr(), __size_: 49 },
    );
}

pub static kClassMemberComputedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberComputedChance() {
    Tunable::ctor(
        kClassMemberComputedChance.p(),
        string_view { __data_: c"generators.ClassDecl.computed_chance".as_ptr(), __size_: 36 },
        0.15,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a member without a private name has a computed key ([k])".as_ptr(),
            __size_: 73,
        },
    );
}

pub static kClassMemberComputedVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberComputedVariableChance() {
    Tunable::ctor(
        kClassMemberComputedVariableChance.p(),
        string_view { __data_: c"generators.ClassDecl.computed_variable_chance".as_ptr(), __size_: 45 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a computed key is a visible variable, not a symbol or a literal".as_ptr(),
            __size_: 80,
        },
    );
}

pub static kClassMemberFieldInitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberFieldInitChance() {
    Tunable::ctor(
        kClassMemberFieldInitChance.p(),
        string_view { __data_: c"generators.ClassDecl.field_init_chance".as_ptr(), __size_: 38 },
        0.8,
        0.0,
        1.0,
        string_view { __data_: c"probability that a field has an initializer".as_ptr(), __size_: 43 },
    );
}

pub static kClassMemberAccessorMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberAccessorMaxStatements() {
    Tunable::ctor(
        kClassMemberAccessorMaxStatements.p(),
        string_view { __data_: c"generators.ClassDecl.accessor_max_statements".as_ptr(), __size_: 44 },
        2.0,
        0.0,
        64.0,
        string_view {
            __data_: c"most statements in a getter or setter body before its return or store".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kClassMemberSetterStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberSetterStoreChance() {
    Tunable::ctor(
        kClassMemberSetterStoreChance.p(),
        string_view { __data_: c"generators.ClassDecl.setter_store_chance".as_ptr(), __size_: 40 },
        0.7,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a setter stores its argument to a property of this".as_ptr(),
            __size_: 67,
        },
    );
}

pub static kClassMemberPrivateUseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberPrivateUseChance() {
    Tunable::ctor(kClassMemberPrivateUseChance.p(), string_view { __data_: c"generators.ClassDecl.private_use_chance".as_ptr(), __size_: 39 }, 0.5, 0.0, 1.0, string_view { __data_: c"probability that a getter returns, or a method or setter stores to, a private field of this when the class has one".as_ptr(), __size_: 114 });
}

// The well-known symbols, as keys of computed members.
pub static kWellKnownSymbols: rt::Const<[string_view; 13]> = rt::Const::new([
    string_view { __data_: c"iterator".as_ptr(), __size_: 8 },
    string_view { __data_: c"asyncIterator".as_ptr(), __size_: 13 },
    string_view { __data_: c"toPrimitive".as_ptr(), __size_: 11 },
    string_view { __data_: c"hasInstance".as_ptr(), __size_: 11 },
    string_view { __data_: c"toStringTag".as_ptr(), __size_: 11 },
    string_view { __data_: c"species".as_ptr(), __size_: 7 },
    string_view { __data_: c"isConcatSpreadable".as_ptr(), __size_: 18 },
    string_view { __data_: c"unscopables".as_ptr(), __size_: 11 },
    string_view { __data_: c"match".as_ptr(), __size_: 5 },
    string_view { __data_: c"matchAll".as_ptr(), __size_: 8 },
    string_view { __data_: c"replace".as_ptr(), __size_: 7 },
    string_view { __data_: c"search".as_ptr(), __size_: 6 },
    string_view { __data_: c"split".as_ptr(), __size_: 5 },
]);

// A key for a computed member: a visible variable, a well-known symbol or a
// literal. Fuzzilli uses a random variable (CodeGenerators.swift:1164).
pub unsafe fn ComputedKey(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if !(*ctx).cannot_throw && Random::Chance(r, Tunable::call(kClassMemberComputedVariableChance.p())) {
        let id = CodeGen::Variable(cg, js_type::kUnknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::Coin(r) {
        return Member(
            t,
            Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression,
            PickName_13(r, kWellKnownSymbols.p()),
        ) as *mut Expression;
    }
    CodeGen::Key(cg)
}

// A private name of the pool that `taken` does not hold yet, or "".
pub unsafe fn FreePrivateName_4(
    r: *mut Random,
    names: *const [string_view; 4],
    taken: *const vector_PrivateName,
) -> string_view {
    let start = Random::Index(r, 4);
    for i in 0..4usize {
        let mut name = *(names as *const string_view).add(start.wrapping_add(i) % 4);
        if none_of_87a1(
            vector_PrivateName::begin_const(taken),
            vector_PrivateName::end_const(taken),
            FreePrivateName_4_Lambda { name: &raw mut name },
        ) {
            return name;
        }
    }
    string_view::__Cr_new_41bb1()
}

pub unsafe fn FreePrivateName_6(
    r: *mut Random,
    names: *const [string_view; 6],
    taken: *const vector_PrivateName,
) -> string_view {
    let start = Random::Index(r, 6);
    for i in 0..6usize {
        let mut name = *(names as *const string_view).add(start.wrapping_add(i) % 6);
        if none_of_10ac(
            vector_PrivateName::begin_const(taken),
            vector_PrivateName::end_const(taken),
            FreePrivateName_6_Lambda { name: &raw mut name },
        ) {
            return name;
        }
    }
    string_view::__Cr_new_41bb1()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreePrivateName_6_Lambda {
    pub name: *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreePrivateName_4_Lambda {
    pub name: *mut string_view,
}

impl FreePrivateName_4_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool {
        op_eq_i8_char_traits_i8_1((*p).name, *(*this).name)
    }
}

impl FreePrivateName_6_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool {
        op_eq_i8_char_traits_i8_1((*p).name, *(*this).name)
    }
}

// The context of a method, getter or setter body of the class.
pub unsafe fn MemberBodyContext(
    ret: *mut GenContext,
    ctx: *const GenContext,
    is_static: bool,
    has_super_class: bool,
    is_async: bool,
    is_generator: bool,
) {
    GenContext::Nested(ret, ctx, true, false, is_async, is_generator);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = has_super_class;
    (*ret).syntax.static_member = is_static;
    (*ret).syntax.class_this = true;
    _nested.forget();
}

// The context of a field initializer: strict code with `this`, without
// `arguments`.
pub unsafe fn FieldInitContext(ret: *mut GenContext, ctx: *const GenContext, is_static: bool, has_super_class: bool) {
    GenContext::Nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = has_super_class;
    (*ret).syntax.static_member = is_static;
    (*ret).syntax.class_this = true;
    _nested.forget();
}

// A private field of the class with the given staticness, or nullptr. Only
// fields: an accessor that reads or writes another accessor could call
// itself through it.
pub unsafe fn OwnPrivateField(r: *mut Random, plan: *const ClassMemberPlan, is_static: bool) -> *const PrivateName {
    let mut candidates = vector_const_PrivateName_ptr::new();
    let _candidates = rt::guard(&raw mut candidates);
    for p in rt::each(
        vector_PrivateName::begin_const(&raw const (*plan).private_names).__i_,
        vector_PrivateName::end_const(&raw const (*plan).private_names).__i_,
    ) {
        let field = any_of_adce(
            vector_Member::begin_const(&raw const (*plan).members),
            vector_Member::end_const(&raw const (*plan).members),
            OwnPrivateField_Lambda { p },
        );
        if field && (*p).is_static == is_static {
            vector_const_PrivateName_ptr::push_back(&raw mut candidates, &mut { p });
        }
    }
    if vector_const_PrivateName_ptr::empty(&raw const candidates) {
        std::ptr::null::<PrivateName>()
    } else {
        *Random::Pick_const_PrivateName_ptr(r, &raw mut candidates)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnPrivateField_Lambda {
    pub p: *const PrivateName,
}

impl OwnPrivateField_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const ClassMemberPlan_Member) -> bool {
        (*m).key_kind == class_member_plan_key_kind::kPrivate
            && op_eq_i8_char_traits_i8_1((*m).name, (*(*this).p).name)
            && (*m).kind == class_member_plan_kind::kField
    }
}

// `this.<name> = value` for a method or a setter. The name is never the key
// of an accessor of the class, so that a setter cannot call itself.
pub unsafe fn ThisStore(
    ctx: *mut GenContext,
    inner: *mut CodeGen,
    plan: *const ClassMemberPlan,
    is_static: bool,
    value: *mut Expression,
) -> *mut Statement {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::Chance(r, Tunable::call(kClassMemberPrivateUseChance.p())) {
        let p = OwnPrivateField(r, plan, is_static);
        if !p.is_null() {
            return CodeGen::Stmt(
                inner,
                Assign(
                    t,
                    PrivateMember(t, This(t) as *mut Expression, (*p).name) as *mut Expression,
                    value,
                    assign_op::kAssign,
                ) as *mut Expression,
            );
        }
    }
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for mut name in rt::values_in(kPropertyNames.p()) {
        let accessor = any_of_33c8(
            vector_Member::begin_const(&raw const (*plan).members),
            vector_Member::end_const(&raw const (*plan).members),
            ThisStore_Lambda { name: &raw mut name },
        );
        if !accessor {
            vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut names, &raw const name);
        }
    }
    if vector_string_view::empty(&raw const names) {
        return std::ptr::null_mut::<Statement>();
    }
    CodeGen::Stmt(
        inner,
        Assign(
            t,
            CodeGen::Property_string_view(
                inner,
                This(t) as *mut Expression,
                *Random::Pick_string_view_83(r, &raw mut names),
            ),
            value,
            assign_op::kAssign,
        ) as *mut Expression,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisStore_Lambda {
    pub name: *mut string_view,
}

impl ThisStore_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const ClassMemberPlan_Member) -> bool {
        (*m).key_kind == class_member_plan_key_kind::kName
            && op_eq_i8_char_traits_i8_1((*m).name, *(*this).name)
            && ((*m).kind == class_member_plan_kind::kGetter || (*m).kind == class_member_plan_kind::kSetter)
    }
}

pub unsafe fn BuildMember(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
    plan: *const ClassMemberPlan,
    m: *const ClassMemberPlan_Member,
) -> *mut Node {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut computed: bool = false;
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    match (*m).key_kind {
        class_member_plan_key_kind::kName => {
            key = MemberKey(t, (*m).name);
        }
        class_member_plan_key_kind::kPrivate => {
            key = PrivateId(t, (*m).name) as *mut Expression;
        }
        class_member_plan_key_kind::kComputed => {
            key = ComputedKey(ctx, cg);
            computed = true;
        }
        _ => {}
    }
    match (*m).kind {
        class_member_plan_kind::kField => {
            rt::large!(nested, GenContext);
            FieldInitContext(nested, ctx, (*m).is_static, (*settings).has_super_class);
            let _nested = rt::guard(nested);
            let mut inner = CodeGen::new(nested);
            let value: *mut Expression = if Random::Chance(r, Tunable::call(kClassMemberFieldInitChance.p())) {
                CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
            } else {
                std::ptr::null_mut::<Expression>()
            };
            let field = ClassField_Expression_ptr(t, key, value, (*m).is_static);
            (*field).computed = computed;
            return field as *mut Node;
        }
        class_member_plan_kind::kMethod => {
            rt::large!(nested, GenContext);
            MemberBodyContext(
                nested,
                ctx,
                (*m).is_static,
                (*settings).has_super_class,
                Random::Chance(r, (*settings).method_async_chance),
                Random::Chance(r, (*settings).method_generator_chance),
            );
            let _nested_2 = rt::guard(nested);
            let np = Random::Range(r, 0, (*settings).method_max_params as isize) as i32;
            let mut params = rt::room!(vector_Expression_ptr);
            CodeGen::Parameters(
                &raw mut params,
                cg,
                nested,
                np,
                string_view { __data_: c"a".as_ptr(), __size_: 1 },
                std::ptr::null_mut::<vector_string_view>(),
                std::ptr::null_mut::<vector_JsType>(),
            );
            let _params = rt::guard(&raw mut params);
            let mut inner = CodeGen::new(nested);
            let mut body = rt::room!(vector_Statement_ptr);
            CodeGen::Body(
                &raw mut body,
                &raw mut inner,
                nested,
                1i32.wrapping_add(Random::SmallCount(r, (*settings).method_max_statements.wrapping_sub(1), 0.5)),
            );
            let _body = rt::guard(&raw mut body);
            if Random::Chance(r, (*settings).method_this_store_chance) {
                let s = ThisStore(
                    ctx,
                    &raw mut inner,
                    plan,
                    (*m).is_static,
                    CodeGen::Value(&raw mut inner, js_type::kUnknown, 1),
                );
                if !s.is_null() {
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut body, &raw const s);
                }
            }
            if (*settings).has_super_class && Random::Chance(r, (*settings).super_call_chance) {
                SuperMethodCall(nested, &raw mut inner, &raw mut body);
            }
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut (Return(
                    t,
                    if Random::Coin(r) {
                        This(t) as *mut Expression
                    } else {
                        CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
                    },
                ) as *mut Statement),
            );
            let fn_ = Function(
                t,
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                (*nested).syntax.in_async,
                (*nested).syntax.in_generator,
            );
            vector_Expression_ptr::op_assign(&raw mut (*fn_).base_FunctionData.params, &raw mut params);
            let method = ClassMethod_Expression_ptr(t, key, fn_, method_kind::kMethod, (*m).is_static);
            (*method).computed = computed;
            return method as *mut Node;
        }
        class_member_plan_kind::kGetter => {
            rt::large!(nested, GenContext);
            MemberBodyContext(nested, ctx, (*m).is_static, (*settings).has_super_class, false, false);
            let _nested_3 = rt::guard(nested);
            let mut inner = CodeGen::new(nested);
            let mut body = rt::room!(vector_Statement_ptr);
            CodeGen::Body(
                &raw mut body,
                &raw mut inner,
                nested,
                Random::SmallCount(r, Tunable::AsInt(kClassMemberAccessorMaxStatements.p()), 0.5),
            );
            let _body_2 = rt::guard(&raw mut body);
            let mut result: *mut Expression = std::ptr::null_mut::<Expression>();
            if Random::Chance(r, Tunable::call(kClassMemberPrivateUseChance.p())) {
                let p = OwnPrivateField(r, plan, (*m).is_static);
                if !p.is_null() {
                    result = PrivateMember(t, This(t) as *mut Expression, (*p).name) as *mut Expression;
                }
            }
            if result.is_null() {
                result = CodeGen::Value(&raw mut inner, js_type::kUnknown, 1);
            }
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut (Return(t, result) as *mut Statement),
            );
            let getter = ClassMethod_Expression_ptr(
                t,
                key,
                Function(
                    t,
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                    false,
                    false,
                ),
                method_kind::kGet,
                (*m).is_static,
            );
            (*getter).computed = computed;
            return getter as *mut Node;
        }
        class_member_plan_kind::kSetter => {
            let param = Builder::FreshName((*ctx).builder, string_view { __data_: c"v".as_ptr(), __size_: 1 });
            rt::large!(nested, GenContext);
            MemberBodyContext(nested, ctx, (*m).is_static, (*settings).has_super_class, false, false);
            let _nested_4 = rt::guard(nested);
            GenContext::Declare(nested, param, js_type::kUnknown, false);
            let mut inner = CodeGen::new(nested);
            let mut body = rt::room!(vector_Statement_ptr);
            CodeGen::Body(
                &raw mut body,
                &raw mut inner,
                nested,
                Random::SmallCount(r, Tunable::AsInt(kClassMemberAccessorMaxStatements.p()), 0.5),
            );
            let _body_3 = rt::guard(&raw mut body);
            if Random::Chance(r, Tunable::call(kClassMemberSetterStoreChance.p())) {
                let s = ThisStore(ctx, &raw mut inner, plan, (*m).is_static, Id(t, param) as *mut Expression);
                if !s.is_null() {
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut body, &raw const s);
                }
            }
            let setter: *mut MethodDefinition = {
                let mut t_2 = rt::room!([string_view; 1]);
                rt::temp!(t_1, vector_string_view);
                rt::temp!(t_3, vector_Statement_ptr);
                ClassMethod_Expression_ptr(
                    t,
                    key,
                    Function(
                        t,
                        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                        {
                            vector_string_view::ctor_initializer_list_string_view(
                                t_1.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_2 = [param];
                                        &raw const t_2
                                    } as *const string_view,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        {
                            *t_3.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                            t_3.live()
                        },
                        false,
                        false,
                    ),
                    method_kind::kSet,
                    (*m).is_static,
                )
            };
            (*setter).computed = computed;
            return setter as *mut Node;
        }
        _ => {}
    }
    std::ptr::null_mut::<Node>()
}

pub unsafe fn PlanClassMembers(
    ret: *mut ClassMemberPlan,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
) {
    let r: *mut Random = GenContext::rng(ctx);
    *ret = ClassMemberPlan::new();
    let _plan = rt::guard(ret);
    let mut weights = rt::room!(vector_f64);
    vector_f64::ctor_initializer_list_f64(
        &raw mut weights,
        initializer_list_f64 {
            __begin_: &[
                Tunable::call(kClassMemberFieldWeight.p()),
                Tunable::call(kClassMemberMethodWeight.p()),
                Tunable::call(kClassMemberGetterWeight.p()),
                Tunable::call(kClassMemberSetterWeight.p()),
            ] as *const [f64; 4] as *const f64,
            __size_: 4,
        },
    );
    let _weights = rt::guard(&raw mut weights);
    let mut i: i32 = 0;
    while i < (*settings).count {
        let mut m = ClassMemberPlan_Member::new();
        match Random::Weighted(r, &raw const weights) {
            0 => {
                m.kind = class_member_plan_kind::kField;
            }
            1 => {
                m.kind = class_member_plan_kind::kMethod;
            }
            2 => {
                m.kind = class_member_plan_kind::kGetter;
            }
            _ => {
                m.kind = class_member_plan_kind::kSetter;
            }
        }
        m.is_static = Random::Chance(r, (*settings).static_chance);
        let pair: bool = m.kind == class_member_plan_kind::kGetter
            && Random::Chance(r, Tunable::call(kClassMemberAccessorPairChance.p()));
        if Random::Chance(r, Tunable::call(kClassMemberPrivateChance.p())) {
            let name: string_view = if m.kind == class_member_plan_kind::kMethod {
                FreePrivateName_4(r, kPrivateMethodNames.p(), &raw const (*ret).private_names)
            } else {
                FreePrivateName_6(r, kPrivateFieldNames.p(), &raw const (*ret).private_names)
            };
            if !name.__Cr_empty_const_13357() {
                m.key_kind = class_member_plan_key_kind::kPrivate;
                m.name = name;
                let mut p = PrivateName::new();
                p.name = name;
                p.is_static = m.is_static;
                p.readable = m.kind != class_member_plan_kind::kSetter;
                p.writable =
                    m.kind == class_member_plan_kind::kField || m.kind == class_member_plan_kind::kSetter || pair;
                p.callable = m.kind == class_member_plan_kind::kMethod;
                vector_PrivateName::push_back(&raw mut (*ret).private_names, &raw const p);
            }
        }
        if m.key_kind != class_member_plan_key_kind::kPrivate {
            if Random::Chance(r, Tunable::call(kClassMemberComputedChance.p())) {
                m.key_kind = class_member_plan_key_kind::kComputed;
            } else {
                m.name = if m.kind == class_member_plan_kind::kMethod {
                    RandomMemberMethodName(r)
                } else {
                    RandomMemberPropertyName(r)
                };
            }
        }
        vector_Member::push_back(&raw mut (*ret).members, &raw const m);
        if pair && m.key_kind != class_member_plan_key_kind::kComputed {
            let mut setter = m;
            setter.kind = class_member_plan_kind::kSetter;
            vector_Member::push_back(&raw mut (*ret).members, &raw const setter);
        }
        i = i.wrapping_add(1);
    }
    _plan.forget();
}

pub unsafe fn BuildClassMembers(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    settings: *const ClassMemberSettings,
    plan: *const ClassMemberPlan,
    members: *mut vector_Node_ptr,
) {
    for m in rt::each(
        vector_Member::begin_const(&raw const (*plan).members).__i_,
        vector_Member::end_const(&raw const (*plan).members).__i_,
    ) {
        let member = BuildMember(ctx, cg, settings, plan, m);
        if !member.is_null() {
            vector_Node_ptr::__Cr_push_back_Node_ptr_ref_8e021(members, &raw const member);
        }
    }
}

impl ScopedPrivateNames {
    pub unsafe fn ctor(this: *mut Self, ctx: *mut GenContext, names: *const vector_PrivateName) {
        (*this).ctx_ = ctx;
        vector_PrivateName::ctor(&raw mut (*this).saved_, &raw const (*ctx).syntax.private_names);
        (*this).restored_ = false;
        let mut all = rt::room!(vector_PrivateName);
        vector_PrivateName::ctor(&raw mut all, names);
        let _all = rt::guard(&raw mut all);
        for p in rt::each(
            vector_PrivateName::begin(&raw mut (*this).saved_).__i_,
            vector_PrivateName::end(&raw mut (*this).saved_).__i_,
        ) {
            if none_of_563e(
                vector_PrivateName::begin_const(names),
                vector_PrivateName::end_const(names),
                ScopedPrivateNames_ctor_Lambda { p: p },
            ) {
                let mut outer = *p;
                outer.outer = true;
                vector_PrivateName::push_back(&raw mut all, &raw const outer);
            }
        }
        vector_PrivateName::__Cr_op_assign_vector_PrivateName_ref_26383(
            &raw mut (*(*this).ctx_).syntax.private_names,
            &raw mut all,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrivateNames_ctor_Lambda {
    pub p: *const PrivateName,
}

impl ScopedPrivateNames_ctor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, own: *const PrivateName) -> bool {
        op_eq_i8_char_traits_i8_1((*own).name, (*(*this).p).name)
    }
}

impl ScopedPrivateNames {
    pub unsafe fn dtor(this: *mut Self) {
        Self::Restore(this);
        vector_PrivateName::dtor(&raw mut (*this).saved_);
    }

    pub unsafe fn Restore(this: *mut Self) {
        if !(*this).restored_ {
            vector_PrivateName::__Cr_op_assign_vector_PrivateName_ref_26383(
                &raw mut (*(*this).ctx_).syntax.private_names,
                &raw mut (*this).saved_,
            );
            (*this).restored_ = true;
        }
    }
}

pub static kLiteralSetterChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralSetterChance() {
    Tunable::ctor(
        kLiteralSetterChance.p(),
        string_view { __data_: c"codegen.object.setter_chance".as_ptr(), __size_: 28 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that an object-literal method is a setter".as_ptr(), __size_: 53 },
    );
}

pub static kLiteralComputedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralComputedChance() {
    Tunable::ctor(kLiteralComputedChance.p(), string_view { __data_: c"codegen.object.computed_method_chance".as_ptr(), __size_: 37 }, 0.25, 0.0, 1.0, string_view { __data_: c"probability that an object-literal method or accessor has a computed key (a symbol, a variable or a literal)".as_ptr(), __size_: 108 });
}

pub static kLiteralMethodPoolChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMethodPoolChance() {
    Tunable::ctor(
        kLiteralMethodPoolChance.p(),
        string_view { __data_: c"codegen.object.method_pool_name_chance".as_ptr(), __size_: 38 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an object-literal method takes its name from the method name pool".as_ptr(),
            __size_: 82,
        },
    );
}

pub static kLiteralMethodMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMethodMaxParams() {
    Tunable::ctor(
        kLiteralMethodMaxParams.p(),
        string_view { __data_: c"codegen.object.method_max_params".as_ptr(), __size_: 32 },
        2.0,
        0.0,
        16.0,
        string_view { __data_: c"most parameters of an object-literal method".as_ptr(), __size_: 43 },
    );
}

pub static kLiteralMethodAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMethodAsyncChance() {
    Tunable::ctor(
        kLiteralMethodAsyncChance.p(),
        string_view { __data_: c"codegen.object.method_async_chance".as_ptr(), __size_: 34 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability that an object-literal method is async only".as_ptr(), __size_: 55 },
    );
}

pub static kLiteralMethodGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMethodGeneratorChance() {
    Tunable::ctor(
        kLiteralMethodGeneratorChance.p(),
        string_view { __data_: c"codegen.object.method_generator_chance".as_ptr(), __size_: 38 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability that an object-literal method is a generator only".as_ptr(), __size_: 61 },
    );
}

pub static kLiteralMethodAsyncGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMethodAsyncGeneratorChance() {
    Tunable::ctor(
        kLiteralMethodAsyncGeneratorChance.p(),
        string_view { __data_: c"codegen.object.method_async_generator_chance".as_ptr(), __size_: 44 },
        0.05,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an object-literal method is an async generator".as_ptr(),
            __size_: 63,
        },
    );
}

pub static kLiteralSetterStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralSetterStoreChance() {
    Tunable::ctor(
        kLiteralSetterStoreChance.p(),
        string_view { __data_: c"codegen.object.setter_store_chance".as_ptr(), __size_: 34 },
        0.7,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an object-literal setter stores its argument to a backing property of this"
                .as_ptr(),
            __size_: 91,
        },
    );
}

pub static kLiteralProtoNullChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralProtoNullChance() {
    Tunable::ctor(
        kLiteralProtoNullChance.p(),
        string_view { __data_: c"codegen.object.proto_null_chance".as_ptr(), __size_: 32 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that a __proto__ entry is null".as_ptr(), __size_: 42 },
    );
}

pub static kPrototypeTypes: rt::Const<[JsType; 10]> = rt::Const::new([
    js_type::kObject,
    js_type::kArray,
    js_type::kFunction,
    js_type::kClass,
    js_type::kMap,
    js_type::kSet,
    js_type::kRegExp,
    js_type::kDate,
    js_type::kError,
    js_type::kPromise,
]);

pub unsafe fn LiteralKey(t: *mut Tree, name: string_view, computed: *mut bool) -> *mut Expression {
    *computed = false;
    if string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const name, c"Symbol.".as_ptr()) {
        *computed = true;
        return Member(
            t,
            Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression,
            name.__Cr_substr_usize_usize_const_620df(7, usize::MAX),
        ) as *mut Expression;
    }
    MemberKey(t, name)
}

pub unsafe fn LiteralMethod(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut name: string_view,
    settings: *const LiteralMemberSettings,
) -> *mut Node {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut kind: LiteralMethod_Enum = kMethod;
    if Random::Chance(r, (*settings).getter_chance) {
        kind = kGetter;
    } else if Random::Chance(r, Tunable::call(kLiteralSetterChance.p())) {
        kind = kSetter;
    }
    if kind as i32 == kMethod as i32 && Random::Chance(r, Tunable::call(kLiteralMethodPoolChance.p())) {
        name = RandomMemberMethodName(r);
    }
    let mut computed: bool = false;
    let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kLiteralComputedChance.p())) {
        key = ComputedKey(ctx, cg);
        computed = true;
    } else {
        key = LiteralKey(t, name, &raw mut computed);
    }
    let mut is_async: bool = false;
    let mut is_generator: bool = false;
    if kind as i32 == kMethod as i32 {
        match {
            let mut t_2 = rt::room!([f64; 4]);
            rt::temp!(t_1, vector_f64);
            vector_f64::ctor_initializer_list_f64(
                t_1.p(),
                initializer_list_f64 {
                    __begin_: {
                        t_2 = [
                            Tunable::call(kLiteralMethodAsyncChance.p()),
                            Tunable::call(kLiteralMethodGeneratorChance.p()),
                            Tunable::call(kLiteralMethodAsyncGeneratorChance.p()),
                            1.0 - Tunable::call(kLiteralMethodAsyncChance.p())
                                - Tunable::call(kLiteralMethodGeneratorChance.p())
                                - Tunable::call(kLiteralMethodAsyncGeneratorChance.p()),
                        ];
                        &raw const t_2
                    } as *const f64,
                    __size_: 4,
                },
            );
            Random::Weighted(r, t_1.live())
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
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, is_async, is_generator);
    let _nested = rt::guard(nested);
    (*nested).syntax.in_method = true;
    let mut params = vector_Expression_ptr::new();
    let _params = rt::guard(&raw mut params);
    let mut param = string_view::__Cr_new_41bb1();
    if kind as i32 == kMethod as i32 {
        {
            rt::temp!(t_3, vector_Expression_ptr);
            CodeGen::Parameters(
                t_3.p(),
                cg,
                nested,
                Random::Range(r, 0, Tunable::AsInt(kLiteralMethodMaxParams.p()) as isize) as i32,
                string_view { __data_: c"a".as_ptr(), __size_: 1 },
                std::ptr::null_mut::<vector_string_view>(),
                std::ptr::null_mut::<vector_JsType>(),
            );
            vector_Expression_ptr::op_assign(&raw mut params, t_3.live())
        };
    } else if kind as i32 == kSetter as i32 {
        param = Builder::FreshName((*ctx).builder, string_view { __data_: c"v".as_ptr(), __size_: 1 });
        GenContext::Declare(nested, param, js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        (if kind as i32 == kSetter as i32 { 0i32 } else { 1i32 }).wrapping_add(Random::SmallCount(
            r,
            (*settings).max_extra_statements,
            0.5,
        )),
    );
    let _body = rt::guard(&raw mut body);
    if kind as i32 == kSetter as i32 {
        // A backing property that no accessor of the pools has: the setter
        // cannot call itself.
        if Random::Chance(r, Tunable::call(kLiteralSetterStoreChance.p())) {
            let mut backing = rt::room!(string);
            {
                rt::temp!(t_4, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut backing, c"_".as_ptr(), {
                    string::ctor_string_view_0(
                        t_4.p(),
                        if IsIdentifierName(name) { name } else { string_view { __data_: c"p".as_ptr(), __size_: 1 } },
                        rt::zeroed!(allocator_i8),
                    );
                    t_4.live()
                });
            }
            let _backing = rt::guard(&raw mut backing);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(
                    &raw mut inner,
                    Assign(
                        t,
                        Member(
                            t,
                            This(t) as *mut Expression,
                            Tree::Intern(t, string::to_string_view(&raw const backing)),
                        ) as *mut Expression,
                        Id(t, param) as *mut Expression,
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        }
    } else {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut (Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, (*settings).depth.wrapping_add(1)))
                as *mut Statement),
        );
    }
    let fn_: *mut FunctionExpression = {
        let mut t_6 = rt::room!([string_view; 1]);
        rt::temp!(t_5, vector_string_view);
        rt::temp!(t_7, vector_Statement_ptr);
        Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                if kind as i32 == kSetter as i32 {
                    vector_string_view::ctor_initializer_list_string_view(
                        t_5.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_6 = [param];
                                &raw const t_6
                            } as *const string_view,
                            __size_: 1,
                        },
                    );
                } else {
                    *t_5.p() = vector_string_view::new();
                }
                t_5.live()
            },
            {
                *t_7.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                t_7.live()
            },
            is_async,
            is_generator,
        )
    };
    if kind as i32 == kMethod as i32 {
        vector_Expression_ptr::op_assign(&raw mut (*fn_).base_FunctionData.params, &raw mut params);
    }
    let property = Prop_Expression_ptr(t, key, fn_ as *mut Expression, computed);
    if kind as i32 == kMethod as i32 {
        (*property).method = true;
    } else {
        (*property).property_kind =
            if kind as i32 == kGetter as i32 { property_kind::kGet } else { property_kind::kSet };
    }
    property as *mut Node
}

pub type LiteralMethod_Enum = u32;
pub const kMethod: LiteralMethod_Enum = 0;
pub const kGetter: LiteralMethod_Enum = 1;
pub const kSetter: LiteralMethod_Enum = 2;

pub unsafe fn LiteralPrototype(ctx: *mut GenContext, cg: *mut CodeGen, depth: i32) -> *mut Node {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kLiteralProtoNullChance.p())) {
        value = Null(t) as *mut Expression;
    } else {
        value = CodeGen::Variable(
            cg,
            *(kPrototypeTypes.p() as *const JsType).add(Random::Index(r, size_JsType_10(kPrototypeTypes.p()))),
        ) as *mut Expression;
        if value.is_null() {
            value = CodeGen::Variable(cg, js_type::kObject) as *mut Expression;
        }
        if value.is_null() {
            value = CodeGen::ObjectLiteral(cg, depth.wrapping_add(1));
        }
    }
    Prop(t, string_view { __data_: c"__proto__".as_ptr(), __size_: 9 }, value) as *mut Node
}

// The variable name of `expression`, or "".
pub unsafe fn VariableName(expression: *const Expression) -> string_view {
    let id: *const Identifier = if !expression.is_null() {
        Node::As_Identifier_const(expression as *const Node)
    } else {
        std::ptr::null::<Identifier>()
    };
    if !id.is_null() { (*id).name } else { string_view::__Cr_new_41bb1() }
}

pub unsafe fn RecordKeys(ctx: *mut GenContext, name: string_view, keys: *const vector_KnownKey) {
    if vector_KnownKey::empty(keys) {
        return;
    }
    let recorded: *mut vector_KnownKey = &raw mut (*Builder::RecordInfo((*ctx).builder, name)).keys;
    for key in rt::each(vector_KnownKey::begin_const(keys).__i_, vector_KnownKey::end_const(keys).__i_) {
        AddKnownKey(recorded, key);
    }
}

pub unsafe fn RecordDeclaredKeys(ctx: *mut GenContext, name: string_view, init: *const Expression) {
    if init.is_null() {
        return;
    }
    let t = GenContext::tree(ctx);
    let mut keys = vector_KnownKey::new();
    let _keys = rt::guard(&raw mut keys);
    let object = Node::As_ObjectExpression_const(init as *const Node);
    if !object.is_null() {
        AddObjectLiteralKeys(t, object, &raw mut keys);
    } else {
        let cls = Node::As_ClassExpression_const(init as *const Node);
        if !cls.is_null() {
            AddClassKeys(t, (*cls).base_ClassData.body, &raw mut keys);
        } else {
            let construct = Node::As_NewExpression_const(init as *const Node);
            if !construct.is_null() {
                let callee = VariableName((*construct).callee);
                if !callee.__Cr_empty_const_13357() {
                    let info = Builder::InfoOf((*ctx).builder, callee);
                    if !info.is_null() {
                        AddInstanceKeys(&raw const (*info).keys, &raw mut keys);
                    }
                }
            }
        }
    }
    RecordKeys(ctx, name, &raw const keys);
}

pub unsafe fn RecordClassKeys(ctx: *mut GenContext, name: string_view, statement: *const Statement) {
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let declaration = Node::As_ClassDeclaration_const(statement as *const Node);
    if !declaration.is_null() {
        cls = if declaration.is_null() {
            std::ptr::null::<ClassData>()
        } else {
            &raw const (*declaration).base_ClassData
        };
    } else {
        let variable = Node::As_VariableDeclaration_const(statement as *const Node);
        if !variable.is_null() {
            if vector_VariableDeclarator_ptr::size(&raw const (*variable).declarations) == 1
                && !(**vector_VariableDeclarator_ptr::op_index_const(&raw const (*variable).declarations, 0))
                    .init
                    .is_null()
            {
                let p_ = Node::As_ClassExpression(
                    (**vector_VariableDeclarator_ptr::op_index_const(&raw const (*variable).declarations, 0)).init
                        as *mut Node,
                );
                cls = if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData };
            }
        }
    }
    if cls.is_null() {
        return;
    }
    let mut keys = vector_KnownKey::new();
    let _keys = rt::guard(&raw mut keys);
    AddClassKeys(GenContext::tree(ctx), (*cls).body, &raw mut keys);
    // The members of a known superclass, unless the class replaces them.
    let super_name = VariableName((*cls).super_class);
    if !super_name.__Cr_empty_const_13357() {
        let info = Builder::InfoOf((*ctx).builder, super_name);
        if !info.is_null() {
            let range_1: *const vector_KnownKey = &raw const (*info).keys;
            for key in rt::each(vector_KnownKey::begin_const(range_1).__i_, vector_KnownKey::end_const(range_1).__i_) {
                if none_of___wrap_iter_KnownKey_ptr_Lambda(
                    vector_KnownKey::begin(&raw mut keys),
                    vector_KnownKey::end(&raw mut keys),
                    RecordClassKeys_Lambda { key },
                ) {
                    vector_KnownKey::push_back(&raw mut keys, key);
                }
            }
        }
    }
    RecordKeys(ctx, name, &raw const keys);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordClassKeys_Lambda {
    pub key: *const KnownKey,
}

impl RecordClassKeys_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, own: *const KnownKey) -> bool {
        op_eq_i8_char_traits_i8_1((*own).name, (*(*this).key).name) && (*own).on_instance == (*(*this).key).on_instance
    }
}

pub unsafe fn RecordStore(ctx: *mut GenContext, target: *const Expression, value: *const Expression) {
    let member = Node::As_MemberExpression_const(target as *const Node);
    if member.is_null() {
        return;
    }
    let object = VariableName((*member).object);
    let key = KeyName(GenContext::tree(ctx), (*member).property, (*member).computed);
    if object.__Cr_empty_const_13357() || key.__Cr_empty_const_13357() {
        return;
    }
    {
        let mut t_2 = rt::room!([KnownKey; 1]);
        rt::temp!(t_1, vector_KnownKey);
        vector_KnownKey::ctor(
            t_1.p(),
            initializer_list_KnownKey {
                __begin_: {
                    t_2 = [KnownKey {
                        name: key,
                        type_: Builder::GuessType_Expression_ptr(value),
                        arity: -1,
                        on_instance: false,
                    }];
                    &raw const t_2
                } as *const KnownKey,
                __size_: 1,
            },
        );
        RecordKeys(ctx, object, t_1.live());
    }
}

pub unsafe fn RandomKnownKey(ctx: *mut GenContext, object: *const Expression, methods_only: bool) -> optional_KnownKey {
    let name = VariableName(object);
    if name.__Cr_empty_const_13357() {
        return optional_KnownKey::new(nullopt);
    }
    let info = Builder::InfoOf((*ctx).builder, name);
    if info.is_null() {
        return optional_KnownKey::new(nullopt);
    }
    let mut candidates = vector_const_KnownKey_ptr::new();
    let _candidates = rt::guard(&raw mut candidates);
    let range_1: *const vector_KnownKey = &raw const (*info).keys;
    for key in rt::each(vector_KnownKey::begin_const(range_1).__i_, vector_KnownKey::end_const(range_1).__i_) {
        if !(*key).on_instance && (!methods_only || (*key).arity >= 0) {
            vector_const_KnownKey_ptr::push_back(&raw mut candidates, &mut { key });
        }
    }
    if vector_const_KnownKey_ptr::empty(&raw const candidates) {
        return optional_KnownKey::new(nullopt);
    }
    optional_KnownKey::new_KnownKey_ref_0(*Random::Pick_const_KnownKey_ptr(GenContext::rng(ctx), &raw mut candidates))
}

pub unsafe fn KnownKeyOf(ctx: *mut GenContext, target: *const Expression) -> optional_KnownKey {
    let member = Node::As_MemberExpression_const(target as *const Node);
    if member.is_null() {
        return optional_KnownKey::new(nullopt);
    }
    let object = VariableName((*member).object);
    let key = KeyName(GenContext::tree(ctx), (*member).property, (*member).computed);
    if object.__Cr_empty_const_13357() || key.__Cr_empty_const_13357() {
        return optional_KnownKey::new(nullopt);
    }
    let info = Builder::InfoOf((*ctx).builder, object);
    if info.is_null() {
        return optional_KnownKey::new(nullopt);
    }
    let range_1: *const vector_KnownKey = &raw const (*info).keys;
    for known in rt::each(vector_KnownKey::begin_const(range_1).__i_, vector_KnownKey::end_const(range_1).__i_) {
        if !(*known).on_instance && op_eq_i8_char_traits_i8_1((*known).name, key) {
            return optional_KnownKey::new_KnownKey_ref_0(known);
        }
    }
    optional_KnownKey::new(nullopt)
}

pub static kPrivateAccessThisChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessThisChance() {
    Tunable::ctor(
        kPrivateAccessThisChance.p(),
        string_view { __data_: c"generators.PrivateAccess.this_chance".as_ptr(), __size_: 36 },
        0.75,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the receiver is this when this has the private name".as_ptr(),
            __size_: 68,
        },
    );
}

pub static kPrivateAccessGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessGuardChance() {
    Tunable::ctor(
        kPrivateAccessGuardChance.p(),
        string_view { __data_: c"generators.PrivateAccess.guard_chance".as_ptr(), __size_: 37 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that an access on this is in a try block too".as_ptr(), __size_: 56 },
    );
}

pub static kPrivateAccessBrandCheckChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessBrandCheckChance() {
    Tunable::ctor(
        kPrivateAccessBrandCheckChance.p(),
        string_view { __data_: c"generators.PrivateAccess.brand_check_chance".as_ptr(), __size_: 43 },
        0.15,
        0.0,
        1.0,
        string_view { __data_: c"probability of a brand check (#x in o) instead of an access".as_ptr(), __size_: 59 },
    );
}

pub static kPrivateAccessOptionalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessOptionalChance() {
    Tunable::ctor(
        kPrivateAccessOptionalChance.p(),
        string_view { __data_: c"generators.PrivateAccess.optional_chance".as_ptr(), __size_: 40 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that a load is an optional chain (o?.#x)".as_ptr(), __size_: 52 },
    );
}

pub static kPrivateAccessUpdateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessUpdateChance() {
    Tunable::ctor(
        kPrivateAccessUpdateChance.p(),
        string_view { __data_: c"generators.PrivateAccess.update_chance".as_ptr(), __size_: 38 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a store to a readable name is a compound assignment or an increment".as_ptr(),
            __size_: 84,
        },
    );
}

pub static kPrivateAccessMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPrivateAccessMaxArgs() {
    Tunable::ctor(
        kPrivateAccessMaxArgs.p(),
        string_view { __data_: c"generators.PrivateAccess.max_args".as_ptr(), __size_: 33 },
        3.0,
        0.0,
        16.0,
        string_view { __data_: c"most arguments of a private method call".as_ptr(), __size_: 39 },
    );
}

pub unsafe fn GenPrivateAccess(ctx: *mut GenContext, cg: *mut CodeGen, mut out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    if vector_PrivateName::empty(&raw const (*ctx).syntax.private_names) {
        return false;
    }
    let name = *Random::Pick_PrivateName(r, &raw mut (*ctx).syntax.private_names);
    let s: *const Builder_Context = &raw const (*ctx).syntax;
    // `this` before super() in a derived constructor is a ReferenceError.
    let this_usable: bool = (*s).has_this && (*s).class_this && !((*s).in_constructor && (*s).has_super_class);
    let this_fits: bool = this_usable && !name.outer && name.is_static == (*s).static_member;
    let guarded = GenPrivateAccess_Lambda { out: &raw mut out, t: &raw mut t };
    if Random::Chance(r, Tunable::call(kPrivateAccessBrandCheckChance.p())) {
        // `#x in o` throws only if o is not an object.
        let on_this: bool = this_usable && Random::Coin(r);
        let object: *mut Expression = if on_this { This(t) as *mut Expression } else { CodeGen::ObjectLike(cg) };
        let check = Binary(t, binary_op::kIn, PrivateId(t, name.name) as *mut Expression, object) as *mut Expression;
        if on_this {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                out,
                &mut CodeGen::Declare(cg, check, js_type::kBoolean, string_view { __data_: c"b".as_ptr(), __size_: 1 }),
            );
        } else {
            {
                let mut range_1 = rt::room!(vector_Statement_ptr);
                CodeGen::DeclareGuarded(
                    &raw mut range_1,
                    cg,
                    check,
                    js_type::kBoolean,
                    string_view { __data_: c"b".as_ptr(), __size_: 1 },
                );
                let ___range3 = rt::guard(&raw mut range_1);
                for st in rt::values(
                    vector_Statement_ptr::begin(&raw mut range_1).__i_,
                    vector_Statement_ptr::end(&raw mut range_1).__i_,
                ) {
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const st);
                }
            }
        }
        return true;
    }
    let on_this: bool = this_fits && Random::Chance(r, Tunable::call(kPrivateAccessThisChance.p()));
    let receiver: *mut Expression = if on_this { This(t) as *mut Expression } else { CodeGen::ObjectLike(cg) };
    let guard: bool = !on_this || Random::Chance(r, Tunable::call(kPrivateAccessGuardChance.p()));
    // Choose an operation that the kind of the name allows.
    let mut ops = vector_i32::new();
    let _ops = rt::guard(&raw mut ops);
    if name.readable {
        vector_i32::__Cr_push_back_i32_ref_f0add(&raw mut ops, &mut 0);
    }
    if name.writable {
        vector_i32::__Cr_push_back_i32_ref_f0add(&raw mut ops, &mut 1);
    }
    if name.callable {
        vector_i32::__Cr_push_back_i32_ref_f0add(&raw mut ops, &mut 2);
        vector_i32::__Cr_push_back_i32_ref_f0add(&raw mut ops, &mut 2);
    }
    if vector_i32::empty(&raw const ops) {
        return false;
    }
    match *Random::Pick_i32(r, &raw mut ops) {
        0 => {
            let mut load = PrivateMember(t, receiver, name.name) as *mut Expression;
            if Random::Chance(r, Tunable::call(kPrivateAccessOptionalChance.p())) {
                (*Node::Cast_MemberExpression(load as *mut Node)).optional = true;
                load = Chain(t, load) as *mut Expression;
            }
            if guard {
                {
                    let mut range_2 = rt::room!(vector_Statement_ptr);
                    CodeGen::DeclareGuarded(
                        &raw mut range_2,
                        cg,
                        load,
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    );
                    let ___range4 = rt::guard(&raw mut range_2);
                    for st in rt::values(
                        vector_Statement_ptr::begin(&raw mut range_2).__i_,
                        vector_Statement_ptr::end(&raw mut range_2).__i_,
                    ) {
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const st);
                    }
                }
            } else {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    out,
                    &mut CodeGen::Declare(
                        cg,
                        load,
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    ),
                );
            }
            true
        }
        1 => {
            let target = PrivateMember(t, receiver, name.name) as *mut Expression;
            let mut store: *mut Expression = std::ptr::null_mut::<Expression>();
            if name.readable && Random::Chance(r, Tunable::call(kPrivateAccessUpdateChance.p())) {
                store = if Random::Coin(r) {
                    Update(
                        t,
                        if Random::Coin(r) { update_op::kIncrement } else { update_op::kDecrement },
                        Random::Coin(r),
                        target,
                    ) as *mut Expression
                } else {
                    Assign(t, target, CodeGen::Value(cg, js_type::kNumber, 0), CodeGen::RandomCompoundAssignOp(r))
                        as *mut Expression
                };
            } else {
                store =
                    Assign(t, target, CodeGen::Value(cg, js_type::kUnknown, 0), assign_op::kAssign) as *mut Expression;
            }
            GenPrivateAccess_Lambda::call(&raw const guarded, CodeGen::Stmt(cg, store), guard);
            true
        }
        _ => {
            let call: *mut Expression = {
                rt::temp!(t_1, vector_Expression_ptr);
                Call(t, PrivateMember(t, receiver, name.name) as *mut Expression, {
                    CodeGen::Arguments_i32(t_1.p(), cg, 0, Tunable::AsInt(kPrivateAccessMaxArgs.p()));
                    t_1.live()
                }) as *mut Expression
            };
            if guard {
                {
                    let mut range_3 = rt::room!(vector_Statement_ptr);
                    CodeGen::DeclareGuarded(
                        &raw mut range_3,
                        cg,
                        call,
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    );
                    let ___range4_2 = rt::guard(&raw mut range_3);
                    for st in rt::values(
                        vector_Statement_ptr::begin(&raw mut range_3).__i_,
                        vector_Statement_ptr::end(&raw mut range_3).__i_,
                    ) {
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const st);
                    }
                }
            } else {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    out,
                    &mut CodeGen::Declare(
                        cg,
                        call,
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    ),
                );
            }
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenPrivateAccess_Lambda {
    pub out: *mut *mut vector_Statement_ptr,
    pub t: *mut *mut Tree,
}

impl GenPrivateAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, statement: *mut Statement, guard: bool) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_3, vector_Statement_ptr);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                *(*this).out,
                &mut if guard {
                    Try(
                        *(*this).t,
                        {
                            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                                t_1.p(),
                                initializer_list_Statement_ptr {
                                    __begin_: {
                                        t_2 = [statement];
                                        &raw const t_2
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        string_view { __data_: c"e".as_ptr(), __size_: 1 },
                        {
                            *t_3.p() = vector_Statement_ptr::new();
                            t_3.live()
                        },
                        std::ptr::null_mut::<vector_Statement_ptr>(),
                    ) as *mut Statement
                } else {
                    statement
                },
            );
        }
    }
}

pub static kSuperAccessLoadWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessLoadWeight() {
    Tunable::ctor(
        kSuperAccessLoadWeight.p(),
        string_view { __data_: c"generators.SuperAccess.load_weight".as_ptr(), __size_: 34 },
        4.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of super.p and super[k] loads".as_ptr(), __size_: 45 },
    );
}

pub static kSuperAccessStoreWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessStoreWeight() {
    Tunable::ctor(
        kSuperAccessStoreWeight.p(),
        string_view { __data_: c"generators.SuperAccess.store_weight".as_ptr(), __size_: 35 },
        4.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of super.p = v and super[k] = v stores".as_ptr(), __size_: 54 },
    );
}

pub static kSuperAccessUpdateWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessUpdateWeight() {
    Tunable::ctor(
        kSuperAccessUpdateWeight.p(),
        string_view { __data_: c"generators.SuperAccess.update_weight".as_ptr(), __size_: 36 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of super.p op= v updates".as_ptr(), __size_: 40 },
    );
}

pub static kSuperAccessCallWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessCallWeight() {
    Tunable::ctor(
        kSuperAccessCallWeight.p(),
        string_view { __data_: c"generators.SuperAccess.call_weight".as_ptr(), __size_: 34 },
        2.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of super.m(...) calls".as_ptr(), __size_: 37 },
    );
}

pub static kSuperAccessComputedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessComputedChance() {
    Tunable::ctor(
        kSuperAccessComputedChance.p(),
        string_view { __data_: c"generators.SuperAccess.computed_chance".as_ptr(), __size_: 38 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a load or a store has a computed key (super[k])".as_ptr(),
            __size_: 64,
        },
    );
}

pub static kSuperAccessVariableKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessVariableKeyChance() {
    Tunable::ctor(
        kSuperAccessVariableKeyChance.p(),
        string_view { __data_: c"generators.SuperAccess.variable_key_chance".as_ptr(), __size_: 42 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a computed key is a visible variable rather than a key literal".as_ptr(),
            __size_: 79,
        },
    );
}

pub static kSuperAccessMethodNameChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessMethodNameChance() {
    Tunable::ctor(
        kSuperAccessMethodNameChance.p(),
        string_view { __data_: c"generators.SuperAccess.method_name_chance".as_ptr(), __size_: 41 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a load or a store uses a method name of the pool rather than a property name"
                .as_ptr(),
            __size_: 93,
        },
    );
}

pub static kSuperAccessCommonMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessCommonMethodChance() {
    Tunable::ctor(kSuperAccessCommonMethodChance.p(), string_view { __data_: c"generators.SuperAccess.common_method_chance".as_ptr(), __size_: 43 }, 0.5, 0.0, 1.0, string_view { __data_: c"probability that a call uses a method that every object has, rather than a method name of the pool in a try block".as_ptr(), __size_: 113 });
}

pub static kSuperAccessMaxArgs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessMaxArgs() {
    Tunable::ctor(
        kSuperAccessMaxArgs.p(),
        string_view { __data_: c"generators.SuperAccess.max_args".as_ptr(), __size_: 31 },
        3.0,
        0.0,
        16.0,
        string_view { __data_: c"most arguments of a super method call".as_ptr(), __size_: 37 },
    );
}

pub static kSuperAccessDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSuperAccessDeclareChance() {
    Tunable::ctor(
        kSuperAccessDeclareChance.p(),
        string_view { __data_: c"generators.SuperAccess.declare_chance".as_ptr(), __size_: 37 },
        0.6,
        0.0,
        1.0,
        string_view { __data_: c"probability that the result of a call is bound to a variable".as_ptr(), __size_: 60 },
    );
}

// The methods of Object.prototype: every super chain ends there, unless a
// prototype is null. Their arities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonMethod {
    pub name: string_view,
    pub arity: i32,
}

pub static kCommonMethods: rt::Const<[CommonMethod; 6]> = rt::Const::new([
    CommonMethod { name: string_view { __data_: c"toString".as_ptr(), __size_: 8 }, arity: 0 },
    CommonMethod { name: string_view { __data_: c"valueOf".as_ptr(), __size_: 7 }, arity: 0 },
    CommonMethod { name: string_view { __data_: c"toLocaleString".as_ptr(), __size_: 14 }, arity: 0 },
    CommonMethod { name: string_view { __data_: c"hasOwnProperty".as_ptr(), __size_: 14 }, arity: 1 },
    CommonMethod { name: string_view { __data_: c"isPrototypeOf".as_ptr(), __size_: 13 }, arity: 1 },
    CommonMethod { name: string_view { __data_: c"propertyIsEnumerable".as_ptr(), __size_: 20 }, arity: 1 },
]);

// `super.<name>` or `super[key]`.
pub unsafe fn SuperMember(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::Chance(r, Tunable::call(kSuperAccessComputedChance.p())) {
        let mut key: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::Chance(r, Tunable::call(kSuperAccessVariableKeyChance.p())) {
            key = CodeGen::Variable(cg, js_type::kUnknown) as *mut Expression;
        }
        if key.is_null() {
            key = CodeGen::Key(cg);
        }
        return Index(t, Tree::New_Super(t, -1, -1) as *mut Expression, key) as *mut Expression;
    }
    let name: string_view = if Random::Chance(r, Tunable::call(kSuperAccessMethodNameChance.p())) {
        RandomMemberMethodName(r)
    } else {
        RandomMemberPropertyName(r)
    };
    CodeGen::Property_string_view(cg, Tree::New_Super(t, -1, -1) as *mut Expression, name)
}

pub unsafe fn SuperMethodCall(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let common = Random::Chance(r, Tunable::call(kSuperAccessCommonMethodChance.p()));
    let mut name = string_view::__Cr_new_41bb1();
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    if common {
        let method: *const CommonMethod =
            (kCommonMethods.p() as *const CommonMethod).add(Random::Index(r, size_CommonMethod_6(kCommonMethods.p())));
        name = (*method).name;
        let mut i: i32 = 0;
        while i < (*method).arity {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut CodeGen::Value(cg, js_type::kUnknown, 1),
            );
            i = i.wrapping_add(1);
        }
    } else {
        name = RandomMemberMethodName(r);
        {
            rt::temp!(t_1, vector_Expression_ptr);
            CodeGen::Arguments_i32(t_1.p(), cg, 0, Tunable::AsInt(kSuperAccessMaxArgs.p()));
            vector_Expression_ptr::op_assign(&raw mut args, t_1.live())
        };
    }
    let call = Call(
        t,
        CodeGen::Property_string_view(cg, Tree::New_Super(t, -1, -1) as *mut Expression, name),
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
    ) as *mut Expression;
    // Before super() in a derived constructor, the call throws too.
    if !common || ((*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class) {
        {
            let mut range_1 = rt::room!(vector_Statement_ptr);
            CodeGen::DeclareGuarded(
                &raw mut range_1,
                cg,
                call,
                js_type::kUnknown,
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            );
            let ___range2 = rt::guard(&raw mut range_1);
            for s in rt::values(
                vector_Statement_ptr::begin(&raw mut range_1).__i_,
                vector_Statement_ptr::end(&raw mut range_1).__i_,
            ) {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const s);
            }
        }
    } else if Random::Chance(r, Tunable::call(kSuperAccessDeclareChance.p())) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            out,
            &mut CodeGen::Declare(cg, call, js_type::kUnknown, string_view { __data_: c"v".as_ptr(), __size_: 1 }),
        );
    } else {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(out, &mut CodeGen::Stmt(cg, call));
    }
}

pub unsafe fn GenSuperAccess(ctx: *mut GenContext, cg: *mut CodeGen, mut out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    if !(*ctx).syntax.in_method {
        return false;
    }
    // In a derived constructor, code before super() cannot use `super.x`:
    // the access reads `this`. Such code goes into a try block.
    let guard: bool = (*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class;
    let statement = GenSuperAccess_Lambda { cg, out: &raw mut out, guard: &raw const guard, t: &raw mut t };
    match {
        let mut t_2 = rt::room!([f64; 4]);
        rt::temp!(t_1, vector_f64);
        vector_f64::ctor_initializer_list_f64(
            t_1.p(),
            initializer_list_f64 {
                __begin_: {
                    t_2 = [
                        Tunable::call(kSuperAccessLoadWeight.p()),
                        Tunable::call(kSuperAccessStoreWeight.p()),
                        Tunable::call(kSuperAccessUpdateWeight.p()),
                        Tunable::call(kSuperAccessCallWeight.p()),
                    ];
                    &raw const t_2
                } as *const f64,
                __size_: 4,
            },
        );
        Random::Weighted(r, t_1.live())
    } {
        0 => {
            if guard {
                {
                    let mut range_1 = rt::room!(vector_Statement_ptr);
                    CodeGen::DeclareGuarded(
                        &raw mut range_1,
                        cg,
                        SuperMember(ctx, cg),
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    );
                    let ___range3 = rt::guard(&raw mut range_1);
                    for s in rt::values(
                        vector_Statement_ptr::begin(&raw mut range_1).__i_,
                        vector_Statement_ptr::end(&raw mut range_1).__i_,
                    ) {
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const s);
                    }
                }
            } else {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    out,
                    &mut CodeGen::Declare(
                        cg,
                        SuperMember(ctx, cg),
                        js_type::kUnknown,
                        string_view { __data_: c"v".as_ptr(), __size_: 1 },
                    ),
                );
            }
            true
        }
        1 => {
            // Sets the property on `this` unless a setter of the superclass
            // takes the value.
            GenSuperAccess_Lambda::call(
                &raw const statement,
                Assign(t, SuperMember(ctx, cg), CodeGen::Value(cg, js_type::kUnknown, 0), assign_op::kAssign)
                    as *mut Expression,
            );
            true
        }
        2 => {
            // Fuzzilli updates with a number.
            let target = CodeGen::Property_string_view(
                cg,
                Tree::New_Super(t, -1, -1) as *mut Expression,
                RandomMemberPropertyName(r),
            );
            GenSuperAccess_Lambda::call(
                &raw const statement,
                Assign(t, target, CodeGen::Value(cg, js_type::kNumber, 0), CodeGen::RandomCompoundAssignOp(r))
                    as *mut Expression,
            );
            true
        }
        _ => {
            SuperMethodCall(ctx, cg, out);
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenSuperAccess_Lambda {
    pub cg: *mut CodeGen,
    pub out: *mut *mut vector_Statement_ptr,
    pub guard: *const bool,
    pub t: *mut *mut Tree,
}

impl GenSuperAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, e: *mut Expression) {
        let s = CodeGen::Stmt((*this).cg, e);
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_3, vector_Statement_ptr);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                *(*this).out,
                &mut if *(*this).guard {
                    Try(
                        *(*this).t,
                        {
                            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                                t_1.p(),
                                initializer_list_Statement_ptr {
                                    __begin_: {
                                        t_2 = [s];
                                        &raw const t_2
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                        string_view { __data_: c"e".as_ptr(), __size_: 1 },
                        {
                            *t_3.p() = vector_Statement_ptr::new();
                            t_3.live()
                        },
                        std::ptr::null_mut::<vector_Statement_ptr>(),
                    ) as *mut Statement
                } else {
                    s
                },
            );
        }
    }
}

pub static kClassMemberStaticChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberStaticChance() {
    Tunable::ctor(
        kClassMemberStaticChance.p(),
        string_view { __data_: c"generators.ClassMember.static_chance".as_ptr(), __size_: 36 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that the new member is static".as_ptr(), __size_: 41 },
    );
}

pub static kClassMemberMethodMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberMethodMaxParams() {
    Tunable::ctor(
        kClassMemberMethodMaxParams.p(),
        string_view { __data_: c"generators.ClassMember.method_max_params".as_ptr(), __size_: 40 },
        2.0,
        0.0,
        16.0,
        string_view { __data_: c"most parameters of a new method".as_ptr(), __size_: 31 },
    );
}

pub static kClassMemberMethodMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberMethodMaxStatements() {
    Tunable::ctor(
        kClassMemberMethodMaxStatements.p(),
        string_view { __data_: c"generators.ClassMember.method_max_statements".as_ptr(), __size_: 44 },
        3.0,
        1.0,
        64.0,
        string_view { __data_: c"most statements in the body of a new method before its return".as_ptr(), __size_: 61 },
    );
}

pub static kClassMemberAsyncChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberAsyncChance() {
    Tunable::ctor(
        kClassMemberAsyncChance.p(),
        string_view { __data_: c"generators.ClassMember.async_chance".as_ptr(), __size_: 35 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that a new method is async".as_ptr(), __size_: 38 },
    );
}

pub static kClassMemberGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberGeneratorChance() {
    Tunable::ctor(
        kClassMemberGeneratorChance.p(),
        string_view { __data_: c"generators.ClassMember.generator_chance".as_ptr(), __size_: 39 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that a new method is a generator".as_ptr(), __size_: 44 },
    );
}

pub static kClassMemberThisStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberThisStoreChance() {
    Tunable::ctor(
        kClassMemberThisStoreChance.p(),
        string_view { __data_: c"generators.ClassMember.this_store_chance".as_ptr(), __size_: 40 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that a new method stores to a property of this".as_ptr(), __size_: 58 },
    );
}

pub static kClassMemberSuperCallChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kClassMemberSuperCallChance() {
    Tunable::ctor(
        kClassMemberSuperCallChance.p(),
        string_view { __data_: c"generators.ClassMember.super_call_chance".as_ptr(), __size_: 40 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a new method of a derived class calls a super method".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kLiteralMemberPropertyWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberPropertyWeight() {
    Tunable::ctor(
        kLiteralMemberPropertyWeight.p(),
        string_view { __data_: c"generators.LiteralMember.property_weight".as_ptr(), __size_: 40 },
        4.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a plain property".as_ptr(), __size_: 35 },
    );
}

pub static kLiteralMemberMethodWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberMethodWeight() {
    Tunable::ctor(
        kLiteralMemberMethodWeight.p(),
        string_view { __data_: c"generators.LiteralMember.method_weight".as_ptr(), __size_: 38 },
        3.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a method or an accessor".as_ptr(), __size_: 42 },
    );
}

pub static kLiteralMemberComputedWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberComputedWeight() {
    Tunable::ctor(
        kLiteralMemberComputedWeight.p(),
        string_view { __data_: c"generators.LiteralMember.computed_weight".as_ptr(), __size_: 40 },
        1.0,
        0.0,
        1e02,
        string_view {
            __data_: c"relative weight of a property with a visible variable as computed key".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kLiteralMemberSpreadWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberSpreadWeight() {
    Tunable::ctor(
        kLiteralMemberSpreadWeight.p(),
        string_view { __data_: c"generators.LiteralMember.spread_weight".as_ptr(), __size_: 38 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a spread of a visible object".as_ptr(), __size_: 47 },
    );
}

pub static kLiteralMemberProtoWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberProtoWeight() {
    Tunable::ctor(
        kLiteralMemberProtoWeight.p(),
        string_view { __data_: c"generators.LiteralMember.proto_weight".as_ptr(), __size_: 37 },
        1.0,
        0.0,
        1e02,
        string_view { __data_: c"relative weight of a __proto__ entry, if the literal has none".as_ptr(), __size_: 61 },
    );
}

pub static kLiteralMemberGetterChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberGetterChance() {
    Tunable::ctor(
        kLiteralMemberGetterChance.p(),
        string_view { __data_: c"generators.LiteralMember.getter_chance".as_ptr(), __size_: 38 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that a new method is a getter".as_ptr(), __size_: 41 },
    );
}

pub static kLiteralMemberMaxExtraStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralMemberMaxExtraStatements() {
    Tunable::ctor(
        kLiteralMemberMaxExtraStatements.p(),
        string_view { __data_: c"generators.LiteralMember.max_extra_statements".as_ptr(), __size_: 45 },
        2.0,
        0.0,
        64.0,
        string_view { __data_: c"most statements a new method gets beyond its first one".as_ptr(), __size_: 54 },
    );
}

pub unsafe fn GenClassMember(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    if (*ctx).member_owner.is_null() || !(*(*ctx).member_owner).Is_ClassBody() || (*ctx).member_out.is_null() {
        return false;
    }
    let cls = Builder::ParentOf((*ctx).builder, (*ctx).member_owner);
    let data = if !cls.is_null() { fast_AsClassData_Node_ptr_755c8(cls) } else { std::ptr::null_mut::<ClassData>() }
        as *const ClassData;
    let mut settings = ClassMemberSettings::new();
    settings.count = 1;
    settings.has_super_class = !data.is_null() && !(*data).super_class.is_null();
    settings.static_chance = Tunable::call(kClassMemberStaticChance.p());
    settings.method_async_chance = Tunable::call(kClassMemberAsyncChance.p());
    settings.method_generator_chance = Tunable::call(kClassMemberGeneratorChance.p());
    settings.method_max_params = Tunable::AsInt(kClassMemberMethodMaxParams.p());
    settings.method_max_statements = Tunable::AsInt(kClassMemberMethodMaxStatements.p());
    settings.method_this_store_chance = Tunable::call(kClassMemberThisStoreChance.p());
    settings.super_call_chance = Tunable::call(kClassMemberSuperCallChance.p());
    let mut plan = rt::room!(ClassMemberPlan);
    PlanClassMembers(&raw mut plan, ctx, cg, &raw const settings);
    let _plan = rt::guard(&raw mut plan);
    // A private name that the class declares already gets a public name: a
    // second declaration is an early error.
    for m in rt::each(vector_Member::begin(&raw mut plan.members).__i_, vector_Member::end(&raw mut plan.members).__i_)
    {
        if (*m).key_kind != class_member_plan_key_kind::kPrivate {
            continue;
        }
        let taken = any_of_166b(
            vector_PrivateName::begin(&raw mut (*ctx).syntax.private_names),
            vector_PrivateName::end(&raw mut (*ctx).syntax.private_names),
            GenClassMember_Lambda_1120 { m },
        );
        if taken {
            vector_PrivateName::erase(
                &raw mut plan.private_names,
                __wrap_iter_const_PrivateName_ptr::new_PrivateName_ptr_0(remove_if_e55b(
                    vector_PrivateName::begin(&raw mut plan.private_names),
                    vector_PrivateName::end(&raw mut plan.private_names),
                    GenClassMember_Lambda_1125 { m },
                )),
                __wrap_iter_const_PrivateName_ptr::new_PrivateName_ptr_0(vector_PrivateName::end(
                    &raw mut plan.private_names,
                )),
            );
            (*m).key_kind = class_member_plan_key_kind::kName;
            (*m).name = if (*m).kind == class_member_plan_kind::kMethod {
                RandomMemberMethodName(GenContext::rng(ctx))
            } else {
                RandomMemberPropertyName(GenContext::rng(ctx))
            };
        }
    }
    let mut private_names = rt::room!(ScopedPrivateNames);
    ScopedPrivateNames::ctor(&raw mut private_names, ctx, &raw const plan.private_names);
    let _private_names = rt::guard(&raw mut private_names);
    let before = vector_Node_ptr::size((*ctx).member_out);
    BuildClassMembers(ctx, cg, &raw const settings, &raw const plan, (*ctx).member_out);
    vector_Node_ptr::size((*ctx).member_out) > before
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenClassMember_Lambda_1120 {
    pub m: *mut ClassMemberPlan_Member,
}

impl GenClassMember_Lambda_1120 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool {
        !(*p).outer && op_eq_i8_char_traits_i8_1((*p).name, (*(*this).m).name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenClassMember_Lambda_1125 {
    pub m: *mut ClassMemberPlan_Member,
}

impl GenClassMember_Lambda_1125 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool {
        op_eq_i8_char_traits_i8_1((*p).name, (*(*this).m).name)
    }
}

pub unsafe fn GenLiteralMember(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    if (*ctx).member_owner.is_null() || !(*(*ctx).member_owner).Is_ObjectExpression() || (*ctx).member_out.is_null() {
        return false;
    }
    let r: *mut Random = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let object = Node::Cast_ObjectExpression((*ctx).member_owner) as *const ObjectExpression;
    let mut has_proto: bool = false;
    let range_1: *const vector_Node_ptr = &raw const (*object).properties;
    let mut begin_1 = vector_Node_ptr::begin_const(range_1);
    let end_1 = vector_Node_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let property = Node::As_Property_const(node);
        if !property.is_null()
            && !(*property).computed
            && (*property).property_kind == property_kind::kInit
            && !(*property).method
            && !(*property).shorthand
            && op_eq_i8_char_traits_i8_1(
                KeyName(t, (*property).key, false),
                string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
            )
        {
            has_proto = true;
        }
        __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
    let mut member: *mut Node = std::ptr::null_mut::<Node>();
    match {
        let mut t_2 = rt::room!([f64; 5]);
        rt::temp!(t_1, vector_f64);
        vector_f64::ctor_initializer_list_f64(
            t_1.p(),
            initializer_list_f64 {
                __begin_: {
                    t_2 = [
                        Tunable::call(kLiteralMemberPropertyWeight.p()),
                        Tunable::call(kLiteralMemberMethodWeight.p()),
                        Tunable::call(kLiteralMemberComputedWeight.p()),
                        Tunable::call(kLiteralMemberSpreadWeight.p()),
                        if has_proto { 0.0 } else { Tunable::call(kLiteralMemberProtoWeight.p()) },
                    ];
                    &raw const t_2
                } as *const f64,
                __size_: 5,
            },
        );
        Random::Weighted(r, t_1.live())
    } {
        0 => {
            let mut computed: bool = false;
            let key = LiteralKey(t, CodeGen::PropertyName(cg), &raw mut computed);
            if !computed
                && op_eq_i8_char_traits_i8_1(
                    KeyName(t, key, false),
                    string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
                )
            {
                return false;
            }
            member = Prop_Expression_ptr(t, key, CodeGen::Value(cg, js_type::kUnknown, 1), computed) as *mut Node;
        }
        1 => {
            let mut settings = LiteralMemberSettings::new();
            settings.depth = 1;
            settings.getter_chance = Tunable::call(kLiteralMemberGetterChance.p());
            settings.max_extra_statements = Tunable::AsInt(kLiteralMemberMaxExtraStatements.p());
            member = LiteralMethod(ctx, cg, RandomMemberPropertyName(r), &raw const settings);
        }
        2 => {
            let key = CodeGen::Variable(cg, js_type::kUnknown);
            if key.is_null() {
                return false;
            }
            member = Prop_Expression_ptr(t, key as *mut Expression, CodeGen::Value(cg, js_type::kUnknown, 1), true)
                as *mut Node;
        }
        3 => {
            let source = CodeGen::Variable(cg, js_type::kObject);
            if source.is_null() {
                return false;
            }
            member = &raw mut (*Spread(t, source as *mut Expression)).base.base;
        }
        _ => {
            member = LiteralPrototype(ctx, cg, 1);
        }
    }
    vector_Node_ptr::__Cr_push_back_Node_ptr_ref_8e021((*ctx).member_out, &raw const member);
    true
}

// The settings of ClassDecl that its member list uses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberSettings {
    pub count: i32,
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

// The plan of the member list of a new class: its kinds and keys. The
// private names are known before any body exists, so that the constructor,
// the methods and the static block can all use them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberPlan {
    pub members: vector_Member,
    // The private names that the class declares.
    pub private_names: vector_PrivateName,
}

impl rt::Destroy for ClassMemberPlan {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassMemberPlan) { ClassMemberPlan::dtor(this) }
}

impl ClassMemberPlan {
    #[inline]
    pub unsafe fn new() -> Self { Self { members: vector_Member::new(), private_names: vector_PrivateName::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_PrivateName::dtor(&raw mut (*this).private_names);
        vector_Member::dtor(&raw mut (*this).members);
    }
}

pub type ClassMemberPlan_Kind = i32;
pub mod class_member_plan_kind {
    pub const kField: i32 = 0;
    pub const kMethod: i32 = 1;
    pub const kGetter: i32 = 2;
    pub const kSetter: i32 = 3;
}

pub type ClassMemberPlan_KeyKind = i32;
pub mod class_member_plan_key_kind {
    pub const kName: i32 = 0;
    pub const kPrivate: i32 = 1;
    pub const kComputed: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassMemberPlan_Member {
    pub kind: ClassMemberPlan_Kind,
    pub key_kind: ClassMemberPlan_KeyKind,
    pub is_static: bool,
    pub name: string_view,
}

impl ClassMemberPlan_Member {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: class_member_plan_kind::kField,
            key_kind: class_member_plan_key_kind::kName,
            is_static: false,
            name: string_view::__Cr_new_41bb1(),
        }
    }
}

// Adds the private names of a class to ctx.syntax.private_names while the
// class body is generated, and restores the previous list at the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrivateNames {
    pub ctx_: *mut GenContext,
    pub saved_: vector_PrivateName,
    pub restored_: bool,
}

impl rt::Destroy for ScopedPrivateNames {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedPrivateNames) { ScopedPrivateNames::dtor(this) }
}

// The settings of CodeGen::ObjectLiteral that its methods use.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralMemberSettings {
    pub depth: i32,
    pub getter_chance: f64,
    pub max_extra_statements: i32,
}

impl LiteralMemberSettings {
    #[inline]
    pub unsafe fn new() -> Self { Self { depth: 0, getter_chance: 0.0, max_extra_statements: 0 } }
}
