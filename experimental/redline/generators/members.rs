// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/members.cc, experimental/redline/generators/members.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::{ast_builder, builder};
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
    Identifier, MemberExpression, MethodDefinition, MethodKind, NewExpression, Node, ObjectExpression, Property,
    PropertyKind, Statement, Super, UpdateOp, VariableDeclaration, as_class_data,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::GenContext;
use crate::imports::strtod;
use crate::lib::algorithm::{all_of_wrap_iter, any_of, none_of, remove_if_3};
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, size_array_3};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{
    VectorClassMemberPlanMember, VectorExpressionPtrAllocator, VectorF64Allocator, VectorI32Allocator, VectorJsType,
    VectorKnownKeyAllocator, VectorKnownKeyPtrAllocator, VectorNodePtrAllocator, VectorPrivateNameAllocator,
    VectorPrivateNamePtrAllocator, VectorStatementPtrAllocator, VectorStringViewAllocator, VectorVariableDeclarator,
};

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
    pub members: VectorClassMemberPlanMember,
    /// The private names that the class declares.
    pub private_names: VectorPrivateNameAllocator,
}

impl ClassMemberPlan {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { members: VectorClassMemberPlanMember::new(), private_names: VectorPrivateNameAllocator::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorPrivateNameAllocator::destroy(&raw mut (*this).private_names);
        VectorClassMemberPlanMember::destroy(&raw mut (*this).members);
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
    pub name: basic_string_view<i8, CharTraitsI8>,
}

impl ClassMemberPlanMember {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: ClassMemberPlanKind::Field,
            key_kind: KeyKind::Name,
            is_static: false,
            name: basic_string_view::<i8, CharTraitsI8>::new(),
        }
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
    pub saved: VectorPrivateNameAllocator,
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
pub static PROPERTY_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 8]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"c".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"d".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"!".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"42".as_ptr(), __size: 2, _of: std::marker::PhantomData },
]);

pub static METHOD_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 7]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"m".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"?".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"67".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"valueOf".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"toString".as_ptr(), __size: 8, _of: std::marker::PhantomData },
]);

pub static PRIVATE_FIELD_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 6]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"c".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"d".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

pub static PRIVATE_METHOD_NAMES: rt::Const<[basic_string_view<i8, CharTraitsI8>; 4]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"m".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"p".as_ptr(), __size: 1, _of: std::marker::PhantomData },
]);

pub unsafe fn pick_name<const N: usize>(
    r: *mut Random,
    names: *const [basic_string_view<i8, CharTraitsI8>; N],
) -> basic_string_view<i8, CharTraitsI8> {
    *(names as *const basic_string_view<i8, CharTraitsI8>).add(Random::index(r, N))
}

/// True for a canonical array index such as "42": a numeric literal key.
pub unsafe fn is_index_name(name: basic_string_view<i8, CharTraitsI8>) -> bool {
    if name.empty() || name.size() > 9 || (name.size() > 1 && *name.index(0) as u8 == b'0') {
        return false;
    }
    all_of_wrap_iter::<i8, IsIndexNameClosure>(name.begin(), name.end(), IsIndexNameClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIndexNameClosure {
    pub _empty: u8,
}

impl IsIndexNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c >= b'0' as i8 && c <= b'9' as i8 }
}

impl Call<i8, bool, 0, (), 0> for IsIndexNameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: i8) -> bool { IsIndexNameClosure::call(this, c) }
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
pub unsafe fn random_member_property_name(r: *mut Random) -> basic_string_view<i8, CharTraitsI8> {
    pick_name::<8>(r, PROPERTY_NAMES.p())
}

/// A method name: m, n, o, "?", "67", valueOf or toString.
pub unsafe fn random_member_method_name(r: *mut Random) -> basic_string_view<i8, CharTraitsI8> {
    pick_name::<7>(r, METHOD_NAMES.p())
}

/// The name of a private field or accessor, without the '#': a-f.
pub unsafe fn random_private_field_name(r: *mut Random) -> basic_string_view<i8, CharTraitsI8> {
    pick_name::<6>(r, PRIVATE_FIELD_NAMES.p())
}

/// The name of a private method, without the '#': m, n, o or p.
pub unsafe fn random_private_method_name(r: *mut Random) -> basic_string_view<i8, CharTraitsI8> {
    pick_name::<4>(r, PRIVATE_METHOD_NAMES.p())
}

/// The key node for the member name `name`: an identifier, a numeric literal
/// or a string literal.
pub unsafe fn member_key(t: *mut Tree, name: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
    if is_identifier_name(name) {
        return id(t, name) as *mut Expression;
    }
    if is_index_name(name) {
        return {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_t(t_2.p(), name, rt::zeroed!(allocator<i8>));
            num(t, strtod(<basic_string<i8>>::c_str(t_2.live()), std::ptr::null_mut::<*mut i8>())) as *mut Expression
        };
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.field_weight".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a field among the members".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_weight() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.method_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a method among the members".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_GETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_getter_weight() {
    Tunable::construct(
        CLASS_MEMBER_GETTER_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.getter_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a getter among the members".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_SETTER_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_weight() {
    Tunable::construct(
        CLASS_MEMBER_SETTER_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.setter_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a setter without a getter among the members".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_ACCESSOR_PAIR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_pair_chance() {
    Tunable::construct(
        CLASS_MEMBER_ACCESSOR_PAIR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.accessor_pair_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a getter gets a setter with the same key".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_PRIVATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_chance() {
    Tunable::construct(
        CLASS_MEMBER_PRIVATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.private_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a member has a private name (#x)".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_chance() {
    Tunable::construct(
        CLASS_MEMBER_COMPUTED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.computed_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a member without a private name has a computed key ([k])".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_computed_variable_chance() {
    Tunable::construct(
        CLASS_MEMBER_COMPUTED_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.computed_variable_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a computed key is a visible variable, not a symbol or a literal".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_FIELD_INIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_field_init_chance() {
    Tunable::construct(
        CLASS_MEMBER_FIELD_INIT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.field_init_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a field has an initializer".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_accessor_max_statements() {
    Tunable::construct(
        CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.accessor_max_statements".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in a getter or setter body before its return or store".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_setter_store_chance() {
    Tunable::construct(
        CLASS_MEMBER_SETTER_STORE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassDecl.setter_store_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a setter stores its argument to a property of this".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_PRIVATE_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_private_use_chance() {
    Tunable::construct(CLASS_MEMBER_PRIVATE_USE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ClassDecl.private_use_chance".as_ptr(), __size: 39, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a getter returns, or a method or setter stores to, a private field of this when the class has one".as_ptr(), __size: 114, _of: std::marker::PhantomData });
}

/// The well-known symbols, as keys of computed members.
pub static WELL_KNOWN_SYMBOLS: rt::Const<[basic_string_view<i8, CharTraitsI8>; 13]> = rt::Const::new([
    basic_string_view::<i8, CharTraitsI8> { __data: c"iterator".as_ptr(), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"asyncIterator".as_ptr(),
        __size: 13,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"toPrimitive".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"hasInstance".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"toStringTag".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"species".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"isConcatSpreadable".as_ptr(),
        __size: 18,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> {
        __data: c"unscopables".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    },
    basic_string_view::<i8, CharTraitsI8> { __data: c"match".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"matchAll".as_ptr(), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"replace".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"search".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"split".as_ptr(), __size: 5, _of: std::marker::PhantomData },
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
            ast_builder::id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            pick_name::<13>(r, WELL_KNOWN_SYMBOLS.p()),
        ) as *mut Expression;
    }
    CodeGen::key(cg)
}

/// A private name of the pool that `taken` does not hold yet, or "".
pub unsafe fn free_private_name<const N: usize>(
    r: *mut Random,
    names: *const [basic_string_view<i8, CharTraitsI8>; N],
    taken: *const VectorPrivateNameAllocator,
) -> basic_string_view<i8, CharTraitsI8> {
    let start = Random::index(r, N);
    for i in 0..N {
        let mut name = *(names as *const basic_string_view<i8, CharTraitsI8>).add(start.wrapping_add(i) % N);
        if none_of::<*const PrivateName, FreePrivateNameClosure<N>>(
            VectorPrivateNameAllocator::begin_const(taken),
            VectorPrivateNameAllocator::end_const(taken),
            FreePrivateNameClosure::<N> { name: &raw mut name },
        ) {
            return name;
        }
    }
    basic_string_view::new()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreePrivateNameClosure<const N: usize> {
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
}

impl<const N: usize> FreePrivateNameClosure<N> {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool { eq((*p).name, *(*this).name) }
}

impl<const N: usize> Call<*const PrivateName, bool, 0, (), 0> for FreePrivateNameClosure<N> {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const PrivateName) -> bool { FreePrivateNameClosure::<N>::call(this, p) }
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
    rt::scoped!(VectorPrivateNamePtrAllocator, candidates = VectorPrivateNamePtrAllocator::new());
    for p in rt::each(
        VectorPrivateNameAllocator::begin_const(&raw const (*plan).private_names).__i,
        VectorPrivateNameAllocator::end_const(&raw const (*plan).private_names).__i,
    ) {
        let field = any_of::<__wrap_iter<*const ClassMemberPlanMember>, OwnPrivateFieldClosure>(
            VectorClassMemberPlanMember::begin_const(&raw const (*plan).members),
            VectorClassMemberPlanMember::end_const(&raw const (*plan).members),
            OwnPrivateFieldClosure { p },
        );
        if field && (*p).is_static == is_static {
            VectorPrivateNamePtrAllocator::push_back_move_move(&raw mut candidates, p);
        }
    }
    if VectorPrivateNamePtrAllocator::empty(&raw const candidates) {
        std::ptr::null::<PrivateName>()
    } else {
        *Random::pick_ref::<*const PrivateName>(r, &raw mut candidates)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnPrivateFieldClosure {
    pub p: *const PrivateName,
}

impl OwnPrivateFieldClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const ClassMemberPlanMember) -> bool {
        matches!((*m).key_kind, KeyKind::Private)
            && eq((*m).name, (*(*this).p).name)
            && matches!((*m).kind, ClassMemberPlanKind::Field)
    }
}

impl Call<*const ClassMemberPlanMember, bool, 0, (), 0> for OwnPrivateFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *const ClassMemberPlanMember) -> bool { OwnPrivateFieldClosure::call(this, m) }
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
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    for mut name in rt::values_in(PROPERTY_NAMES.p()) {
        let accessor = any_of::<__wrap_iter<*const ClassMemberPlanMember>, ThisStoreClosure>(
            VectorClassMemberPlanMember::begin_const(&raw const (*plan).members),
            VectorClassMemberPlanMember::end_const(&raw const (*plan).members),
            ThisStoreClosure { name: &raw mut name },
        );
        if !accessor {
            VectorStringViewAllocator::push_back(&raw mut names, name);
        }
    }
    if VectorStringViewAllocator::empty(&raw const names) {
        return std::ptr::null_mut::<Statement>();
    }
    CodeGen::stmt(
        inner,
        assign(
            t,
            CodeGen::property_with_name(
                inner,
                this_(t) as *mut Expression,
                *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut names),
            ),
            value,
            AssignOp::Assign,
        ) as *mut Expression,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisStoreClosure {
    pub name: *mut basic_string_view<i8, CharTraitsI8>,
}

impl ThisStoreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, m: *const ClassMemberPlanMember) -> bool {
        matches!((*m).key_kind, KeyKind::Name)
            && eq((*m).name, *(*this).name)
            && matches!((*m).kind, ClassMemberPlanKind::Getter | ClassMemberPlanKind::Setter)
    }
}

impl Call<*const ClassMemberPlanMember, bool, 0, (), 0> for ThisStoreClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, m: *const ClassMemberPlanMember) -> bool { ThisStoreClosure::call(this, m) }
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
                VectorExpressionPtrAllocator,
                params = CodeGen::parameters(
                    cg,
                    nested,
                    np,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    },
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
                    VectorStatementPtrAllocator::push_back(body, s);
                }
            }
            if (*settings).has_super_class && Random::chance(r, (*settings).super_call_chance) {
                super_method_call(nested, &raw mut inner, body);
            }
            VectorStatementPtrAllocator::push_back_move_move(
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
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
                (*nested).syntax.in_async,
                (*nested).syntax.in_generator,
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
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
                VectorStatementPtrAllocator,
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
            VectorStatementPtrAllocator::push_back_move_move(body, return_(t, result) as *mut Statement);
            let getter = class_method_expression(
                t,
                key,
                function(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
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
            let param = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            rt::object!(
                GenContext,
                nested = member_body_context(ctx, (*m).is_static, (*settings).has_super_class, false, false)
            );
            GenContext::declare(nested, param, JsType::Unknown, false);
            let mut inner = CodeGen::new(nested);
            rt::object!(
                VectorStatementPtrAllocator,
                body = CodeGen::body(
                    &raw mut inner,
                    nested,
                    Random::small_count(r, Tunable::as_int(CLASS_MEMBER_ACCESSOR_MAX_STATEMENTS.p()), 0.5)
                )
            );
            if Random::chance(r, Tunable::call(CLASS_MEMBER_SETTER_STORE_CHANCE.p())) {
                let s = this_store(ctx, &raw mut inner, plan, (*m).is_static, id(t, param) as *mut Expression);
                if !s.is_null() {
                    VectorStatementPtrAllocator::push_back(body, s);
                }
            }
            let setter: *mut MethodDefinition = {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
                rt::temp!(t_4, VectorStringViewAllocator);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                class_method_expression(
                    t,
                    key,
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
                                        t_2 = [param];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 1,
                                },
                            );
                            t_4.live()
                        },
                        {
                            *t_3.p() = VectorStatementPtrAllocator::new_move(body);
                            t_3.live()
                        },
                        false,
                        false,
                    ),
                    MethodKind::Set,
                    (*m).is_static,
                )
            };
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
    rt::object!(
        weights = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
            __begin: &[
                Tunable::call(CLASS_MEMBER_FIELD_WEIGHT.p()),
                Tunable::call(CLASS_MEMBER_METHOD_WEIGHT.p()),
                Tunable::call(CLASS_MEMBER_GETTER_WEIGHT.p()),
                Tunable::call(CLASS_MEMBER_SETTER_WEIGHT.p())
            ] as *const [f64; 4] as *const f64,
            __size: 4
        })
    );
    let mut i: i32 = 0;
    while i < (*settings).count {
        let mut m = ClassMemberPlanMember::new();
        match Random::weighted(r, weights) {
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
            let name: basic_string_view<i8, CharTraitsI8> = if matches!(m.kind, ClassMemberPlanKind::Method) {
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
                VectorPrivateNameAllocator::push_back_5(&raw mut (*ret).private_names, &raw const p);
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
        VectorClassMemberPlanMember::push_back_5(&raw mut (*ret).members, &raw const m);
        if pair && !matches!(m.key_kind, KeyKind::Computed) {
            let mut setter = m;
            setter.kind = ClassMemberPlanKind::Setter;
            VectorClassMemberPlanMember::push_back_5(&raw mut (*ret).members, &raw const setter);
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
    members: *mut VectorNodePtrAllocator,
) {
    for m in rt::each(
        VectorClassMemberPlanMember::begin_const(&raw const (*plan).members).__i,
        VectorClassMemberPlanMember::end_const(&raw const (*plan).members).__i,
    ) {
        let member = build_member(ctx, cg, settings, plan, m);
        if !member.is_null() {
            VectorNodePtrAllocator::push_back(members, member);
        }
    }
}

impl ScopedPrivateNames {
    pub unsafe fn construct(this: *mut Self, ctx: *mut GenContext, names: *const VectorPrivateNameAllocator) {
        (*this).ctx = ctx;
        VectorPrivateNameAllocator::construct_copy_vector_4::<21>(
            &raw mut (*this).saved,
            &raw const (*ctx).syntax.private_names,
        );
        (*this).restored = false;
        rt::object!(VectorPrivateNameAllocator, all = VectorPrivateNameAllocator::construct_copy_vector_4::<21>(names));
        for p in rt::each(
            VectorPrivateNameAllocator::begin(&raw mut (*this).saved).__i,
            VectorPrivateNameAllocator::end(&raw mut (*this).saved).__i,
        ) {
            if none_of::<*const PrivateName, ScopedPrivateNamesClosure>(
                VectorPrivateNameAllocator::begin_const(names),
                VectorPrivateNameAllocator::end_const(names),
                ScopedPrivateNamesClosure { p: p },
            ) {
                let mut outer = *p;
                outer.outer = true;
                VectorPrivateNameAllocator::push_back_5(all, &raw const outer);
            }
        }
        VectorPrivateNameAllocator::assign_move(&raw mut (*(*this).ctx).syntax.private_names, all);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedPrivateNamesClosure {
    pub p: *const PrivateName,
}

impl ScopedPrivateNamesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, own: *const PrivateName) -> bool { eq((*own).name, (*(*this).p).name) }
}

impl Call<*const PrivateName, bool, 0, (), 0> for ScopedPrivateNamesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, own: *const PrivateName) -> bool { ScopedPrivateNamesClosure::call(this, own) }
}

impl ScopedPrivateNames {
    pub unsafe fn destroy(this: *mut Self) {
        Self::restore(this);
        VectorPrivateNameAllocator::destroy(&raw mut (*this).saved);
    }

    /// Restores the previous list before the end of the scope.
    pub unsafe fn restore(this: *mut Self) {
        if !(*this).restored {
            VectorPrivateNameAllocator::assign_move(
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.setter_chance".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method is a setter".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_computed_chance() {
    Tunable::construct(LITERAL_COMPUTED_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.object.computed_method_chance".as_ptr(), __size: 37, _of: std::marker::PhantomData }, 0.25, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an object-literal method or accessor has a computed key (a symbol, a variable or a literal)".as_ptr(), __size: 108, _of: std::marker::PhantomData });
}

pub static LITERAL_METHOD_POOL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_pool_chance() {
    Tunable::construct(
        LITERAL_METHOD_POOL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_pool_name_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method takes its name from the method name pool".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_max_params() {
    Tunable::construct(
        LITERAL_METHOD_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_max_params".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of an object-literal method".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli: randomAsyncAndGeneratorFlags(), CodeGenerators.swift:256-263.
pub static LITERAL_METHOD_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_async_chance() {
    Tunable::construct(
        LITERAL_METHOD_ASYNC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_async_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method is async only".as_ptr(),
            __size: 55,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_METHOD_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_generator_chance() {
    Tunable::construct(
        LITERAL_METHOD_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_generator_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method is a generator only".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_METHOD_ASYNC_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_method_async_generator_chance() {
    Tunable::construct(
        LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.method_async_generator_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal method is an async generator".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_SETTER_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_setter_store_chance() {
    Tunable::construct(
        LITERAL_SETTER_STORE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.setter_store_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an object-literal setter stores its argument to a backing property of this"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_PROTO_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_proto_null_chance() {
    Tunable::construct(
        LITERAL_PROTO_NULL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.object.proto_null_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a __proto__ entry is null".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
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
pub unsafe fn literal_key(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    computed: *mut bool,
) -> *mut Expression {
    *computed = false;
    if name.starts_with_str_2(c"Symbol.".as_ptr()) {
        *computed = true;
        return member(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Symbol".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            name.substr_i8(7, usize::MAX),
        ) as *mut Expression;
    }
    member_key(t, name)
}

/// A method, getter or setter of an object literal. Its key is `name` or a
/// computed key. A method has parameters and can be async, a generator or
/// both. A setter stores its argument.
pub unsafe fn literal_method(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut name: basic_string_view<i8, CharTraitsI8>,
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
            let mut t_2 = rt::room!([f64; 4]);
            rt::temp!(t_3, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<f64> {
                    __begin: {
                        t_2 = [
                            Tunable::call(LITERAL_METHOD_ASYNC_CHANCE.p()),
                            Tunable::call(LITERAL_METHOD_GENERATOR_CHANCE.p()),
                            Tunable::call(LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p()),
                            1.0 - Tunable::call(LITERAL_METHOD_ASYNC_CHANCE.p())
                                - Tunable::call(LITERAL_METHOD_GENERATOR_CHANCE.p())
                                - Tunable::call(LITERAL_METHOD_ASYNC_GENERATOR_CHANCE.p()),
                        ];
                        &raw const t_2
                    } as *const f64,
                    __size: 4,
                },
            );
            Random::weighted(r, t_3.live())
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
    rt::scoped!(VectorExpressionPtrAllocator, params = VectorExpressionPtrAllocator::new());
    let mut param = basic_string_view::<i8, CharTraitsI8>::new();
    if kind == METHOD {
        {
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            CodeGen::parameters(
                t_3.p(),
                cg,
                nested,
                Random::range(r, 0, Tunable::as_int(LITERAL_METHOD_MAX_PARAMS.p()) as isize) as i32,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                std::ptr::null_mut::<VectorStringViewAllocator>(),
                std::ptr::null_mut::<VectorJsType>(),
            );
            VectorExpressionPtrAllocator::assign_move(&raw mut params, t_3.live());
        }
    } else if kind == SETTER {
        param = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        GenContext::declare(nested, param, JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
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
            let mut backing = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(&raw mut backing, c"_".as_ptr(), {
                    <basic_string<i8>>::construct_with_t(
                        t_2.p(),
                        if is_identifier_name(name) {
                            name
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"p".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            }
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                });
            }
            let _backing = rt::guard(&raw mut backing);
            VectorStatementPtrAllocator::push_back_move_move(
                body,
                CodeGen::stmt(
                    &raw mut inner,
                    assign(
                        t,
                        member(
                            t,
                            this_(t) as *mut Expression,
                            Tree::intern(t, <basic_string<i8>>::to_string_view(&raw const backing)),
                        ) as *mut Expression,
                        id(t, param) as *mut Expression,
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        }
    } else {
        VectorStatementPtrAllocator::push_back_move_move(
            body,
            return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, (*settings).depth.wrapping_add(1)))
                as *mut Statement,
        );
    }
    let fn_: *mut FunctionExpression = {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                if kind == SETTER {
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
                } else {
                    *t_3.p() = VectorStringViewAllocator::new();
                }
                t_3.live()
            },
            {
                *t_4.p() = VectorStatementPtrAllocator::new_move(body);
                t_4.live()
            },
            is_async,
            is_generator,
        )
    };
    if kind == METHOD {
        VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, &raw mut params);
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
    prop(
        t,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"__proto__".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        value,
    ) as *mut Node
}

// --- known keys --------------------------------------------------------------

/// The variable name of `expression`, or "".
pub unsafe fn variable_name(expression: *const Expression) -> basic_string_view<i8, CharTraitsI8> {
    let id: *const Identifier = if !expression.is_null() {
        Node::as_const::<Identifier, { Identifier::KIND as u8 }>(expression as *const Node)
    } else {
        std::ptr::null::<Identifier>()
    };
    if !id.is_null() { (*id).name } else { basic_string_view::<i8, CharTraitsI8>::new() }
}

pub unsafe fn record_keys(
    ctx: *mut GenContext,
    name: basic_string_view<i8, CharTraitsI8>,
    keys: *const VectorKnownKeyAllocator,
) {
    if VectorKnownKeyAllocator::empty(keys) {
        return;
    }
    let recorded = &raw mut (*Builder::record_info((*ctx).builder, name)).keys;
    for key in rt::each(VectorKnownKeyAllocator::begin_const(keys).__i, VectorKnownKeyAllocator::end_const(keys).__i) {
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
pub unsafe fn record_declared_keys(
    ctx: *mut GenContext,
    name: basic_string_view<i8, CharTraitsI8>,
    init: *const Expression,
) {
    if init.is_null() {
        return;
    }
    let t = GenContext::tree(ctx);
    rt::scoped!(VectorKnownKeyAllocator, keys = VectorKnownKeyAllocator::new());
    let object = Node::as_const::<ObjectExpression, { ObjectExpression::KIND as u8 }>(init as *const Node);
    if !object.is_null() {
        add_object_literal_keys(t, object, &raw mut keys);
    } else {
        let cls = Node::as_const::<ClassExpression, { ClassExpression::KIND as u8 }>(init as *const Node);
        if !cls.is_null() {
            add_class_keys(t, (*cls).base_class_data.body, &raw mut keys);
        } else {
            let construct = Node::as_const::<NewExpression, { NewExpression::KIND as u8 }>(init as *const Node);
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
pub unsafe fn record_class_keys(
    ctx: *mut GenContext,
    name: basic_string_view<i8, CharTraitsI8>,
    statement: *const Statement,
) {
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let declaration = Node::as_const::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(statement as *const Node);
    if !declaration.is_null() {
        cls = if declaration.is_null() {
            std::ptr::null::<ClassData>()
        } else {
            &raw const (*declaration).base_class_data
        };
    } else {
        let variable =
            Node::as_const::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(statement as *const Node);
        if !variable.is_null() {
            if VectorVariableDeclarator::size(&raw const (*variable).declarations) == 1
                && !(**VectorVariableDeclarator::index_const(&raw const (*variable).declarations, 0)).init.is_null()
            {
                let p_ = Node::as_::<ClassExpression, { ClassExpression::KIND as u8 }>(
                    (**VectorVariableDeclarator::index_const(&raw const (*variable).declarations, 0)).init as *mut Node,
                );
                cls = if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data };
            }
        }
    }
    if cls.is_null() {
        return;
    }
    rt::scoped!(VectorKnownKeyAllocator, keys = VectorKnownKeyAllocator::new());
    add_class_keys(GenContext::tree(ctx), (*cls).body, &raw mut keys);
    // The members of a known superclass, unless the class replaces them.
    let super_name = variable_name((*cls).super_class);
    if !super_name.empty() {
        let info = Builder::info_of((*ctx).builder, super_name);
        if !info.is_null() {
            for key in rt::each(
                VectorKnownKeyAllocator::begin_const(&raw const (*info).keys).__i,
                VectorKnownKeyAllocator::end_const(&raw const (*info).keys).__i,
            ) {
                if none_of::<*mut KnownKey, RecordClassKeysClosure>(
                    VectorKnownKeyAllocator::begin(&raw mut keys),
                    VectorKnownKeyAllocator::end(&raw mut keys),
                    RecordClassKeysClosure { key },
                ) {
                    VectorKnownKeyAllocator::push_back_5(&raw mut keys, key);
                }
            }
        }
    }
    record_keys(ctx, name, &raw const keys);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordClassKeysClosure {
    pub key: *const KnownKey,
}

impl RecordClassKeysClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, own: *const KnownKey) -> bool {
        eq((*own).name, (*(*this).key).name) && (*own).on_instance == (*(*this).key).on_instance
    }
}

impl builder::Call<KnownKey> for RecordClassKeysClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, own: *const KnownKey) -> bool { RecordClassKeysClosure::call(this, own) }
}

/// Records the key and the value type of the store `target = value` when
/// `target` is `x.p` or `x["p"]` on a variable `x`.
pub unsafe fn record_store(ctx: *mut GenContext, target: *const Expression, value: *const Expression) {
    let member = Node::as_const::<MemberExpression, { MemberExpression::KIND as u8 }>(target as *const Node);
    if member.is_null() {
        return;
    }
    let object = variable_name((*member).object);
    let key = key_name(GenContext::tree(ctx), (*member).property, (*member).computed);
    if object.empty() || key.empty() {
        return;
    }
    {
        let mut t = rt::room!([KnownKey; 1]);
        rt::temp!(t_2, VectorKnownKeyAllocator);
        VectorKnownKeyAllocator::construct_from_initializer_list_known_key(
            t_2.p(),
            initializer_list::<KnownKey> {
                __begin: {
                    t = [KnownKey { name: key, type_: Builder::guess_type(value), arity: -1, on_instance: false }];
                    &raw const t
                } as *const KnownKey,
                __size: 1,
            },
        );
        record_keys(ctx, object, t_2.live());
    }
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
    rt::scoped!(VectorKnownKeyPtrAllocator, candidates = VectorKnownKeyPtrAllocator::new());
    for key in rt::each(
        VectorKnownKeyAllocator::begin_const(&raw const (*info).keys).__i,
        VectorKnownKeyAllocator::end_const(&raw const (*info).keys).__i,
    ) {
        if !(*key).on_instance && (!methods_only || (*key).arity >= 0) {
            VectorKnownKeyPtrAllocator::push_back_move_move(&raw mut candidates, key);
        }
    }
    if VectorKnownKeyPtrAllocator::empty(&raw const candidates) {
        return optional::from_nullopt_t(NULLOPT);
    }
    optional::from_v_3(*Random::pick_ref::<*const KnownKey>(GenContext::rng(ctx), &raw mut candidates))
}

/// The known key that the member expression `target` reads or writes, or
/// nothing.
pub unsafe fn known_key_of(ctx: *mut GenContext, target: *const Expression) -> optional<KnownKey> {
    let member = Node::as_const::<MemberExpression, { MemberExpression::KIND as u8 }>(target as *const Node);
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
        VectorKnownKeyAllocator::begin_const(&raw const (*info).keys).__i,
        VectorKnownKeyAllocator::end_const(&raw const (*info).keys).__i,
    ) {
        if !(*known).on_instance && eq((*known).name, key) {
            return optional::from_v_3(known);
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.this_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.75,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the receiver is this when this has the private name".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PRIVATE_ACCESS_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_guard_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_GUARD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.guard_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an access on this is in a try block too".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PRIVATE_ACCESS_BRAND_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_brand_check_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.brand_check_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a brand check (#x in o) instead of an access".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PRIVATE_ACCESS_OPTIONAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_optional_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_OPTIONAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.optional_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a load is an optional chain (o?.#x)".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PRIVATE_ACCESS_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_update_chance() {
    Tunable::construct(
        PRIVATE_ACCESS_UPDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.update_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a store to a readable name is a compound assignment or an increment".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PRIVATE_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_private_access_max_args() {
    Tunable::construct(
        PRIVATE_ACCESS_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PrivateAccess.max_args".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments of a private method call".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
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
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    if VectorPrivateNameAllocator::empty(&raw const (*ctx).syntax.private_names) {
        return false;
    }
    let name = *Random::pick_ref::<PrivateName>(r, &raw mut (*ctx).syntax.private_names);
    let s = &raw const (*ctx).syntax;
    // `this` before super() in a derived constructor is a reference_error.
    let this_usable = (*s).has_this && (*s).class_this && !((*s).in_constructor && (*s).has_super_class);
    let this_fits = this_usable && !name.outer && name.is_static == (*s).static_member;
    let guarded = GenPrivateAccessClosure { out: &raw mut out, t: &raw mut t };
    if Random::chance(r, Tunable::call(PRIVATE_ACCESS_BRAND_CHECK_CHANCE.p())) {
        // `#x in o` throws only if o is not an object.
        let on_this = this_usable && Random::coin(r);
        let object: *mut Expression = if on_this { this_(t) as *mut Expression } else { CodeGen::object_like(cg) };
        let check = binary(t, BinaryOp::In, private_id(t, name.name) as *mut Expression, object) as *mut Expression;
        if on_this {
            VectorStatementPtrAllocator::push_back_move_move(
                out,
                CodeGen::declare(
                    cg,
                    check,
                    JsType::Boolean,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"b".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        } else {
            {
                rt::object!(
                    VectorStatementPtrAllocator,
                    range = CodeGen::declare_guarded(
                        cg,
                        check,
                        JsType::Boolean,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"b".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    )
                );
                for st in rt::values(
                    VectorStatementPtrAllocator::begin(range).__i,
                    VectorStatementPtrAllocator::end(range).__i,
                ) {
                    VectorStatementPtrAllocator::push_back(out, st);
                }
            }
        }
        return true;
    }
    let on_this = this_fits && Random::chance(r, Tunable::call(PRIVATE_ACCESS_THIS_CHANCE.p()));
    let receiver: *mut Expression = if on_this { this_(t) as *mut Expression } else { CodeGen::object_like(cg) };
    let guard = !on_this || Random::chance(r, Tunable::call(PRIVATE_ACCESS_GUARD_CHANCE.p()));
    // Choose an operation that the kind of the name allows.
    rt::scoped!(VectorI32Allocator, ops = VectorI32Allocator::new()); // 0 load, 1 store, 2 call
    if name.readable {
        VectorI32Allocator::push_back_move_move(&raw mut ops, 0);
    }
    if name.writable {
        VectorI32Allocator::push_back_move_move(&raw mut ops, 1);
    }
    if name.callable {
        VectorI32Allocator::push_back_move_move(&raw mut ops, 2);
        VectorI32Allocator::push_back_move_move(&raw mut ops, 2);
    }
    if VectorI32Allocator::empty(&raw const ops) {
        return false;
    }
    match *Random::pick_ref::<i32>(r, &raw mut ops) {
        0 => {
            let mut load = private_member(t, receiver, name.name) as *mut Expression;
            if Random::chance(r, Tunable::call(PRIVATE_ACCESS_OPTIONAL_CHANCE.p())) {
                (*Node::cast::<MemberExpression>(load as *mut Node)).optional = true;
                load = chain(t, load) as *mut Expression;
            }
            if guard {
                {
                    rt::object!(
                        VectorStatementPtrAllocator,
                        range = CodeGen::declare_guarded(
                            cg,
                            load,
                            JsType::Unknown,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData
                            }
                        )
                    );
                    for st in rt::values(
                        VectorStatementPtrAllocator::begin(range).__i,
                        VectorStatementPtrAllocator::end(range).__i,
                    ) {
                        VectorStatementPtrAllocator::push_back(out, st);
                    }
                }
            } else {
                VectorStatementPtrAllocator::push_back_move_move(
                    out,
                    CodeGen::declare(
                        cg,
                        load,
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
            GenPrivateAccessClosure::call(&raw const guarded, CodeGen::stmt(cg, store), guard);
            true
        }
        _ => {
            let call: *mut Expression = {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                ast_builder::call(t, private_member(t, receiver, name.name) as *mut Expression, {
                    CodeGen::arguments_i32(t_2.p(), cg, 0, Tunable::as_int(PRIVATE_ACCESS_MAX_ARGS.p()));
                    t_2.live()
                }) as *mut Expression
            };
            if guard {
                {
                    rt::object!(
                        VectorStatementPtrAllocator,
                        range = CodeGen::declare_guarded(
                            cg,
                            call,
                            JsType::Unknown,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData
                            }
                        )
                    );
                    for st in rt::values(
                        VectorStatementPtrAllocator::begin(range).__i,
                        VectorStatementPtrAllocator::end(range).__i,
                    ) {
                        VectorStatementPtrAllocator::push_back(out, st);
                    }
                }
            } else {
                VectorStatementPtrAllocator::push_back_move_move(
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
            }
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenPrivateAccessClosure {
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub t: *mut *mut Tree,
}

impl GenPrivateAccessClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, statement: *mut Statement, guard: bool) {
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                *(*this).out,
                if guard {
                    try_(
                        *(*this).t,
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t = [statement];
                                        &raw const t
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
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
                    ) as *mut Statement
                } else {
                    statement
                },
            );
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.load_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of super.p and super[k] loads".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_STORE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_store_weight() {
    Tunable::construct(
        SUPER_ACCESS_STORE_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.store_weight".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of super.p = v and super[k] = v stores".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_UPDATE_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_update_weight() {
    Tunable::construct(
        SUPER_ACCESS_UPDATE_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.update_weight".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of super.p op= v updates".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_CALL_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_call_weight() {
    Tunable::construct(
        SUPER_ACCESS_CALL_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.call_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of super.m(...) calls".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_COMPUTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_computed_chance() {
    Tunable::construct(
        SUPER_ACCESS_COMPUTED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.computed_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a load or a store has a computed key (super[k])".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_VARIABLE_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_variable_key_chance() {
    Tunable::construct(
        SUPER_ACCESS_VARIABLE_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.variable_key_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a computed key is a visible variable rather than a key literal".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_METHOD_NAME_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_method_name_chance() {
    Tunable::construct(
        SUPER_ACCESS_METHOD_NAME_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.method_name_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a load or a store uses a method name of the pool rather than a property name"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_COMMON_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_common_method_chance() {
    Tunable::construct(SUPER_ACCESS_COMMON_METHOD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.SuperAccess.common_method_chance".as_ptr(), __size: 43, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that a call uses a method that every object has, rather than a method name of the pool in a try block".as_ptr(), __size: 113, _of: std::marker::PhantomData });
}

pub static SUPER_ACCESS_MAX_ARGS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_max_args() {
    Tunable::construct(
        SUPER_ACCESS_MAX_ARGS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.max_args".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most arguments of a super method call".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SUPER_ACCESS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_super_access_declare_chance() {
    Tunable::construct(
        SUPER_ACCESS_DECLARE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SuperAccess.declare_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the result of a call is bound to a variable".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

/// The methods of Object.prototype: every super chain ends there, unless a
/// prototype is null. Their arities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonMethod {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub arity: i32,
}

pub static COMMON_METHODS: rt::Const<[CommonMethod; 6]> = rt::Const::new([
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toString".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        arity: 0,
    },
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"valueOf".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        arity: 0,
    },
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"toLocaleString".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        arity: 0,
    },
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"hasOwnProperty".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        arity: 1,
    },
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"isPrototypeOf".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        arity: 1,
    },
    CommonMethod {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"propertyIsEnumerable".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        arity: 1,
    },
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
    let name: basic_string_view<i8, CharTraitsI8> =
        if Random::chance(r, Tunable::call(SUPER_ACCESS_METHOD_NAME_CHANCE.p())) {
            random_member_method_name(r)
        } else {
            random_member_property_name(r)
        };
    CodeGen::property_with_name(cg, Tree::make::<Super>(t, -1, -1) as *mut Expression, name)
}

/// Appends `super.m(...)` to `out`. A method that every object has cannot
/// throw. Another method name of the pool is called in a try block.
pub unsafe fn super_method_call(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let common = Random::chance(r, Tunable::call(SUPER_ACCESS_COMMON_METHOD_CHANCE.p()));
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    let name: basic_string_view<i8, CharTraitsI8>;
    if common {
        let method = (COMMON_METHODS.p() as *const CommonMethod)
            .add(Random::index(r, size_array_3::<CommonMethod, 6>(COMMON_METHODS.p())));
        name = (*method).name;
        let mut i: i32 = 0;
        while i < (*method).arity {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::value(cg, JsType::Unknown, 1));
            i += 1;
        }
    } else {
        name = random_member_method_name(r);
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            CodeGen::arguments_i32(t_2.p(), cg, 0, Tunable::as_int(SUPER_ACCESS_MAX_ARGS.p()));
            VectorExpressionPtrAllocator::assign_move(&raw mut args, t_2.live());
        }
    }
    let call = ast_builder::call(
        t,
        CodeGen::property_with_name(cg, Tree::make::<Super>(t, -1, -1) as *mut Expression, name),
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
    ) as *mut Expression;
    // Before super() in a derived constructor, the call throws too.
    if !common || ((*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class) {
        {
            rt::object!(
                VectorStatementPtrAllocator,
                range = CodeGen::declare_guarded(
                    cg,
                    call,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    }
                )
            );
            for s in
                rt::values(VectorStatementPtrAllocator::begin(range).__i, VectorStatementPtrAllocator::end(range).__i)
            {
                VectorStatementPtrAllocator::push_back(out, s);
            }
        }
    } else if Random::chance(r, Tunable::call(SUPER_ACCESS_DECLARE_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back_move_move(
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
        VectorStatementPtrAllocator::push_back_move_move(out, CodeGen::stmt(cg, call));
    }
}

/// `super.p`, `super[k]`, `super.p = v`, `super[k] = v`, `super.p op= v` and
/// `super.m(...)` in a method with a home object.
pub unsafe fn gen_super_access(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    if !(*ctx).syntax.in_method {
        return false;
    }
    // In a derived constructor, code before super() cannot use `super.x`:
    // the access reads `this`. Such code goes into a try block.
    let guard = (*ctx).syntax.in_constructor && (*ctx).syntax.has_super_class;
    let statement = GenSuperAccessClosure { cg, out: &raw mut out, guard: &raw const guard, t: &raw mut t };
    match {
        let mut t_2 = rt::room!([f64; 4]);
        rt::temp!(t_3, VectorF64Allocator);
        VectorF64Allocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<f64> {
                __begin: {
                    t_2 = [
                        Tunable::call(SUPER_ACCESS_LOAD_WEIGHT.p()),
                        Tunable::call(SUPER_ACCESS_STORE_WEIGHT.p()),
                        Tunable::call(SUPER_ACCESS_UPDATE_WEIGHT.p()),
                        Tunable::call(SUPER_ACCESS_CALL_WEIGHT.p()),
                    ];
                    &raw const t_2
                } as *const f64,
                __size: 4,
            },
        );
        Random::weighted(r, t_3.live())
    } {
        0 => {
            if guard {
                {
                    rt::object!(
                        VectorStatementPtrAllocator,
                        range = CodeGen::declare_guarded(
                            cg,
                            super_member(ctx, cg),
                            JsType::Unknown,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData
                            }
                        )
                    );
                    for s in rt::values(
                        VectorStatementPtrAllocator::begin(range).__i,
                        VectorStatementPtrAllocator::end(range).__i,
                    ) {
                        VectorStatementPtrAllocator::push_back(out, s);
                    }
                }
            } else {
                VectorStatementPtrAllocator::push_back_move_move(
                    out,
                    CodeGen::declare(
                        cg,
                        super_member(ctx, cg),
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
        1 => {
            // Sets the property on `this` unless a setter of the superclass
            // takes the value.
            GenSuperAccessClosure::call(
                &raw const statement,
                assign(t, super_member(ctx, cg), CodeGen::value(cg, JsType::Unknown, 0), AssignOp::Assign)
                    as *mut Expression,
            );
            true
        }
        2 => {
            // Fuzzilli updates with a number.
            let target = CodeGen::property_with_name(
                cg,
                Tree::make::<Super>(t, -1, -1) as *mut Expression,
                random_member_property_name(r),
            );
            GenSuperAccessClosure::call(
                &raw const statement,
                assign(t, target, CodeGen::value(cg, JsType::Number, 0), CodeGen::random_compound_assign_op(r))
                    as *mut Expression,
            );
            true
        }
        _ => {
            super_method_call(ctx, cg, out);
            true
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenSuperAccessClosure {
    pub cg: *mut CodeGen,
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub guard: *const bool,
    pub t: *mut *mut Tree,
}

impl GenSuperAccessClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, e: *mut Expression) {
        let s = CodeGen::stmt((*this).cg, e);
        {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::push_back_move_move(
                *(*this).out,
                if *(*this).guard {
                    try_(
                        *(*this).t,
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t = [s];
                                        &raw const t
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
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
                    ) as *mut Statement
                } else {
                    s
                },
            );
        }
    }
}

// --- member generators -------------------------------------------------------

pub static CLASS_MEMBER_STATIC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_static_chance() {
    Tunable::construct(
        CLASS_MEMBER_STATIC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.static_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the new member is static".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_METHOD_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_params() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.method_max_params".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of a new method".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_METHOD_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_method_max_statements() {
    Tunable::construct(
        CLASS_MEMBER_METHOD_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.method_max_statements".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements in the body of a new method before its return".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_ASYNC_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_async_chance() {
    Tunable::construct(
        CLASS_MEMBER_ASYNC_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.async_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new method is async".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_generator_chance() {
    Tunable::construct(
        CLASS_MEMBER_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.generator_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new method is a generator".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_THIS_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_this_store_chance() {
    Tunable::construct(
        CLASS_MEMBER_THIS_STORE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.this_store_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new method stores to a property of this".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CLASS_MEMBER_SUPER_CALL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_class_member_super_call_chance() {
    Tunable::construct(
        CLASS_MEMBER_SUPER_CALL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ClassMember.super_call_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new method of a derived class calls a super method".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_PROPERTY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_property_weight() {
    Tunable::construct(
        LITERAL_MEMBER_PROPERTY_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.property_weight".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        4.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a plain property".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_METHOD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_method_weight() {
    Tunable::construct(
        LITERAL_MEMBER_METHOD_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.method_weight".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a method or an accessor".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_COMPUTED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_computed_weight() {
    Tunable::construct(
        LITERAL_MEMBER_COMPUTED_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.computed_weight".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a property with a visible variable as computed key".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_SPREAD_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_spread_weight() {
    Tunable::construct(
        LITERAL_MEMBER_SPREAD_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.spread_weight".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a spread of a visible object".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_PROTO_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_proto_weight() {
    Tunable::construct(
        LITERAL_MEMBER_PROTO_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.proto_weight".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"relative weight of a __proto__ entry, if the literal has none".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_getter_chance() {
    Tunable::construct(
        LITERAL_MEMBER_GETTER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.getter_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new method is a getter".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_MEMBER_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_member_max_extra_statements() {
    Tunable::construct(
        LITERAL_MEMBER_MAX_EXTRA_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralMember.max_extra_statements".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most statements a new method gets beyond its first one".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

/// Member generators (ClassSlot, LiteralSlot) append one new member (or an
/// accessor pair) for ctx.member_owner to ctx.member_out. Fuzzilli's
/// CodeGenMutator also inserts code into class bodies and object literals
/// (Mutators/CodeGenMutator.swift:31-78).
///
/// A field, method, getter or setter for an existing class body.
pub unsafe fn gen_class_member(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    if (*ctx).member_owner.is_null()
        || !(*(*ctx).member_owner).is::<{ ClassBody::KIND as u8 }>()
        || (*ctx).member_out.is_null()
    {
        return false;
    }
    let cls = Builder::parent_of((*ctx).builder, (*ctx).member_owner);
    let data = if !cls.is_null() { as_class_data(cls) } else { std::ptr::null_mut::<ClassData>() } as *const ClassData;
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
        VectorClassMemberPlanMember::begin(&raw mut (*plan).members).__i,
        VectorClassMemberPlanMember::end(&raw mut (*plan).members).__i,
    ) {
        if !matches!((*m).key_kind, KeyKind::Private) {
            continue;
        }
        let taken = any_of::<__wrap_iter<*mut PrivateName>, GenClassMemberClosure>(
            VectorPrivateNameAllocator::begin(&raw mut (*ctx).syntax.private_names),
            VectorPrivateNameAllocator::end(&raw mut (*ctx).syntax.private_names),
            GenClassMemberClosure { m },
        );
        if taken {
            VectorPrivateNameAllocator::erase_wrap_iter_ptr___wrap_iter_2::<21>(
                &raw mut (*plan).private_names,
                __wrap_iter::<*const PrivateName>::from_ptr(remove_if_3::<PrivateName, GenClassMemberClosure_2>(
                    VectorPrivateNameAllocator::begin(&raw mut (*plan).private_names),
                    VectorPrivateNameAllocator::end(&raw mut (*plan).private_names),
                    GenClassMemberClosure_2 { m },
                )),
                __wrap_iter::<*const PrivateName>::from_ptr(VectorPrivateNameAllocator::end(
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
    let before = VectorNodePtrAllocator::size((*ctx).member_out);
    build_class_members(ctx, cg, &raw const settings, plan, (*ctx).member_out);
    VectorNodePtrAllocator::size((*ctx).member_out) > before
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenClassMemberClosure {
    pub m: *mut ClassMemberPlanMember,
}

impl GenClassMemberClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool {
        !(*p).outer && eq((*p).name, (*(*this).m).name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenClassMemberClosure_2 {
    pub m: *mut ClassMemberPlanMember,
}

impl GenClassMemberClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const PrivateName) -> bool { eq((*p).name, (*(*this).m).name) }
}

impl builder::Call<PrivateName> for GenClassMemberClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const PrivateName) -> bool { GenClassMemberClosure::call(this, p) }
}

impl builder::Call<PrivateName> for GenClassMemberClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const PrivateName) -> bool { GenClassMemberClosure_2::call(this, p) }
}

/// A property, method, accessor, spread or `__proto__` entry for an existing
/// object literal.
pub unsafe fn gen_literal_member(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    if (*ctx).member_owner.is_null()
        || !(*(*ctx).member_owner).is::<{ ObjectExpression::KIND as u8 }>()
        || (*ctx).member_out.is_null()
    {
        return false;
    }
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let object = Node::cast::<ObjectExpression>((*ctx).member_owner) as *const ObjectExpression;
    let mut has_proto = false;
    let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*object).properties);
    let end = VectorNodePtrAllocator::end_const(&raw const (*object).properties);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let node = *begin.deref() as *const Node;
        let property = Node::as_const::<Property, { Property::KIND as u8 }>(node);
        if !property.is_null()
            && !(*property).computed
            && matches!((*property).property_kind, PropertyKind::Init)
            && !(*property).method
            && !(*property).shorthand
            && eq(
                key_name(t, (*property).key, false),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"__proto__".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            )
        {
            has_proto = true;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    let member: *mut Node = match {
        let mut t_2 = rt::room!([f64; 5]);
        rt::temp!(t_3, VectorF64Allocator);
        VectorF64Allocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<f64> {
                __begin: {
                    t_2 = [
                        Tunable::call(LITERAL_MEMBER_PROPERTY_WEIGHT.p()),
                        Tunable::call(LITERAL_MEMBER_METHOD_WEIGHT.p()),
                        Tunable::call(LITERAL_MEMBER_COMPUTED_WEIGHT.p()),
                        Tunable::call(LITERAL_MEMBER_SPREAD_WEIGHT.p()),
                        if has_proto { 0.0 } else { Tunable::call(LITERAL_MEMBER_PROTO_WEIGHT.p()) },
                    ];
                    &raw const t_2
                } as *const f64,
                __size: 5,
            },
        );
        Random::weighted(r, t_3.live())
    } {
        0 => {
            let mut computed = false;
            let key = literal_key(t, CodeGen::property_name(cg), &raw mut computed);
            if !computed
                && eq(
                    key_name(t, key, false),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"__proto__".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                )
            {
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
    VectorNodePtrAllocator::push_back((*ctx).member_out, member);
    true
}
