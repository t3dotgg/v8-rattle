// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/types.cc, src/torque/types.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::set;
use crate::lib::algorithm::{__unwrap_iter_impl, reverse_ptr___wrap_iter, sort};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapAggregateType, MapIteratorAggregateType, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    MaybeSpecializationKey, NULLOPT, OptionalMoveBaseI32Pair, OptionalNameAndType, OptionalStringBasicString,
    OptionalUsizeTuple, __optional_destruct_base, __optional_storage_base, eq_value_3, optional, optional_2,
    optional_3,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::{SetStringString, SetType};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, add_string_string_copy, eq_str, string};
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type, make_tuple_with_2_args_2, tie_with_2_args};
use crate::lib::utility::pair;
use crate::lib::vector::{LabelDeclarationVector, NameVector, TypeVector, vector};
use crate::src::base::bits::which_power_of_two;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags, Flags, bitand_4};
use crate::src::base::hashing::{HashValueWithValue, hash_value_value};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{DOUBLE_SIZE, INT32_SIZE, INT64_SIZE, UINT16_SIZE, UINT64_SIZE, UINT8_SIZE};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AssignmentExpression, BitFieldStructDeclaration, BlockStatement, ClassDeclaration, ClassFieldIndexInfo, Expression,
    Identifier, IdentifierExpression, InstanceTypeConstraints, Statement, StructDeclaration, TypeExpression,
    make_call_expression, make_call_expression_string, make_const_declaration_statement, make_field_access_expression,
    make_identifier_expression, make_identifier_expression_vector, make_node_assignment_expression,
    make_node_element_access_expression_identifier_expression, make_node_expression_statement_ptr,
    make_node_identifier_expression_identifier, make_node_identifier_str, make_node_integer_literal_expression,
    make_node_precomputed_type_expression_class_type, make_node_precomputed_type_expression_type,
    make_node_return_statement_expression, make_node_string_literal_expression, make_node_vector_2, print_identifier,
};
use crate::src::torque::constants::{
    AbstractTypeFlag, CONSTEXPR_BOOL_TYPE_STRING, ClassFlag, FLOAT32_TYPE_STRING, FLOAT64_TYPE_STRING,
    FieldSynchronization, NEVER_TYPE_STRING, StructFlag, VOID_TYPE_STRING,
};
use crate::src::torque::copies::lib::algorithm::copy_if_method;
use crate::src::torque::copies::lib::optional::{eq_stack_range, eq_string, ne_struct_type};
use crate::src::torque::copies::lib::tuple::{TupleUsizeString, get};
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::copies::src::base::hashing::hash_combine_usize;
use crate::src::torque::declarable::{CurrentScope, GenericType, Macro, Method, Namespace, Scope, TorqueMacro, TypeAlias};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::{GlobalContext, TargetArchitecture};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, OpShl, ResidueClass, StackRange, camelify_string, erase_if, error, error_3,
    error_i8_i8, error_with_arg, print_comma_separated_list_type_vector, report_error, report_error_3, report_error_4,
    report_error_i8, report_error_with_2_args, report_error_with_6_args, report_error_with_8_args,
    report_error_with_arg, string_literal_quote, string_starts_with, to_string_type,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase {
    pub vptr: Ptr<rt::Table>,
    pub kind: TypeBaseKind,
}

impl TypeBase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(TYPE_BASE_VTABLE)), kind: other.kind }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeBaseKind {
    TopType,
    AbstractType,
    BuiltinPointerType,
    UnionType,
    BitFieldStructType,
    StructType,
    ClassType,
}

impl TypeBase {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn is_top_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::TopType) }

    #[inline]
    pub unsafe fn is_abstract_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::AbstractType) }

    #[inline]
    pub unsafe fn is_builtin_pointer_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::BuiltinPointerType) }

    #[inline]
    pub unsafe fn is_union_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::UnionType) }

    #[inline]
    pub unsafe fn is_bit_field_struct_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::BitFieldStructType) }

    #[inline]
    pub unsafe fn is_struct_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::StructType) }

    #[inline]
    pub unsafe fn is_class_type(&self) -> bool { matches!(self.kind(), TypeBaseKind::ClassType) }

    #[inline]
    pub unsafe fn is_aggregate_type(&self) -> bool { self.is_struct_type() || self.is_class_type() }

    #[inline]
    pub unsafe fn new(kind: TypeBaseKind) -> Self { Self { vptr: Ptr::new(rt::table!(TYPE_BASE_VTABLE)), kind } }

    #[inline]
    pub unsafe fn kind(&self) -> TypeBaseKind { self.kind }
}

pub static TYPE_BASE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque8TypeBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBaseVtable {
    pub destroy: unsafe fn(*mut TypeBase),
    pub delete: unsafe fn(*mut TypeBase),
}

impl rt::Destroy for TypeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeBase) { TypeBase::destroy(&*this) }
}

pub static TYPE_BASE_VTABLE: rt::Const<(rt::VTable<TypeBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TypeBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationKey<T> {
    pub generic: Ptr<T>,
    pub specialized_types: TypeVector,
}

impl<T: Copy> SpecializationKey<T> {
    #[inline]
    pub unsafe fn destroy(&self) { self.specialized_types.destroy_3(); }
}

impl SpecializationKey<GenericType> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { generic: other.generic, specialized_types: TypeVector::new_move(other.specialized_types.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { generic: other.generic, specialized_types: TypeVector::new_copy_2(other.specialized_types.p()) }
    }
}

rt::forward!(SpecializationKey<GenericType> as NewWithZone<Ptr<SpecializationKey<GenericType>>, false, (), (), (), false>: new(other: Ptr<SpecializationKey<GenericType>>) -> Self = Self::new_move);

impl<T: Copy> rt::Destroy for SpecializationKey<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationKey<T>) { SpecializationKey::<T>::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeChecker {
    /// The type of the object. This string is not guaranteed to correspond to a
    /// C++ class, but just to a type checker function: for any type "Foo" here,
    /// the function IsFoo must exist.
    pub type_: string,
    /// If {type} is "MaybeObject", then {weak_ref_to} indicates the corresponding
    /// strong object type. Otherwise, {weak_ref_to} is empty.
    pub weak_ref_to: string,
}

impl TypeChecker {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { type_: string::new_copy(other.type_.p()), weak_ref_to: string::new_copy(other.weak_ref_to.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { type_: string::new_move(other.type_.p()), weak_ref_to: string::new_move(other.weak_ref_to.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.type_.assign_move(other.type_.p());
        self.weak_ref_to.assign_move(other.weak_ref_to.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.type_.assign_str_str_2(other.type_.p());
        self.weak_ref_to.assign_str_str_2(other.weak_ref_to.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.weak_ref_to.destroy();
        self.type_.destroy();
    }
}

rt::forward!(TypeChecker as NewWithZone<Ptr<TypeChecker>, false, (), (), (), false>: new(other: Ptr<TypeChecker>) -> Self = Self::new_move);

impl rt::Destroy for TypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeChecker) { TypeChecker::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    pub base: TypeBase,
    /// If {parent} is not nullptr, then this type is a subtype of {parent}.
    pub parent: Ptr<Type>,
    pub aliases: SetStringString,
    pub id: usize,
    pub specialized_from: MaybeSpecializationKey,
    pub constexpr_version: Ptr<Type>,
}

rt::derives!(Type, base: TypeBase);

impl Type {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TYPE_VTABLE));
        self.specialized_from.destroy();
        self.aliases.destroy_4();
        TypeBase::destroy(self);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandleKind {
    Indirect,
    Direct,
}

impl Type {
    #[inline(always)]
    pub unsafe fn dyn_is_subtype_of(&self, supertype: Ptr<Self>) -> bool {
        ((*self.p().cast::<Ptr<TypeVtable>>()).is_subtype_of)(self.p().raw(), supertype.raw())
    }

    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Self> { self.parent }

    #[inline]
    pub unsafe fn is_void(&self) -> bool {
        self.is_abstract_name(Ptr::to(
            &mut rt::scoped(string::with_value(*VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline]
    pub unsafe fn is_never(&self) -> bool {
        self.is_abstract_name(Ptr::to(
            &mut rt::scoped(string::with_value(*NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline]
    pub unsafe fn is_constexpr_bool(&self) -> bool {
        self.is_abstract_name(Ptr::to(
            &mut rt::scoped(string::with_value(*CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline]
    pub unsafe fn is_void_or_never(&self) -> bool { self.is_void() || self.is_never() }

    #[inline]
    pub unsafe fn is_float32(&self) -> bool {
        self.is_abstract_name(Ptr::to(
            &mut rt::scoped(string::with_value(*FLOAT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline]
    pub unsafe fn is_float64(&self) -> bool {
        self.is_abstract_name(Ptr::to(
            &mut rt::scoped(string::with_value(*FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>))).0,
        ))
    }

    #[inline(always)]
    pub unsafe fn dyn_is_constexpr(&self) -> bool {
        ((*self.p().cast::<Ptr<TypeVtable>>()).is_constexpr)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_constexpr(&self) -> bool {
        // DCHECK(!parent()->is_constexpr());
        if !self.parent().is_null() {}
        false
    }

    #[inline(always)]
    pub unsafe fn dyn_is_transient(&self) -> bool {
        ((*self.p().cast::<Ptr<TypeVtable>>()).is_transient)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_transient(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_non_constexpr_version(&self) -> Ptr<Self> {
        Ptr::new(((*self.p().cast::<Ptr<TypeVtable>>()).non_constexpr_version)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn non_constexpr_version(&self) -> Ptr<Self> { self.p() }

    #[inline(always)]
    pub unsafe fn dyn_get_constexpr_generated_type_name(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).get_constexpr_generated_type_name)(ret.raw(), self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        ((*self.p().cast::<Ptr<TypeVtable>>()).get_type_checkers)(ret.raw(), self.p().raw())
    }

    #[inline]
    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        *ret.m() = vector::new();
    }

    #[inline(always)]
    pub unsafe fn dyn_get_runtime_type(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).get_runtime_type)(ret.raw(), self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn dyn_get_debug_type(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).get_debug_type)(ret.raw(), self.p().raw()))
    }

    #[inline]
    pub unsafe fn add_alias(&self, alias: Ptr<string>) { self.aliases.insert_string(alias); }

    #[inline]
    pub unsafe fn id(&self) -> usize { self.id }

    #[inline]
    pub unsafe fn get_specialized_from(&self) -> Ptr<MaybeSpecializationKey> { self.specialized_from.p() }

    #[inline(always)]
    pub unsafe fn dyn_set_constexpr_version(&self, type_: Ptr<Self>) {
        ((*self.p().cast::<Ptr<TypeVtable>>()).set_constexpr_version)(self.p().raw(), type_.raw())
    }

    #[inline]
    pub unsafe fn set_constexpr_version(&self, type_: Ptr<Self>) { self.m().constexpr_version = type_; }

    #[inline(always)]
    pub unsafe fn dyn_constexpr_version(&self) -> Ptr<Self> {
        Ptr::new(((*self.p().cast::<Ptr<TypeVtable>>()).constexpr_version)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn constexpr_version(&self) -> Ptr<Self> {
        if !self.constexpr_version.is_null() {
            return self.constexpr_version;
        }
        if self.dyn_is_constexpr() {
            return self.p();
        }
        if !self.parent().is_null() {
            return self.parent().dyn_constexpr_version();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn set_parent(&self, t: Ptr<Self>) { self.m().parent = t; }

    #[inline(always)]
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).to_explicit_string)(ret.raw(), self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).get_generated_type_name_impl)(ret.raw(), self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).get_generated_t_node_type_name_impl)(ret.raw(), self.p().raw()))
    }

    #[inline(always)]
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).simple_name_impl)(ret.raw(), self.p().raw()))
    }
}

pub static TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque4TypeE",
    TYPE_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeVtable {
    pub destroy: unsafe fn(*mut Type),
    pub delete: unsafe fn(*mut Type),
    pub is_subtype_of: unsafe fn(*const Type, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const Type),
    pub is_constexpr: unsafe fn(*const Type) -> bool,
    pub is_transient: unsafe fn(*const Type) -> bool,
    pub non_constexpr_version: unsafe fn(*const Type) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const Type),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const Type),
    pub get_runtime_type: unsafe fn(*mut string, *const Type),
    pub get_debug_type: unsafe fn(*mut string, *const Type),
    pub set_constexpr_version: unsafe fn(*const Type, *const Type),
    pub constexpr_version: unsafe fn(*const Type) -> *const Type,
    pub alignment_log2: unsafe fn(*const Type) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const Type),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const Type),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const Type),
    pub simple_name_impl: unsafe fn(*mut string, *const Type),
}

impl rt::Destroy for Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut Type) { Type::destroy(&*this) }
}

pub static TYPE_VTABLE: rt::Const<(rt::VTable<TypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { (*p0).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { (*p1).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { (*p0).is_constexpr() },
        is_transient: |p0| unsafe { (*p0).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = (*p0).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe { (*p1).get_constexpr_generated_type_name(Ptr::new(p0)) },
        get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { (*p1).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { (*p1).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { (*p0).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = (*p0).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { (*p0).alignment_log2() },
        to_explicit_string: |p0, p1| rt::pure_virtual(),
        get_generated_type_name_impl: |p0, p1| rt::pure_virtual(),
        get_generated_t_node_type_name_impl: |p0, p1| rt::pure_virtual(),
        simple_name_impl: |p0, p1| rt::pure_virtual(),
    },
},));

#[inline]
pub unsafe fn hash_value(types: Ptr<TypeVector>) -> usize {
    let mut hash: usize = 0;
    for t in rt::values(types.begin().__i, types.end().__i) {
        hash = hash_combine_usize(hash, t.p());
    }
    hash
}

rt::forward!(Ptr<TypeVector> as HashValueWithValue: hash_value(types: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndType {
    pub name: string,
    pub type_: Ptr<Type>,
}

impl NameAndType {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: string::new_move(other.name.p()), type_: other.type_ }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { name: string::new_copy(other.name.p()), type_: other.type_ }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.name.assign_move(other.name.p());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.name.assign_str_str_2(other.name.p());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

rt::forward!(NameAndType as NewWithZone<Ptr<NameAndType>, false, (), (), (), false>: new(other: Ptr<NameAndType>) -> Self = Self::new_copy);

impl rt::Destroy for NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameAndType) { NameAndType::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Field {
    pub pos: SourcePosition,
    pub aggregate: Ptr<AggregateType>,
    pub index: optional_3<ClassFieldIndexInfo>,
    pub name_and_type: NameAndType,
    /// The byte offset of this field from the beginning of the containing class or
    /// struct. Most structs are never packed together in memory, and are only used
    /// to hold a batch of related CSA TNode values, in which case |offset| is
    /// irrelevant.
    /// The offset may be unknown because the field is after an indexed field or
    /// because we don't support the struct field for on-heap layouts.
    pub offset: optional_2<usize>,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub index_is_constant: bool,
    pub synchronization: FieldSynchronization,
}

impl Field {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            pos: other.pos,
            aggregate: other.aggregate,
            index: other.index,
            name_and_type: NameAndType::new_copy(other.name_and_type.p()),
            offset: other.offset,
            custom_weak_marking: other.custom_weak_marking,
            const_qualified: other.const_qualified,
            index_is_constant: other.index_is_constant,
            synchronization: other.synchronization,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            pos: other.pos,
            aggregate: other.aggregate,
            index: other.index,
            name_and_type: NameAndType::new_move(other.name_and_type.p()),
            offset: other.offset,
            custom_weak_marking: other.custom_weak_marking,
            const_qualified: other.const_qualified,
            index_is_constant: other.index_is_constant,
            synchronization: other.synchronization,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pos = other.pos;
        self.m().aggregate = other.aggregate;
        self.m().index = other.index;
        self.name_and_type.assign(other.name_and_type.p());
        self.m().offset = other.offset;
        self.m().custom_weak_marking = other.custom_weak_marking;
        self.m().const_qualified = other.const_qualified;
        self.m().index_is_constant = other.index_is_constant;
        self.m().synchronization = other.synchronization;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pos = other.pos;
        self.m().aggregate = other.aggregate;
        self.m().index = other.index;
        self.name_and_type.assign_move(other.name_and_type.p());
        self.m().offset = other.offset;
        self.m().custom_weak_marking = other.custom_weak_marking;
        self.m().const_qualified = other.const_qualified;
        self.m().index_is_constant = other.index_is_constant;
        self.m().synchronization = other.synchronization;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name_and_type.destroy(); }
}

rt::forward!(Field as NewWithZone<Ptr<Field>, false, (), (), (), false>: new(other: Ptr<Field>) -> Self = Self::new_copy);

impl rt::Destroy for Field {
    #[inline(always)]
    unsafe fn destroy(this: *mut Field) { Field::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopType {
    pub base: Type,
    pub reason: string,
    pub source_type: Ptr<Type>,
}

rt::derives!(TopType, base: Type);

impl TopType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TopTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.reason.destroy();
        Type::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_top_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) { unreachable!() }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(self.source_type.get_generated_t_node_type_name(ret));
    }

    #[inline]
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) {
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                add_str(t_2.p(), c"inaccessible ".p(), {
                    rt::ok!(self.source_type.to_string(t.p()));
                    t.live()
                });
                t_2.live()
            });
        }
        s.str(ret);
    }

    #[inline]
    pub unsafe fn source_type(&self) -> Ptr<Type> { self.source_type }

    #[inline]
    pub unsafe fn reason(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.reason.p()); }

    #[inline]
    pub unsafe fn construct(&self, reason: Ptr<string>, source_type: Ptr<Type>) {
        Type::construct(
            self,
            TypeBaseKind::TopType,
            Ptr::null(),
            Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
        );

        self.m().vptr = Ptr::new(rt::table!(TOP_TYPE_VTABLE));
        self.m().reason = string::new_move(reason);
        self.m().source_type = source_type;
    }

    #[inline]
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) {
        *ret.m() = string::with_value(c"TopType".p(), rt::zeroed!(allocator<i8>));
    }
}

pub static TOP_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7TopTypeE",
    TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopTypeVtable {
    pub destroy: unsafe fn(*mut TopType),
    pub delete: unsafe fn(*mut TopType),
    pub is_subtype_of: unsafe fn(*const TopType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const TopType),
    pub is_constexpr: unsafe fn(*const TopType) -> bool,
    pub is_transient: unsafe fn(*const TopType) -> bool,
    pub non_constexpr_version: unsafe fn(*const TopType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const TopType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const TopType),
    pub get_runtime_type: unsafe fn(*mut string, *const TopType),
    pub get_debug_type: unsafe fn(*mut string, *const TopType),
    pub set_constexpr_version: unsafe fn(*const TopType, *const Type),
    pub constexpr_version: unsafe fn(*const TopType) -> *const Type,
    pub alignment_log2: unsafe fn(*const TopType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const TopType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const TopType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const TopType),
    pub simple_name_impl: unsafe fn(*mut string, *const TopType),
}

pub static TOP_TYPE_VTABLE: rt::Const<(rt::VTable<TopTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TOP_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TopTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
        is_transient: |p0| unsafe { Ptr::new(p0 as *mut Type).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
        },
        get_type_checkers: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
        to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractType {
    pub base: Type,
    pub flags: AbstractTypeFlags,
    pub name: string,
    pub generated_type: string,
    pub non_constexpr_version: Ptr<Type>,
}

rt::derives!(AbstractType, base: Type);

impl AbstractType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AbstractTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generated_type.destroy();
        self.name.destroy();
        Type::destroy(self);
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }

    #[inline]
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.name()); }

    #[inline]
    pub unsafe fn is_constexpr(&self) -> bool {
        let is_constexpr = bitand_4(self.flags, AbstractTypeFlag::Constexpr).to_mask_type() != 0;
        rt::dcheck!(!!self.non_constexpr_version.is_null() || is_constexpr);
        is_constexpr
    }

    #[inline]
    pub unsafe fn non_constexpr_version(&self) -> Ptr<Type> {
        if !self.non_constexpr_version.is_null() {
            return self.non_constexpr_version;
        }
        if !self.is_constexpr() {
            return self.p().cast();
        }
        if !self.parent().is_null() {
            return self.parent().dyn_non_constexpr_version();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        parent: Ptr<Type>,
        flags: AbstractTypeFlags,
        name: Ptr<string>,
        generated_type: Ptr<string>,
        non_constexpr_version: Ptr<Type>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) {
        {
            rt::temp!(t, MaybeSpecializationKey);
            Type::construct(self, TypeBaseKind::AbstractType, parent, {
                t.p().construct_copy(specialized_from);
                t.live()
            });
        }

        self.m().vptr = Ptr::new(rt::table!(ABSTRACT_TYPE_VTABLE));
        self.m().flags = flags;
        self.m().name = string::new_copy(name);

        self.m().generated_type = string::new_copy(generated_type);
        self.m().non_constexpr_version = non_constexpr_version;
        // DCHECK_EQ(parent->is_constexpr(), is_constexpr());
        if !parent.is_null() {}
        // DCHECK_EQ(is_constexpr_name(name), is_constexpr());
        // DCHECK_IMPLIES(non_constexpr_version != nullptr, is_constexpr());
        // DCHECK(!(is_constexpr() && (flags & AbstractTypeFlag::Transient)));
    }

    #[inline]
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) {
        if self.is_constexpr() {
            let non_constexpr_version: Ptr<Type> = self.non_constexpr_version();
            if non_constexpr_version.is_null() {
                {
                    report_error_with_2_args::<[i8; 49], _>(
                        Ptr::new(rt::literal(b"Cannot find non-constexpr type corresponding to \0")),
                        self.p(),
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, string);
                add_str(ret, c"constexpr_".p(), {
                    rt::ok!(non_constexpr_version.simple_name(t.p()));
                    t.live()
                });
            }
            return;
        }
        *ret.m() = string::new_copy(self.name());
    }

    #[inline]
    pub unsafe fn is_transient(&self) -> bool { bitand_4(self.flags, AbstractTypeFlag::Transient).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn use_parent_type_checker(&self) -> bool {
        bitand_4(self.flags, AbstractTypeFlag::UseParentTypeChecker).to_mask_type() != 0
    }
}

pub static ABSTRACT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque12AbstractTypeE", TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeVtable {
    pub destroy: unsafe fn(*mut AbstractType),
    pub delete: unsafe fn(*mut AbstractType),
    pub is_subtype_of: unsafe fn(*const AbstractType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const AbstractType),
    pub is_constexpr: unsafe fn(*const AbstractType) -> bool,
    pub is_transient: unsafe fn(*const AbstractType) -> bool,
    pub non_constexpr_version: unsafe fn(*const AbstractType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const AbstractType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const AbstractType),
    pub get_runtime_type: unsafe fn(*mut string, *const AbstractType),
    pub get_debug_type: unsafe fn(*mut string, *const AbstractType),
    pub set_constexpr_version: unsafe fn(*const AbstractType, *const Type),
    pub constexpr_version: unsafe fn(*const AbstractType) -> *const Type,
    pub alignment_log2: unsafe fn(*const AbstractType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const AbstractType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const AbstractType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const AbstractType),
    pub simple_name_impl: unsafe fn(*mut string, *const AbstractType),
}

pub static ABSTRACT_TYPE_VTABLE: rt::Const<(rt::VTable<AbstractTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ABSTRACT_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: AbstractTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { (*p0).is_constexpr() },
        is_transient: |p0| unsafe { (*p0).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = (*p0).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
        },
        get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { (*p0).alignment_log2() },
        to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
    },
},));

/// For now, builtin pointers are restricted to Torque-defined builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerType {
    pub base: Type,
    pub parameter_types: TypeVector,
    pub return_type: Ptr<Type>,
    pub function_pointer_type_id: usize,
}

rt::derives!(BuiltinPointerType, base: Type);

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        Type::construct_copy(self, other.base.p());

        self.m().vptr = Ptr::new(rt::table!(BUILTIN_POINTER_TYPE_VTABLE));
        self.m().parameter_types = TypeVector::new_copy_2(other.parameter_types.p());
        self.m().return_type = other.return_type;
        self.m().function_pointer_type_id = other.function_pointer_type_id;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.parameter_types.destroy_3();
        Type::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_builtin_pointer_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(self.parent().get_generated_type_name(ret));
    }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(self.parent().get_generated_t_node_type_name(ret));
    }

    #[inline]
    pub unsafe fn parameter_types(&self) -> Ptr<TypeVector> { self.parameter_types.p() }

    #[inline]
    pub unsafe fn return_type(&self) -> Ptr<Type> { self.return_type }
}

#[inline]
pub unsafe fn hash_value_builtin_pointer_type(p: Ptr<BuiltinPointerType>) -> usize {
    let mut result: usize = hash_value_value(p.return_type);
    for parameter in rt::values(p.parameter_types.begin().__i, p.parameter_types.end().__i) {
        result = hash_combine_usize(result, parameter.p());
    }
    result
}

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        eq(self.parameter_types.p(), other.parameter_types.p()) && self.return_type == other.return_type
    }

    #[inline]
    pub unsafe fn function_pointer_type_id(&self) -> usize { self.function_pointer_type_id }

    #[inline]
    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        *ret.m() = {
            vector::<TypeChecker, allocator<TypeChecker>>::from_initializer_list_initializer_list_2(initializer_list::<
                TypeChecker,
            >::of(
                &rt::scoped([TypeChecker {
                    type_: string::with_value(c"Smi".p(), rt::zeroed!(allocator<i8>)),
                    weak_ref_to: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
                }])
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        parent: Ptr<Type>,
        parameter_types: Ptr<TypeVector>,
        return_type: Ptr<Type>,
        function_pointer_type_id: usize,
    ) {
        Type::construct(
            self,
            TypeBaseKind::BuiltinPointerType,
            parent,
            Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
        );

        self.m().vptr = Ptr::new(rt::table!(BUILTIN_POINTER_TYPE_VTABLE));
        self.m().parameter_types = TypeVector::new_copy_2(parameter_types);
        self.m().return_type = return_type;
        self.m().function_pointer_type_id = function_pointer_type_id;
    }
}

pub static BUILTIN_POINTER_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18BuiltinPointerTypeE",
        TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerTypeVtable {
    pub destroy: unsafe fn(*mut BuiltinPointerType),
    pub delete: unsafe fn(*mut BuiltinPointerType),
    pub is_subtype_of: unsafe fn(*const BuiltinPointerType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const BuiltinPointerType),
    pub is_constexpr: unsafe fn(*const BuiltinPointerType) -> bool,
    pub is_transient: unsafe fn(*const BuiltinPointerType) -> bool,
    pub non_constexpr_version: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const BuiltinPointerType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const BuiltinPointerType),
    pub get_runtime_type: unsafe fn(*mut string, *const BuiltinPointerType),
    pub get_debug_type: unsafe fn(*mut string, *const BuiltinPointerType),
    pub set_constexpr_version: unsafe fn(*const BuiltinPointerType, *const Type),
    pub constexpr_version: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub alignment_log2: unsafe fn(*const BuiltinPointerType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const BuiltinPointerType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const BuiltinPointerType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const BuiltinPointerType),
    pub simple_name_impl: unsafe fn(*mut string, *const BuiltinPointerType),
}

impl rt::Destroy for BuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPointerType) { BuiltinPointerType::destroy(&*this) }
}

pub static BUILTIN_POINTER_TYPE_VTABLE: rt::Const<(rt::VTable<BuiltinPointerTypeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BUILTIN_POINTER_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BuiltinPointerTypeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
            simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
            is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
            is_transient: |p0| unsafe { Ptr::new(p0 as *mut Type).is_transient() },
            non_constexpr_version: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
                p_.raw() as *const Type
            },
            get_constexpr_generated_type_name: |p0, p1| unsafe {
                Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
            },
            get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
            get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
            get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
            set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
            constexpr_version: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
                p_.raw() as *const Type
            },
            alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
            to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
            get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
            get_generated_t_node_type_name_impl: |p0, p1| unsafe {
                (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
            },
            simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
        },
    },));

rt::forward!(Ptr<BuiltinPointerType> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_builtin_pointer_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeLess {
    pub _empty: u8,
}

impl TypeLess {
    #[inline]
    pub unsafe fn call(self, a: Ptr<Type>, b: Ptr<Type>) -> bool { lt(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType {
    pub base: Type,
    pub types: SetType,
}

rt::derives!(UnionType, base: Type);

impl UnionType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        Type::construct_copy(self, other.base.p());
        self.m().vptr = Ptr::new(rt::table!(UNION_TYPE_VTABLE));
        self.types.construct_move(other.types.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        Type::construct_copy(self, other.cast());

        self.m().vptr = Ptr::new(rt::table!(UNION_TYPE_VTABLE));
        self.types.construct_copy(other.types.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.types.destroy_5();
        Type::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_union_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                ret,
                {
                    add_str(t_2.p(), c"TNode<".p(), {
                        rt::ok!(self.get_generated_t_node_type_name(t.p()));
                        t.live()
                    });
                    t_2.live()
                },
                c">".p(),
            );
        }
    }
}

#[inline]
pub unsafe fn hash_value_union_type(p: Ptr<UnionType>) -> usize {
    let mut result: usize = 0;
    let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = p.types.begin();
    let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = p.types.end();
    while ne_tree_const_iterator(begin, end) {
        let t = *begin.deref();
        result = hash_combine_usize(result, t.p());
        begin.inc();
    }
    result
}

impl UnionType {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { set::eq(self.types.p(), other.types.p()) }

    #[inline]
    pub unsafe fn get_single_member(&self) -> optional_2<Ptr<Type>> {
        if self.types.size() == 1 {
            // DCHECK_EQ(*types.begin(), parent());
            return optional_2::from_value_2(*self.types.begin().deref());
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn is_subtype_of(&self, other: Ptr<Type>) -> bool {
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let member = *begin.deref();
            if !member.dyn_is_subtype_of(other) {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn is_supertype_of(&self, other: Ptr<Type>) -> bool {
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let member = *begin.deref();
            if other.dyn_is_subtype_of(member) {
                return true;
            }
            begin.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn is_transient(&self) -> bool {
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let member = *begin.deref();
            if member.dyn_is_transient() {
                return true;
            }
            begin.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn is_constexpr(&self) -> bool { self.parent().dyn_is_constexpr() }

    #[inline]
    pub unsafe fn non_constexpr_version(&self) -> Ptr<Type> {
        if !self.is_constexpr() {
            return self.p().cast();
        }
        self.parent().dyn_non_constexpr_version()
    }

    #[inline]
    pub unsafe fn extend(&self, mut t: Ptr<Type>) {
        let union_type: Ptr<Self> = Self::dynamic_cast(t.cast());
        if !union_type.is_null() {
            let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> =
                union_type.types.begin();
            let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = union_type.types.end();
            while ne_tree_const_iterator(begin, end) {
                let member = *begin.deref();
                rt::ok!(self.extend(member));
                begin.inc();
            }
        } else {
            if t.dyn_is_subtype_of(self.p().cast()) {
                return;
            }
            self.set_parent(rt::ok!(Type::common_supertype(self.parent(), t)));
            erase_if(self.types.p(), ExtendClosure { t: t.p() });
            self.types.insert_copy_5::<__tree_node<Ptr<Type>, Ptr<Type>>>(t.p());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendClosure {
    pub t: Ptr<Ptr<Type>>,
}

impl ExtendClosure {
    #[inline]
    pub unsafe fn call(&self, member: Ptr<Type>) -> bool { member.dyn_is_subtype_of(*self.t) }
}

impl UnionType {
    #[inline]
    pub unsafe fn from_type(ret: Ptr<Self>, t: Ptr<Type>) {
        let union_type: Ptr<Self> = Self::dynamic_cast(t.cast());
        if !union_type.is_null() {
            ret.construct_copy(union_type);
        } else {
            ret.construct(t);
        }
    }

    #[inline]
    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            {
                let member = *begin.deref();
                let mut sub_result = rt::room!(vector<TypeChecker, allocator<TypeChecker>>);
                member.dyn_get_type_checkers(sub_result.p());
                let _sub_result = rt::guard(sub_result.p());
                ret.insert_copy_with_last_wrap_iter_ptr_3(
                    __wrap_iter::<Ptr<TypeChecker>>::from_ptr(ret.end_mut()),
                    sub_result.begin_mut(),
                    sub_result.end_mut(),
                );
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn construct(&self, t: Ptr<Type>) {
        Type::construct(
            self,
            TypeBaseKind::UnionType,
            t,
            Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
        );

        self.m().vptr = Ptr::new(rt::table!(UNION_TYPE_VTABLE));
        self.types.construct_with_il_initializer_list(initializer_list::of(&[t]), rt::zeroed!(TypeLess));
    }
}

pub static UNION_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque9UnionTypeE", TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeVtable {
    pub destroy: unsafe fn(*mut UnionType),
    pub delete: unsafe fn(*mut UnionType),
    pub is_subtype_of: unsafe fn(*const UnionType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const UnionType),
    pub is_constexpr: unsafe fn(*const UnionType) -> bool,
    pub is_transient: unsafe fn(*const UnionType) -> bool,
    pub non_constexpr_version: unsafe fn(*const UnionType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const UnionType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const UnionType),
    pub get_runtime_type: unsafe fn(*mut string, *const UnionType),
    pub get_debug_type: unsafe fn(*mut string, *const UnionType),
    pub set_constexpr_version: unsafe fn(*const UnionType, *const Type),
    pub constexpr_version: unsafe fn(*const UnionType) -> *const Type,
    pub alignment_log2: unsafe fn(*const UnionType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const UnionType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const UnionType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const UnionType),
    pub simple_name_impl: unsafe fn(*mut string, *const UnionType),
}

impl rt::Destroy for UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnionType) { UnionType::destroy(&*this) }
}

pub static UNION_TYPE_VTABLE: rt::Const<(rt::VTable<UnionTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: UNION_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: UnionTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { (*p0).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { (*p0).is_constexpr() },
        is_transient: |p0| unsafe { (*p0).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = (*p0).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe { (*p1).get_constexpr_generated_type_name(Ptr::new(p0)) },
        get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { (*p1).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { (*p1).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
        to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
    },
},));

rt::forward!(Ptr<UnionType> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_union_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitField {
    pub pos: SourcePosition,
    pub name_and_type: NameAndType,
    pub offset: i32,
    pub num_bits: i32,
}

impl BitField {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            pos: other.pos,
            name_and_type: NameAndType::new_copy(other.name_and_type.p()),
            offset: other.offset,
            num_bits: other.num_bits,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            pos: other.pos,
            name_and_type: NameAndType::new_move(other.name_and_type.p()),
            offset: other.offset,
            num_bits: other.num_bits,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pos = other.pos;
        self.name_and_type.assign(other.name_and_type.p());
        self.m().offset = other.offset;
        self.m().num_bits = other.num_bits;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().pos = other.pos;
        self.name_and_type.assign_move(other.name_and_type.p());
        self.m().offset = other.offset;
        self.m().num_bits = other.num_bits;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name_and_type.destroy(); }
}

rt::forward!(BitField as NewWithZone<Ptr<BitField>, false, (), (), (), false>: new(other: Ptr<BitField>) -> Self = Self::new_move);

impl rt::Destroy for BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitField) { BitField::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructType {
    pub base: Type,
    pub namespace: Ptr<Namespace>,
    pub decl: Ptr<BitFieldStructDeclaration>,
    pub fields: vector<BitField, allocator<BitField>>,
}

rt::derives!(BitFieldStructType, base: Type);

impl BitFieldStructType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BitFieldStructTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.fields.destroy_4();
        Type::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_bit_field_struct_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(self.parent().get_generated_type_name(ret));
    }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        rt::ok!(self.parent().get_generated_t_node_type_name(ret));
    }

    #[inline]
    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        self.parent().dyn_get_type_checkers(ret);
    }

    #[inline]
    pub unsafe fn set_constexpr_version(&self, p1: Ptr<Type>) { unreachable!() }

    #[inline]
    pub unsafe fn constexpr_version(&self) -> Ptr<Type> { self.parent().dyn_constexpr_version() }

    #[inline]
    pub unsafe fn register_field(&self, field: Ptr<BitField>) { self.fields.push_back_move_5(field); }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.decl.name.value.p() }

    #[inline]
    pub unsafe fn fields(&self) -> Ptr<vector<BitField, allocator<BitField>>> { self.fields.p() }

    #[inline]
    pub unsafe fn cpp_scope(&self) -> Ptr<OptionalStringBasicString> { self.decl.cpp_scope.p() }

    #[inline]
    pub unsafe fn get_position(&self) -> SourcePosition { self.decl.pos }

    #[inline]
    pub unsafe fn construct(&self, nspace: Ptr<Namespace>, parent: Ptr<Type>, decl: Ptr<BitFieldStructDeclaration>) {
        Type::construct(
            self,
            TypeBaseKind::BitFieldStructType,
            parent,
            Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
        );

        self.m().vptr = Ptr::new(rt::table!(BIT_FIELD_STRUCT_TYPE_VTABLE));
        self.m().namespace = nspace;
        self.m().decl = decl;
        self.m().fields = vector::<BitField, allocator<BitField>>::new();
    }

    #[inline]
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.name()); }
}

pub static BIT_FIELD_STRUCT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18BitFieldStructTypeE",
        TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructTypeVtable {
    pub destroy: unsafe fn(*mut BitFieldStructType),
    pub delete: unsafe fn(*mut BitFieldStructType),
    pub is_subtype_of: unsafe fn(*const BitFieldStructType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const BitFieldStructType),
    pub is_constexpr: unsafe fn(*const BitFieldStructType) -> bool,
    pub is_transient: unsafe fn(*const BitFieldStructType) -> bool,
    pub non_constexpr_version: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const BitFieldStructType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const BitFieldStructType),
    pub get_runtime_type: unsafe fn(*mut string, *const BitFieldStructType),
    pub get_debug_type: unsafe fn(*mut string, *const BitFieldStructType),
    pub set_constexpr_version: unsafe fn(*const BitFieldStructType, *const Type),
    pub constexpr_version: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub alignment_log2: unsafe fn(*const BitFieldStructType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const BitFieldStructType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const BitFieldStructType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const BitFieldStructType),
    pub simple_name_impl: unsafe fn(*mut string, *const BitFieldStructType),
}

pub static BIT_FIELD_STRUCT_TYPE_VTABLE: rt::Const<(rt::VTable<BitFieldStructTypeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BIT_FIELD_STRUCT_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BitFieldStructTypeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
            simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
            is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
            is_transient: |p0| unsafe { Ptr::new(p0 as *mut Type).is_transient() },
            non_constexpr_version: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
                p_.raw() as *const Type
            },
            get_constexpr_generated_type_name: |p0, p1| unsafe {
                Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
            },
            get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
            get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
            get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
            set_constexpr_version: |p0, p1| unsafe { (*p0).set_constexpr_version(Ptr::new(p1)) },
            constexpr_version: |p0| unsafe {
                let p_ = (*p0).constexpr_version();
                p_.raw() as *const Type
            },
            alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
            to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
            get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
            get_generated_t_node_type_name_impl: |p0, p1| unsafe {
                (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
            },
            simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateType {
    pub base: Type,
    pub is_finalized: bool,
    pub fields: vector<Field, allocator<Field>>,
    pub namespace: Ptr<Namespace>,
    pub name: string,
    pub methods: vector<Ptr<Method>, allocator<Ptr<Method>>>,
}

rt::derives!(AggregateType, base: Type);

impl AggregateType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AggregateTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(AGGREGATE_TYPE_VTABLE));
        self.methods.destroy_3();
        self.name.destroy();
        self.fields.destroy_4();
        Type::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_aggregate_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) { unreachable!() }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) { unreachable!() }

    #[inline(always)]
    pub unsafe fn finalize(&self) { rt::ok!(((*self.p().cast::<Ptr<AggregateTypeVtable>>()).finalize)(self.p().raw())) }

    #[inline]
    pub unsafe fn fields(&self) -> Ptr<vector<Field, allocator<Field>>> {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        self.fields.p()
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<string> { self.name.p() }

    #[inline]
    pub unsafe fn nspace(&self) -> Ptr<Namespace> { self.namespace }

    #[inline]
    pub unsafe fn register_field(&self, field: Ptr<Field>) -> Ptr<Field> {
        self.fields.push_back_copy_6(field);
        self.fields.back_mut()
    }

    #[inline]
    pub unsafe fn register_method(&self, method: Ptr<Method>) { self.methods.push_back_copy_4(method); }

    #[inline]
    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        *ret.m() = {
            vector::<TypeChecker, allocator<TypeChecker>>::from_initializer_list_initializer_list_2(initializer_list::<
                TypeChecker,
            >::of(
                &rt::scoped([TypeChecker {
                    type_: string::new_copy(self.name.p()),
                    weak_ref_to: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
                }])
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: TypeBaseKind,
        parent: Ptr<Type>,
        nspace: Ptr<Namespace>,
        name: Ptr<string>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) {
        {
            rt::temp!(t, MaybeSpecializationKey);
            Type::construct(self, kind, parent, {
                t.p().construct_copy(specialized_from);
                t.live()
            });
        }

        self.m().vptr = Ptr::new(rt::table!(AGGREGATE_TYPE_VTABLE));
        self.m().is_finalized = false;
        self.m().fields = vector::<Field, allocator<Field>>::new();

        self.m().namespace = nspace;
        self.m().name = string::new_copy(name);

        self.m().methods = vector::<Ptr<Method>, allocator<Ptr<Method>>>::new();
    }

    #[inline]
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.name.p()); }
}

pub static AGGREGATE_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13AggregateTypeE", TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateTypeVtable {
    pub destroy: unsafe fn(*mut AggregateType),
    pub delete: unsafe fn(*mut AggregateType),
    pub is_subtype_of: unsafe fn(*const AggregateType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const AggregateType),
    pub is_constexpr: unsafe fn(*const AggregateType) -> bool,
    pub is_transient: unsafe fn(*const AggregateType) -> bool,
    pub non_constexpr_version: unsafe fn(*const AggregateType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const AggregateType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const AggregateType),
    pub get_runtime_type: unsafe fn(*mut string, *const AggregateType),
    pub get_debug_type: unsafe fn(*mut string, *const AggregateType),
    pub set_constexpr_version: unsafe fn(*const AggregateType, *const Type),
    pub constexpr_version: unsafe fn(*const AggregateType) -> *const Type,
    pub alignment_log2: unsafe fn(*const AggregateType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const AggregateType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const AggregateType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const AggregateType),
    pub simple_name_impl: unsafe fn(*mut string, *const AggregateType),
    pub finalize: unsafe fn(*const AggregateType),
    pub register_field: unsafe fn(*mut AggregateType, *mut Field) -> *const Field,
}

impl rt::Destroy for AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateType) { AggregateType::destroy(&*this) }
}

pub static AGGREGATE_TYPE_VTABLE: rt::Const<(rt::VTable<AggregateTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AGGREGATE_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: AggregateTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
        is_transient: |p0| unsafe { Ptr::new(p0 as *mut Type).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
        },
        get_type_checkers: |p0, p1| unsafe { (*p1).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
        to_explicit_string: |p0, p1| rt::pure_virtual(),
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
        finalize: |p0| rt::pure_virtual(),
        register_field: |p0, p1| unsafe {
            let p_ = (*p0).register_field(Ptr::new(p1));
            p_.raw() as *const Field
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub base: AggregateType,
    pub decl: Ptr<StructDeclaration>,
    pub generated_type_name: string,
}

rt::derives!(StructType, base: AggregateType);

impl StructType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StructTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generated_type_name.destroy();
        AggregateType::destroy(self);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassificationFlag {
    Empty = 0,
    StrongTagged = 1 << 0,
    WeakTagged = 1 << 1,
    Untagged = 1 << 2,
}

impl StructType {
    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_struct_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_struct_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }
}

pub static STRUCT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque10StructTypeE",
        AGGREGATE_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeVtable {
    pub destroy: unsafe fn(*mut StructType),
    pub delete: unsafe fn(*mut StructType),
    pub is_subtype_of: unsafe fn(*const StructType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const StructType),
    pub is_constexpr: unsafe fn(*const StructType) -> bool,
    pub is_transient: unsafe fn(*const StructType) -> bool,
    pub non_constexpr_version: unsafe fn(*const StructType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const StructType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const StructType),
    pub get_runtime_type: unsafe fn(*mut string, *const StructType),
    pub get_debug_type: unsafe fn(*mut string, *const StructType),
    pub set_constexpr_version: unsafe fn(*const StructType, *const Type),
    pub constexpr_version: unsafe fn(*const StructType) -> *const Type,
    pub alignment_log2: unsafe fn(*const StructType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const StructType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const StructType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const StructType),
    pub simple_name_impl: unsafe fn(*mut string, *const StructType),
    pub finalize: unsafe fn(*const StructType),
    pub register_field: unsafe fn(*mut StructType, *mut Field) -> *const Field,
}

pub static STRUCT_TYPE_VTABLE: rt::Const<(rt::VTable<StructTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: STRUCT_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: StructTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
        is_transient: |p0| unsafe { Ptr::new(p0 as *mut Type).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
        },
        get_type_checkers: |p0, p1| unsafe { Ptr::new(p1 as *mut AggregateType).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { (*p0).alignment_log2() },
        to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            Ptr::new(p1 as *mut AggregateType).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { (*p1).simple_name_impl(Ptr::new(p0)) },
        finalize: |p0| unsafe { (*p0).finalize() },
        register_field: |p0, p1| unsafe {
            let p_ = Ptr::new(p0 as *mut AggregateType).register_field(Ptr::new(p1));
            p_.raw() as *const Field
        },
    },
},));

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectSlotKind {
    NoPointer,
    StrongPointer,
    MaybeObjectPointer,
    CustomWeakPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassType {
    pub base: AggregateType,
    pub header_size: usize,
    pub size: ResidueClass,
    pub flags: ClassFlags,
    pub generates: string,
    pub decl: Ptr<ClassDeclaration>,
    pub alias: Ptr<TypeAlias>,
    pub own_instance_type: optional_2<i32>,
    pub instance_type_range: optional<pair<i32, i32>, OptionalMoveBaseI32Pair>,
}

rt::derives!(ClassType, base: AggregateType);

impl ClassType {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ClassTypeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generates.destroy();
        AggregateType::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_class_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    pub unsafe fn dynamic_cast_mut(declarable: Ptr<TypeBase>) -> Ptr<Self> {
        if declarable.is_null() {
            return Ptr::null();
        }
        if !declarable.is_class_type() {
            return Ptr::null();
        }
        declarable.cast()
    }

    #[inline]
    // DCHECK(declarable->Is##x());
    pub unsafe fn cast(declarable: Ptr<TypeBase>) -> Ptr<Self> { declarable.cast() }

    #[inline]
    pub unsafe fn is_extern(&self) -> bool { bitand_4(self.flags, ClassFlag::Extern).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn do_not_generate_instance_type_check(&self) -> bool {
        bitand_4(self.flags, ClassFlag::DoNotGenerateInstanceTypeCheck).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_transient(&self) -> bool { bitand_4(self.flags, ClassFlag::Transient).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn is_abstract(&self) -> bool { bitand_4(self.flags, ClassFlag::Abstract).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn is_layout_defined_in_cpp(&self) -> bool {
        bitand_4(self.flags, ClassFlag::CppObjectLayoutDefinition).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn has_same_instance_type_as_parent(&self) -> bool {
        bitand_4(self.flags, ClassFlag::HasSameInstanceTypeAsParent).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn should_generate_cpp_object_layout_definition_asserts(&self) -> bool {
        bitand_4(self.flags, ClassFlag::CppObjectLayoutDefinition).to_mask_type() != 0
            && bitand_4(self.flags, ClassFlag::GenerateCppClassDefinitions).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn should_export(&self) -> bool { bitand_4(self.flags, ClassFlag::Export).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn is_shape(&self) -> bool { bitand_4(self.flags, ClassFlag::IsShape).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn header_size(&self) -> usize {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        self.header_size
    }

    #[inline]
    pub unsafe fn size(&self) -> ResidueClass {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        self.size
    }

    #[inline]
    pub unsafe fn get_super_class(&self) -> Ptr<Self> {
        if self.parent().is_null() {
            return Ptr::null();
        }
        if self.parent().is_class_type() { Self::dynamic_cast(self.parent().cast()) } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn register_field(&self, field: Ptr<Field>) -> Ptr<Field> {
        AggregateType::register_field(self, Ptr::to(&mut rt::scoped(Field::new_copy(field)).0))
    }

    #[inline]
    pub unsafe fn get_instance_type_constraints(&self) -> Ptr<InstanceTypeConstraints> {
        self.decl.instance_type_constraints.p()
    }

    #[inline]
    pub unsafe fn is_highest_instance_type_within_parent(&self) -> bool {
        bitand_4(self.flags, ClassFlag::HighestInstanceTypeWithinParent).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_lowest_instance_type_within_parent(&self) -> bool {
        bitand_4(self.flags, ClassFlag::LowestInstanceTypeWithinParent).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn has_undefined_layout(&self) -> bool {
        bitand_4(self.flags, ClassFlag::UndefinedLayout).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn get_position(&self) -> SourcePosition { self.decl.pos }
}

pub static CLASS_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque9ClassTypeE",
        AGGREGATE_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassTypeVtable {
    pub destroy: unsafe fn(*mut ClassType),
    pub delete: unsafe fn(*mut ClassType),
    pub is_subtype_of: unsafe fn(*const ClassType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut string, *const ClassType),
    pub is_constexpr: unsafe fn(*const ClassType) -> bool,
    pub is_transient: unsafe fn(*const ClassType) -> bool,
    pub non_constexpr_version: unsafe fn(*const ClassType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut string, *const ClassType),
    pub get_type_checkers: unsafe fn(*mut vector<TypeChecker, allocator<TypeChecker>>, *const ClassType),
    pub get_runtime_type: unsafe fn(*mut string, *const ClassType),
    pub get_debug_type: unsafe fn(*mut string, *const ClassType),
    pub set_constexpr_version: unsafe fn(*const ClassType, *const Type),
    pub constexpr_version: unsafe fn(*const ClassType) -> *const Type,
    pub alignment_log2: unsafe fn(*const ClassType) -> usize,
    pub to_explicit_string: unsafe fn(*mut string, *const ClassType),
    pub get_generated_type_name_impl: unsafe fn(*mut string, *const ClassType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut string, *const ClassType),
    pub simple_name_impl: unsafe fn(*mut string, *const ClassType),
    pub finalize: unsafe fn(*const ClassType),
    pub register_field: unsafe fn(*mut ClassType, *mut Field) -> *const Field,
}

pub static CLASS_TYPE_VTABLE: rt::Const<(rt::VTable<ClassTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_TYPE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ClassTypeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_subtype_of: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).is_subtype_of(Ptr::new(p1)) },
        simple_name: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).simple_name(Ptr::new(p0)) },
        is_constexpr: |p0| unsafe { Ptr::new(p0 as *mut Type).is_constexpr() },
        is_transient: |p0| unsafe { (*p0).is_transient() },
        non_constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).non_constexpr_version();
            p_.raw() as *const Type
        },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Ptr::new(p1 as *mut Type).get_constexpr_generated_type_name(Ptr::new(p0))
        },
        get_type_checkers: |p0, p1| unsafe { Ptr::new(p1 as *mut AggregateType).get_type_checkers(Ptr::new(p0)) },
        get_runtime_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_runtime_type(Ptr::new(p0)) },
        get_debug_type: |p0, p1| unsafe { Ptr::new(p1 as *mut Type).get_debug_type(Ptr::new(p0)) },
        set_constexpr_version: |p0, p1| unsafe { Ptr::new(p0 as *mut Type).set_constexpr_version(Ptr::new(p1)) },
        constexpr_version: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Type).constexpr_version();
            p_.raw() as *const Type
        },
        alignment_log2: |p0| unsafe { Ptr::new(p0 as *mut Type).alignment_log2() },
        to_explicit_string: |p0, p1| unsafe { (*p1).to_explicit_string(Ptr::new(p0)) },
        get_generated_type_name_impl: |p0, p1| unsafe { (*p1).get_generated_type_name_impl(Ptr::new(p0)) },
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            (*p1).get_generated_t_node_type_name_impl(Ptr::new(p0))
        },
        simple_name_impl: |p0, p1| unsafe { Ptr::new(p1 as *mut AggregateType).simple_name_impl(Ptr::new(p0)) },
        finalize: |p0| unsafe { (*p0).finalize() },
        register_field: |p0, p1| unsafe {
            let p_ = (*p0).register_field(Ptr::new(p1));
            p_.raw() as *const Field
        },
    },
},));

#[inline]
pub unsafe fn print_type(os: Ptr<ostream>, t: Ptr<Type>) -> Ptr<ostream> {
    {
        rt::temp!(t_2, string);
        print_string(os, {
            rt::ok!(t.to_string(t_2.p()));
            t_2.live()
        });
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Type>: op_shl(os: Self, t: Ptr<Type>) -> Self = print_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResult {
    pub type_: Ptr<Type>,
    pub constexpr_value: OptionalStringBasicString,
    pub stack_range: optional_3<StackRange>,
}

impl VisitResult {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().type_ = other.type_;
        self.constexpr_value.construct_copy(other.constexpr_value.p());
        self.m().stack_range = other.stack_range;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().type_ = other.type_;
        self.constexpr_value.construct_move_optional_move(other.constexpr_value.p());
        self.m().stack_range = other.stack_range;
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.constexpr_value.assign_optional(other.constexpr_value.p());
        self.m().stack_range = other.stack_range;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.constexpr_value.assign_move(other.constexpr_value.p());
        self.m().stack_range = other.stack_range;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.constexpr_value.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: Ptr::null(), constexpr_value: OptionalStringBasicString::new(), stack_range: optional_3::new() }
    }

    #[inline]
    pub unsafe fn construct(&self, type_: Ptr<Type>, constexpr_value: Ptr<string>) {
        self.m().type_ = type_;
        self.m().constexpr_value = OptionalStringBasicString::from_value_3(constexpr_value);

        self.m().stack_range = optional_3::<StackRange>::new();
        rt::dcheck!(type_.dyn_is_constexpr());
    }

    #[inline]
    pub unsafe fn construct_with_stack_range(&self, type_: Ptr<Type>, stack_range: StackRange) {
        self.m().type_ = type_;
        self.m().constexpr_value = OptionalStringBasicString::new();

        self.m().stack_range = optional_3::from_value_2(stack_range);
        rt::dcheck!(!type_.dyn_is_constexpr());
    }

    #[inline]
    pub unsafe fn type_(&self) -> Ptr<Type> { self.type_ }

    #[inline]
    pub unsafe fn constexpr_value(&self) -> Ptr<string> { self.constexpr_value.deref() }

    #[inline]
    pub unsafe fn stack_range(&self) -> Ptr<StackRange> { self.stack_range.deref_2() }

    #[inline]
    pub unsafe fn set_type(&self, new_type: Ptr<Type>) { self.m().type_ = new_type; }

    #[inline]
    pub unsafe fn is_on_stack(&self) -> bool { !eq_value_3(self.stack_range.p(), NULLOPT) }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.type_ == other.type_
            && eq_string(self.constexpr_value.p(), other.constexpr_value.p())
            && eq_stack_range(self.stack_range.p(), other.stack_range.p())
    }
}

impl rt::Destroy for VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResult) { VisitResult::destroy(&*this) }
}

rt::forward!(VisitResult as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResultVector {
    pub base: vector<VisitResult, allocator<VisitResult>>,
}

rt::derives!(VisitResultVector, base: vector<VisitResult, allocator<VisitResult>>);

impl VisitResultVector {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { base: vector::new_copy_3(other.cast()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { base: vector::new_move(other.cast()) } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        vector::<VisitResult, allocator<VisitResult>>::assign_move_vector(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { vector::<VisitResult, allocator<VisitResult>>::destroy_4(self); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: vector::new() } }

    #[inline]
    pub unsafe fn from_visit_result(init: initializer_list<VisitResult>) -> Self {
        Self { base: vector::from_initializer_list_initializer_list_2(init) }
    }

    #[inline]
    pub unsafe fn compute_type_vector(&self, ret: Ptr<TypeVector>) {
        *ret.m() = TypeVector::new();
        let _result = rt::guard(ret);
        for visit_result in rt::each(self.begin().__i, self.end().__i) {
            ret.push_back_move_4(visit_result.type_());
        }
        core::mem::forget(_result);
    }
}

impl rt::Destroy for VisitResultVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResultVector) { VisitResultVector::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelDeclaration {
    pub name: Ptr<Identifier>,
    pub types: TypeVector,
}

impl LabelDeclaration {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: other.name, types: TypeVector::new_move(other.types.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { name: other.name, types: TypeVector::new_copy_2(other.types.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.types.destroy_3(); }
}

rt::forward!(LabelDeclaration as NewWithZone<Ptr<LabelDeclaration>, false, (), (), (), false>: new(other: Ptr<LabelDeclaration>) -> Self = Self::new_move);

impl rt::Destroy for LabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclaration) { LabelDeclaration::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterTypes {
    pub types: TypeVector,
    pub var_args: bool,
}

impl ParameterTypes {
    #[inline]
    pub unsafe fn new() -> Self { Self { types: TypeVector::new(), var_args: false } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { types: TypeVector::new_move(other.types.p()), var_args: other.var_args }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { types: TypeVector::new_copy_2(other.types.p()), var_args: other.var_args }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.types.assign_value_2(other.types.p());
        self.m().var_args = other.var_args;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.types.destroy_3(); }
}

impl rt::Destroy for ParameterTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterTypes) { ParameterTypes::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterMode {
    ProcessImplicit,
    IgnoreImplicit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Signature {
    pub parameter_names: NameVector,
    pub arguments_variable: OptionalStringBasicString,
    pub parameter_types: ParameterTypes,
    pub implicit_count: usize,
    pub return_type: Ptr<Type>,
    pub labels: LabelDeclarationVector,
    pub transitioning: bool,
}

impl Signature {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().parameter_names = NameVector::new_move(other.parameter_names.p());
        self.arguments_variable.construct_move_optional_move(other.arguments_variable.p());
        self.m().parameter_types = ParameterTypes::new_move(other.parameter_types.p());
        self.m().implicit_count = other.implicit_count;
        self.m().return_type = other.return_type;
        self.m().labels = LabelDeclarationVector::new_move(other.labels.p());
        self.m().transitioning = other.transitioning;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().parameter_names = NameVector::new_copy_2(other.parameter_names.p());

        self.arguments_variable.construct_copy(other.arguments_variable.p());

        self.m().parameter_types = ParameterTypes::new_copy(other.parameter_types.p());

        self.m().implicit_count = other.implicit_count;
        self.m().return_type = other.return_type;
        self.m().labels = LabelDeclarationVector::new_copy_3(other.labels.p());
        self.m().transitioning = other.transitioning;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.labels.destroy_4();
        self.parameter_types.destroy();
        self.arguments_variable.destroy();
        self.parameter_names.destroy_3();
    }

    #[inline]
    pub unsafe fn construct_with_n(
        &self,
        n: Ptr<NameVector>,
        arguments_variable: Ptr<OptionalStringBasicString>,
        p: Ptr<ParameterTypes>,
        i: usize,
        r: Ptr<Type>,
        l: Ptr<LabelDeclarationVector>,
        transitioning: bool,
    ) {
        self.m().parameter_names = NameVector::new_move(n);

        self.arguments_variable.construct_copy(arguments_variable);

        self.m().parameter_types = ParameterTypes::new_move(p);

        self.m().implicit_count = i;
        self.m().return_type = r;
        self.m().labels = LabelDeclarationVector::new_move(l);
        self.m().transitioning = transitioning;
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().parameter_names = NameVector::new();
        self.m().arguments_variable = OptionalStringBasicString::new();
        self.m().parameter_types = ParameterTypes::new();
        self.m().implicit_count = 0;
        self.m().labels = LabelDeclarationVector::new();
        self.m().transitioning = false;
    }

    #[inline]
    pub unsafe fn types(&self) -> Ptr<TypeVector> { self.parameter_types.types.p() }

    #[inline]
    pub unsafe fn explicit_count(&self) -> usize { self.types().size().wrapping_sub(self.implicit_count) }

    #[inline]
    pub unsafe fn get_explicit_types(&self, ret: Ptr<TypeVector>) {
        *ret.m() = TypeVector::with_first_first_type(
            self.parameter_types.types.begin().add(self.implicit_count as isize),
            self.parameter_types.types.end(),
        );
    }
}

impl rt::Destroy for Signature {
    #[inline(always)]
    unsafe fn destroy(this: *mut Signature) { Signature::destroy(&*this) }
}

impl Type {
    /// This custom copy constructor doesn't copy aliases and id because they
    /// should be distinct for each type.
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<TypeBase>().m() = TypeBase::new_copy(other.cast());
        self.m().vptr = Ptr::new(rt::table!(TYPE_VTABLE));
        self.m().parent = other.parent;
        self.aliases.construct();
        self.m().id = TypeOracle::fresh_type_id();
        self.m().specialized_from = MaybeSpecializationKey::new();
        self.m().constexpr_version = other.constexpr_version;
    }

    pub unsafe fn construct(
        &self,
        kind: TypeBaseKind,
        parent: Ptr<Self>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) {
        *self.p().cast::<TypeBase>().m() = TypeBase::new(kind);

        self.m().vptr = Ptr::new(rt::table!(TYPE_VTABLE));
        self.m().parent = parent;
        self.aliases.construct();

        self.m().id = TypeOracle::fresh_type_id();
        self.specialized_from.construct_copy(specialized_from);
        self.m().constexpr_version = Ptr::null();
    }

    /// Default rendering for error messages etc.
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if self.aliases.empty() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MaybeSpecializationKey);
                rt::ok!(Self::compute_name(
                    ret,
                    {
                        rt::ok!(self.to_explicit_string(t.p()));
                        t.live()
                    },
                    {
                        t_2.p().construct_copy(self.get_specialized_from());
                        t_2.live()
                    }
                ));
            }
            return;
        }
        if self.aliases.size() == 1 {
            *ret.m() = string::new_copy(self.aliases.begin_mut().deref());
            return;
        }
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        let mut i: i32 = 0;
        {
            let begin: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = self.aliases.begin_mut();
            let end: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = self.aliases.end_mut();
            while ne_tree_const_iterator(begin, end) {
                let alias: Ptr<string> = begin.deref();
                if i == 0 {
                    print_str(
                        print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), alias),
                        c" (aka. ".p(),
                    );
                } else if i == 1 {
                    print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), alias);
                } else {
                    print_string(
                        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p()),
                        alias,
                    );
                }
                i = i.wrapping_add(1);
                begin.inc();
            }
        }
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")".p());
        result.str(ret);
    }

    /// This name is not unique, but short and somewhat descriptive.
    /// Used for naming generated code.
    pub unsafe fn simple_name(&self, ret: Ptr<string>) {
        if self.aliases.empty() {
            rt::local!(result, stringstream);
            result.construct();
            let _result = rt::guard(result);
            {
                rt::temp!(t, string);
                print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    rt::ok!(self.simple_name_impl(t.p()));
                    t.live()
                });
            }
            if self.get_specialized_from().to_bool() {
                let range = self.get_specialized_from().arrow().specialized_types.p();
                for t in rt::values(range.begin().__i, range.end().__i) {
                    {
                        rt::temp!(t_2, string);
                        print_string(
                            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"_".p()),
                            {
                                rt::ok!(t.simple_name(t_2.p()));
                                t_2.live()
                            },
                        );
                    }
                }
            }
            result.str(ret);
            return;
        }
        *ret.m() = string::new_copy(self.aliases.begin_mut().deref());
    }

    pub unsafe fn get_handle_type_name(&self, ret: Ptr<string>, kind: HandleKind, type_name: Ptr<string>) {
        match kind {
            HandleKind::Indirect => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"Handle<".p(), type_name);
                        t.live()
                    },
                    c">".p(),
                );
            }
            HandleKind::Direct => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"DirectHandle<".p(), type_name);
                        t.live()
                    },
                    c">".p(),
                );
            }
        }
    }

    /// TODO(danno): handlified_cpp_type_name should be used universally in Torque
    /// where the C++ type of a Torque object is required.
    pub unsafe fn handlified_cpp_type_name(&self, ret: Ptr<string>, kind: HandleKind) {
        if self.dyn_is_subtype_of(TypeOracle::get_smi_type()) {
            *ret.m() = string::with_value(c"int".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if self.dyn_is_subtype_of(TypeOracle::get_tagged_type()) {
            {
                rt::temp!(t, string);
                self.get_handle_type_name(ret, kind, {
                    self.dyn_get_constexpr_generated_type_name(t.p());
                    t.live()
                });
            }
        } else {
            self.dyn_get_constexpr_generated_type_name(ret);
        }
    }

    pub unsafe fn tagglified_cpp_type_name(&self, ret: Ptr<string>) {
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
            *ret.m() = string::with_value(c"int".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_string(
                    ret,
                    {
                        add_str(t_2.p(), c"Tagged<".p(), {
                            rt::ok!(self.dyn_get_constexpr_generated_type_name(t.p()));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".p(),
                );
            }
        } else {
            rt::ok!(self.dyn_get_constexpr_generated_type_name(ret));
        }
    }

    pub unsafe fn is_subtype_of(&self, supertype: Ptr<Self>) -> bool {
        if supertype.is_top_type() {
            return true;
        }
        if self.is_never() {
            return true;
        }
        let union_type: Ptr<UnionType> = UnionType::dynamic_cast(supertype.cast());
        if !union_type.is_null() {
            return union_type.is_supertype_of(self.p());
        }
        let mut subtype = self.p();
        while !subtype.is_null() {
            if subtype == supertype {
                return true;
            }
            subtype = subtype.parent();
        }
        false
    }

    pub unsafe fn get_constexpr_generated_type_name(&self, ret: Ptr<string>) {
        let constexpr_version: Ptr<Self> = self.dyn_constexpr_version();
        if constexpr_version.is_null() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, MessageBuilder);
                error::<string, 7, string, 38>(
                    t_2.p(),
                    Ptr::new(rt::literal(b"Type '\0")),
                    {
                        rt::ok!(self.to_string(t.p()));
                        t.live()
                    },
                    Ptr::new(rt::literal(b"' requires a constexpr representation\0")),
                );
                t_2.live();
            }
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::ok!(constexpr_version.get_generated_type_name(ret));
    }

    pub unsafe fn class_supertype(&self) -> optional_2<Ptr<ClassType>> {
        let mut t = self.p();
        while !t.is_null() {
            let class_type: Ptr<ClassType> = ClassType::dynamic_cast(t.cast());
            if !class_type.is_null() {
                return optional_2::from_value(class_type);
            }
            t = t.parent();
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn struct_supertype(&self) -> optional_2<Ptr<StructType>> {
        let mut t = self.p();
        while !t.is_null() {
            let struct_type: Ptr<StructType> = StructType::dynamic_cast(t.cast());
            if !struct_type.is_null() {
                return optional_2::from_value(struct_type);
            }
            t = t.parent();
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn aggregate_supertype(&self) -> optional_2<Ptr<AggregateType>> {
        let mut t = self.p();
        while !t.is_null() {
            let aggregate_type: Ptr<AggregateType> = AggregateType::dynamic_cast(t.cast());
            if !aggregate_type.is_null() {
                return optional_2::from_value(aggregate_type);
            }
            t = t.parent();
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn common_supertype(a: Ptr<Self>, b: Ptr<Self>) -> Ptr<Self> {
        let mut diff: i32 = a.depth().wrapping_sub(b.depth());
        let mut a_supertype = a;
        let mut b_supertype = b;
        while diff > 0 {
            a_supertype = a_supertype.parent();
            diff -= 1;
        }
        while diff < 0 {
            b_supertype = b_supertype.parent();
            diff += 1;
        }
        while !a_supertype.is_null() && !b_supertype.is_null() {
            if a_supertype == b_supertype {
                return a_supertype;
            }
            a_supertype = a_supertype.parent();
            b_supertype = b_supertype.parent();
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            {
                report_error_with_arg::<string, string>({
                    add_string(
                        t_6.p(),
                        {
                            add_string_string(
                                t_2.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_str(t_4.p(), c"types ".p(), {
                                                rt::ok!(a.to_string(t.p()));
                                                t.live()
                                            });
                                            t_4.live()
                                        },
                                        c" and ".p(),
                                    );
                                    t_3.live()
                                },
                                {
                                    rt::ok!(b.to_string(t_5.p()));
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        c" have no common supertype".p(),
                    );
                    t_6.live()
                });
                return rt::nothing();
            }
        }
    }

    pub unsafe fn depth(&self) -> i32 {
        let mut result: i32 = 0;
        let mut current = self.parent;
        while !current.is_null() {
            result = result.wrapping_add(1);
            current = current.parent;
        }
        result
    }

    pub unsafe fn is_abstract_name(&self, name: Ptr<string>) -> bool {
        if !self.is_abstract_type() {
            return false;
        }
        crate::lib::string::eq(AbstractType::cast(self.p().cast()).name(), name)
    }

    pub unsafe fn get_generated_type_name(&self, ret: Ptr<string>) {
        rt::ok!(self.get_generated_type_name_impl(ret));
        let _result = rt::guard(ret);
        if ret.empty() || eq_str(ret, c"TNode<>".p()) {
            {
                rt::temp!(t, string);
                {
                    report_error::<string, 38, string, 41>(
                        Ptr::new(rt::literal(b"Generated type is required for type '\0")),
                        {
                            rt::ok!(self.to_string(t.p()));
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'. Use 'generates' clause in definition.\0")),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn get_generated_t_node_type_name(&self, ret: Ptr<string>) {
        rt::ok!(self.get_generated_t_node_type_name_impl(ret));
        let _result = rt::guard(ret);
        if ret.empty() || self.dyn_is_constexpr() {
            {
                rt::temp!(t, string);
                {
                    report_error::<string, 44, string, 41>(
                        Ptr::new(rt::literal(b"Generated TNode type is required for type '\0")),
                        {
                            rt::ok!(self.to_string(t.p()));
                            t.live()
                        },
                        Ptr::new(rt::literal(b"'. Use 'generates' clause in definition.\0")),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }
}

impl AbstractType {
    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        // A special case that is not very well represented by the "generates"
        // syntax in the .tq files: Lazy<T> represents a std::function that
        // produces a TNode of the wrapped type.
        let type_wrapped_in_lazy: optional_2<Ptr<Type>> =
            Type::match_unary_generic(self.p().cast(), rt::ok!(TypeOracle::get_lazy_generic()));
        if type_wrapped_in_lazy.to_bool() {
            rt::dcheck!(!self.is_constexpr());
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_string(
                    ret,
                    {
                        add_str(t_2.p(), c"std::function<".p(), {
                            rt::ok!((*type_wrapped_in_lazy.deref_mut()).get_generated_type_name(t.p()));
                            t.live()
                        });
                        t_2.live()
                    },
                    c"()>".p(),
                );
            }
            return;
        }
        if self.generated_type.empty() {
            rt::ok!(self.parent().get_generated_type_name(ret));
            return;
        }
        {
            rt::temp!(t, string);
            if self.is_constexpr() {
                *ret.m() = string::new_copy(self.generated_type.p());
            } else {
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"TNode<".p(), self.generated_type.p());
                        t.live()
                    },
                    c">".p(),
                );
            }
        }
    }

    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        if self.generated_type.empty() {
            rt::ok!(self.parent().get_generated_t_node_type_name(ret));
            return;
        }
        *ret.m() = string::new_copy(self.generated_type.p());
    }

    pub unsafe fn get_type_checkers(&self, ret: Ptr<vector<TypeChecker, allocator<TypeChecker>>>) {
        if self.use_parent_type_checker() {
            self.parent().dyn_get_type_checkers(ret);
            return;
        }
        rt::scoped!(string, type_name = string::new_copy(self.name()));
        let strong_type: optional_2<Ptr<Type>> =
            Type::match_unary_generic(self.p().cast(), TypeOracle::get_weak_generic());
        if strong_type.to_bool() {
            let mut strong_runtime_types = rt::room!(vector<TypeChecker, allocator<TypeChecker>>);
            (*strong_type.deref_mut()).dyn_get_type_checkers(strong_runtime_types.p());
            let _strong_runtime_types = rt::guard(strong_runtime_types.p());
            *ret.m() = vector::new();
            let _result = rt::guard(ret);
            for type_ in rt::each(strong_runtime_types.begin_mut().__i, strong_runtime_types.end_mut().__i) {
                // Generic parameter in Weak<T> should have already been checked to
                // extend HeapObject, so it couldn't itself be another weak type.
                // DCHECK(type.weak_ref_to.empty());
                ret.push_back_move_5(Ptr::to(
                    &mut rt::scoped(TypeChecker {
                        type_: string::new_copy(type_name.p()),
                        weak_ref_to: string::new_copy(type_.type_.p()),
                    })
                    .0,
                ));
            }
            core::mem::forget(_result);
            return;
        }
        *ret.m() = {
            vector::<TypeChecker, allocator<TypeChecker>>::from_initializer_list_initializer_list_2(initializer_list::<
                TypeChecker,
            >::of(
                &rt::scoped([TypeChecker {
                    type_: string::new_copy(type_name.p()),
                    weak_ref_to: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
                }])
                .0,
            ))
        };
    }
}

impl BuiltinPointerType {
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) {
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"builtin (".p());
        rt::ok!(print_comma_separated_list_type_vector(
            result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            self.parameter_types.p()
        ));
        rt::ok!(print_type(
            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c") => ".p()),
            self.return_type
        ));
        result.str(ret);
    }

    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) {
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"BuiltinPointer".p());
        {
            for t in rt::values(self.parameter_types.begin().__i, self.parameter_types.end().__i) {
                {
                    rt::temp!(t_2, string);
                    print_string(
                        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"_".p()),
                        {
                            rt::ok!(t.simple_name(t_2.p()));
                            t_2.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t_2, string);
            print_string(print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"_".p()), {
                rt::ok!(self.return_type.simple_name(t_2.p()));
                t_2.live()
            });
        }
        result.str(ret);
    }
}

impl UnionType {
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) {
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"(".p());
        let mut first = true;
        {
            let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
            let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
            while ne_tree_const_iterator(begin, end) {
                let t = *begin.deref();
                if !first {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c" | ".p());
                }
                first = false;
                rt::ok!(print_type(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), t));
                begin.inc();
            }
        }
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")".p());
        result.str(ret);
    }

    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) {
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        let mut first = true;
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let t = *begin.deref();
            if !first {
                print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"_OR_".p());
            }
            first = false;
            {
                rt::temp!(t_2, string);
                print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                    rt::ok!(t.simple_name(t_2.p()));
                    t_2.live()
                });
            }
            begin.inc();
        }
        result.str(ret);
    }

    pub unsafe fn insert_generated_t_node_type_name(names: Ptr<SetStringString>, t: Ptr<Type>) {
        if t.is_union_type() {
            let range = t.cast::<Self>().types.p();
            let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = range.begin();
            let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = range.end();
            while ne_tree_const_iterator(begin, end) {
                let u = *begin.deref();
                {
                    rt::temp!(t_2, string);
                    names.insert_string({
                        rt::ok!(u.get_generated_t_node_type_name(t_2.p()));
                        t_2.live()
                    });
                }
                begin.inc();
            }
        } else {
            {
                rt::temp!(t_2, string);
                names.insert_string({
                    rt::ok!(t.get_generated_t_node_type_name(t_2.p()));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        // For non-tagged unions, use the parent get_generated_t_node_type_name.
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let t = *begin.deref();
            if !t.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                rt::ok!(self.parent().get_generated_t_node_type_name(ret));
                return;
            }
            begin.inc();
        }
        rt::local!(simple_name, string);
        rt::ok!(self.simple_name(simple_name));
        let _simple_name = rt::guard(simple_name);
        if eq_str(simple_name, c"Object".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"Number".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"Numeric".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"JSAny".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"JSPrimitive".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        rt::local!(names, SetStringString);
        names.construct();
        let _names = rt::guard(names);
        let begin_2: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end_2: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            let t = *begin_2.deref();
            rt::ok!(Self::insert_generated_t_node_type_name(names, t));
            begin_2.inc();
        }
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Union<".p());
        let mut first = true;
        {
            let begin_3: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = names.begin_mut();
            let end_3: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = names.end_mut();
            while ne_tree_const_iterator(begin_3, end_3) {
                let name: Ptr<string> = begin_3.deref();
                if !first {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                first = false;
                print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), name);
                begin_3.inc();
            }
        }
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
        result.str(ret);
    }

    pub unsafe fn get_runtime_type(&self, ret: Ptr<string>) {
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let t = *begin.deref();
            if !t.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                rt::ok!(self.parent().dyn_get_runtime_type(ret));
                return;
            }
            begin.inc();
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                ret,
                {
                    add_str(t_2.p(), c"Tagged<".p(), {
                        rt::ok!(self.get_constexpr_generated_type_name(t.p()));
                        t.live()
                    });
                    t_2.live()
                },
                c">".p(),
            );
        }
    }

    pub unsafe fn insert_constexpr_generated_type_name(names: Ptr<SetStringString>, t: Ptr<Type>) {
        if t.is_union_type() {
            let range = t.cast::<Self>().types.p();
            let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = range.begin();
            let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = range.end();
            while ne_tree_const_iterator(begin, end) {
                let u = *begin.deref();
                {
                    rt::temp!(t_2, string);
                    names.insert_string({
                        rt::ok!(u.dyn_get_constexpr_generated_type_name(t_2.p()));
                        t_2.live()
                    });
                }
                begin.inc();
            }
        } else {
            {
                rt::temp!(t_2, string);
                names.insert_string({
                    rt::ok!(t.dyn_get_constexpr_generated_type_name(t_2.p()));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn get_constexpr_generated_type_name(&self, ret: Ptr<string>) {
        // For non-tagged unions, use the superclass get_constexpr_generated_type_name.
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin, end) {
            let t = *begin.deref();
            if !t.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                rt::ok!(Type::get_constexpr_generated_type_name(self, ret));
                return;
            }
            begin.inc();
        }
        // Allow some aliased simple names to be used as-is.
        rt::local!(simple_name, string);
        rt::ok!(self.simple_name(simple_name));
        let _simple_name = rt::guard(simple_name);
        if eq_str(simple_name, c"Object".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"Number".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"Numeric".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"JSAny".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        if eq_str(simple_name, c"JSPrimitive".p()) {
            *ret.m() = string::new_move(simple_name);
            return;
        }
        // Deduplicate generated typenames and flatten unions.
        rt::local!(names, SetStringString);
        names.construct();
        let _names = rt::guard(names);
        let begin_2: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin();
        let end_2: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            let t = *begin_2.deref();
            rt::ok!(Self::insert_constexpr_generated_type_name(names, t));
            begin_2.inc();
        }
        rt::local!(result, stringstream);
        result.construct();
        let _result = rt::guard(result);
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Union<".p());
        let mut first = true;
        {
            let begin_3: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = names.begin_mut();
            let end_3: __tree_const_iterator<string, Ptr<__tree_node<string, string>>> = names.end_mut();
            while ne_tree_const_iterator(begin_3, end_3) {
                let name: Ptr<string> = begin_3.deref();
                if !first {
                    print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                first = false;
                print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), name);
                begin_3.inc();
            }
        }
        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
        result.str(ret);
    }

    pub unsafe fn get_debug_type(&self, ret: Ptr<string>) {
        rt::ok!(self.parent().dyn_get_debug_type(ret));
    }

    pub unsafe fn recompute_parent(&self) {
        let mut parent: Ptr<Type> = Ptr::null();
        let begin: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin_mut();
        let end: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.end_mut();
        while ne_tree_const_iterator(begin, end) {
            let t = *begin.deref();
            if parent.is_null() {
                parent = t;
            } else {
                parent = rt::ok!(Type::common_supertype(parent, t));
            }
            begin.inc();
        }
        self.set_parent(parent);
    }

    pub unsafe fn subtract(&self, t: Ptr<Type>) {
        let mut it: __tree_const_iterator<Ptr<Type>, Ptr<__tree_node<Ptr<Type>, Ptr<Type>>>> = self.types.begin_mut();
        while ne_tree_const_iterator(it, self.types.end_mut()) {
            if (*it.deref()).dyn_is_subtype_of(t) {
                it = self.types.erase_type(it);
            } else {
                it.inc();
            }
        }
        if self.types.empty() {
            self.types.insert_move_3::<__tree_node<Ptr<Type>, Ptr<Type>>>(Ptr::to(&mut rt::ok!(
                TypeOracle::get_never_type()
            )));
        }
        rt::ok!(self.recompute_parent());
    }
}

pub unsafe fn subtract_type(a: Ptr<Type>, b: Ptr<Type>) -> Ptr<Type> {
    let mut result = rt::room!(UnionType);
    UnionType::from_type(result.p(), a);
    let _result = rt::guard(result.p());
    rt::ok!(result.subtract(b));
    {
        rt::temp!(t, UnionType);
        TypeOracle::get_union_type({
            t.p().construct_copy(result.p());
            t.live()
        })
    }
}

impl BitFieldStructType {
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) {
        add_str_copy(ret, c"bitfield struct ".p(), self.name());
    }

    pub unsafe fn lookup_field(&self, name: Ptr<string>) -> Ptr<BitField> {
        for field in rt::each(self.fields.begin().__i, self.fields.end().__i) {
            if crate::lib::string::eq(field.name_and_type.name.p(), name) {
                return field;
            }
        }
        {
            report_error_4::<Ptr<string>, 24, _>(Ptr::new(rt::literal(b"Couldn't find bitfield \0")), name);
            return rt::nothing();
        }
    }
}

impl AggregateType {
    pub unsafe fn check_for_duplicate_fields(&self) {
        // Check the aggregate hierarchy and currently defined class for duplicate
        // field declarations.
        rt::local!(hierarchy, vector<Ptr<Self>, allocator<Ptr<Self>>>);
        rt::ok!(self.get_hierarchy(hierarchy));
        let _hierarchy = rt::guard(hierarchy);
        rt::local!(field_names, MapAggregateType);
        field_names.construct();
        let _field_names = rt::guard(field_names);
        for aggregate_type in rt::values(hierarchy.begin_mut().__i, hierarchy.end_mut().__i) {
            let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(aggregate_type.fields());
            for field in rt::each(range.begin().__i, range.end().__i) {
                let field_name = field.name_and_type.name.p();
                let i: MapIteratorAggregateType = field_names.find_mut_string(field_name);
                if ne(i, field_names.end_mut()) {
                    rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    current_source_position.construct(field.pos.p());
                    let _current_source_position = rt::guard(current_source_position);
                    rt::scoped!(
                        string,
                        aggregate_type_name = string::with_value(
                            if aggregate_type.is_class_type() { c"class".p() } else { c"struct".p() },
                            rt::zeroed!(allocator<i8>)
                        )
                    );
                    if i.arrow().second == self.p() {
                        {
                            report_error_with_6_args::<Ptr<[i8; 17]>, _, [i8; 3], string, [i8; 35], _, [i8; 17]>(
                                aggregate_type_name.p(),
                                Ptr::new(rt::literal(b" '\0")),
                                self.name(),
                                Ptr::new(rt::literal(b"' declares a field with the name '\0")),
                                field_name,
                                Ptr::new(rt::literal(b"' more than once\0")),
                            );
                            return rt::nothing();
                        };
                    } else {
                        {
                            report_error_with_8_args::<_, [i8; 3], string, [i8; 35], _, [i8; 45], string, [i8; 2]>(
                                aggregate_type_name.p(),
                                Ptr::new(rt::literal(b" '\0")),
                                self.name(),
                                Ptr::new(rt::literal(b"' declares a field with the name '\0")),
                                field_name,
                                Ptr::new(rt::literal(b"' that masks an inherited field from class '\0")),
                                i.arrow().second.name(),
                                Ptr::new(rt::literal(b"'\0")),
                            );
                            return rt::nothing();
                        };
                    }
                }
                *field_names.index_copy_string(field_name).m() = aggregate_type;
            }
        }
    }

    pub unsafe fn get_hierarchy(&self, ret: Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>>) {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        *ret.m() = vector::new();
        let _hierarchy = rt::guard(ret);
        let mut current_container_type = self.p();
        while !current_container_type.is_null() {
            ret.push_back_copy_4(current_container_type);
            current_container_type = (if current_container_type.is_class_type() {
                ClassType::cast(current_container_type.cast()).get_super_class()
            } else {
                Ptr::<ClassType>::null()
            })
            .cast();
        }
        reverse_ptr___wrap_iter::<Ptr<Self>>(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_hierarchy);
    }

    pub unsafe fn has_field(&self, name: Ptr<string>) -> bool {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        for field in rt::each(self.fields.begin().__i, self.fields.end().__i) {
            if crate::lib::string::eq(field.name_and_type.name.p(), name) {
                return true;
            }
        }
        if !self.parent().is_null() {
            let parent_class: Ptr<ClassType> = ClassType::dynamic_cast(self.parent().cast());
            if !parent_class.is_null() {
                return rt::ok!(parent_class.has_field(name));
            }
        }
        false
    }

    /// Use this lookup if you do not want to trigger finalization on this type.
    pub unsafe fn lookup_field_internal(&self, name: Ptr<string>) -> Ptr<Field> {
        for field in rt::each(self.fields.begin().__i, self.fields.end().__i) {
            if crate::lib::string::eq(field.name_and_type.name.p(), name) {
                return field;
            }
        }
        if !self.parent().is_null() {
            let parent_class: Ptr<ClassType> = ClassType::dynamic_cast(self.parent().cast());
            if !parent_class.is_null() {
                return rt::ok!(parent_class.lookup_field(name));
            }
        }
        {
            rt::temp!(t, string);
            {
                report_error_3::<string, 10, _, 11, string>(
                    Ptr::new(rt::literal(b"no field \0")),
                    name,
                    Ptr::new(rt::literal(b" found in \0")),
                    {
                        rt::ok!(self.to_string(t.p()));
                        t.live()
                    },
                );
                return rt::nothing();
            }
        }
    }

    pub unsafe fn lookup_field(&self, name: Ptr<string>) -> Ptr<Field> {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        rt::ok!(self.lookup_field_internal(name))
    }
}

impl StructType {
    pub unsafe fn construct(
        &self,
        nspace: Ptr<Namespace>,
        decl: Ptr<StructDeclaration>,
        specialized_from: Ptr<MaybeSpecializationKey>,
    ) {
        {
            rt::temp!(t, MaybeSpecializationKey);
            AggregateType::construct(self, TypeBaseKind::StructType, Ptr::null(), nspace, decl.name.value.p(), {
                t.p().construct_copy(specialized_from);
                t.live()
            });
        }
        let _part = rt::part(self.p().cast::<AggregateType>());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_TYPE_VTABLE));
        self.m().decl = decl;
        self.m().generated_type_name = string::new();
        let _part_2 = rt::part(self.generated_type_name.p());
        if bitand_4(decl.flags, StructFlag::Export).to_mask_type() != 0 {
            {
                rt::temp!(t, string);
                self.generated_type_name.assign_move({
                    add_str_copy(t.p(), c"TorqueStruct".p(), self.name());
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                self.generated_type_name.assign_move({
                    GlobalContext::make_unique_name(t_3.p(), {
                        add_str(t_2.p(), c"TorqueStruct".p(), {
                            rt::ok!(self.simple_name(t.p()));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
            }
        }
    }

    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.generated_type_name.p());
    }

    /// Returns the sum of the size of all members.
    pub unsafe fn packed_size(&self) -> usize {
        let mut result: usize = 0;
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.fields());
        for field in rt::each(range.begin().__i, range.end().__i) {
            {
                rt::temp!(t, TupleUsizeString);
                result = result.wrapping_add(*get({
                    rt::ok!(field.get_field_size_information(t.p()));
                    t.live()
                }));
            }
        }
        result
    }

    /// Classifies a struct as containing tagged data, untagged data, or both.
    pub unsafe fn classify_contents(&self) -> Flags<ClassificationFlag, i32> {
        let result: Flags<ClassificationFlag, i32> =
            <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::Empty);
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.fields());
        for struct_field in rt::each(range.begin().__i, range.end().__i) {
            let field_type = struct_field.name_and_type.type_;
            if field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_strong_tagged_type())) {
                result.bitor_assign(ClassificationFlag::StrongTagged);
            } else if field_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                result.bitor_assign(ClassificationFlag::WeakTagged);
            } else {
                let field_as_struct: optional_2<Ptr<Self>> = field_type.struct_supertype();
                if field_as_struct.to_bool() {
                    result.bitor_assign_2(rt::ok!((*field_as_struct.deref_mut()).classify_contents()));
                } else {
                    result.bitor_assign(ClassificationFlag::Untagged);
                }
            }
        }
        result
    }
}

impl Type {
    pub unsafe fn compute_name(ret: Ptr<string>, basename: Ptr<string>, specialized_from: Ptr<MaybeSpecializationKey>) {
        if !specialized_from.to_bool() {
            *ret.m() = string::new_copy(basename);
            return;
        }
        if specialized_from.arrow_mut_2().generic == rt::ok!(TypeOracle::get_const_reference_generic()) {
            rt::ok!(to_string_type::<8>(
                ret,
                Ptr::new(rt::literal(b"const &\0")),
                *specialized_from.arrow_mut_2().specialized_types.index_mut(0)
            ));
            return;
        }
        if specialized_from.arrow_mut_2().generic == rt::ok!(TypeOracle::get_mutable_reference_generic()) {
            rt::ok!(to_string_type::<2>(
                ret,
                Ptr::new(rt::literal(b"&\0")),
                *specialized_from.arrow_mut_2().specialized_types.index_mut(0)
            ));
            return;
        }
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        print_str(print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), basename), c"<".p());
        let mut first = true;
        {
            let range = specialized_from.arrow_mut_2().specialized_types.p();
            for t in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if !first {
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                }
                {
                    rt::temp!(t_2, string);
                    print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                        rt::ok!(t.to_string(t_2.p()));
                        t_2.live()
                    });
                }
                first = false;
            }
        }
        print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
        s.str(ret);
    }
}

impl StructType {
    pub unsafe fn simple_name_impl(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.decl.name.value.p()); }
}

impl Type {
    pub unsafe fn match_unary_generic(type_: Ptr<Self>, generic: Ptr<GenericType>) -> optional_2<Ptr<Self>> {
        // DCHECK_EQ(generic->generic_parameters().size(), 1);
        if !type_.get_specialized_from().to_bool() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let key: Ptr<SpecializationKey<GenericType>> = type_.get_specialized_from().value_generic_type();
        if key.generic != generic || key.specialized_types.size() != 1 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*key.specialized_types.index(0))
    }
}

impl AggregateType {
    pub unsafe fn methods(&self, ret: Ptr<vector<Ptr<Method>, allocator<Ptr<Method>>>>, name: Ptr<string>) {
        if !self.is_finalized {
            rt::ok!(self.finalize());
        }
        rt::scoped!(
            vector<Ptr<Method>, allocator<Ptr<Method>>>,
            result = vector::<Ptr<Method>, allocator<Ptr<Method>>>::new()
        );
        copy_if_method(
            self.methods.begin(),
            self.methods.end(),
            back_inserter(result.p()),
            Ptr::to(&mut rt::scoped(MethodsClosure { name: string::new_copy(name) }).0),
        );
        if result.empty() && !self.parent().is_null() {
            let aggregate_parent: optional_2<Ptr<Self>> = self.parent().aggregate_supertype();
            if aggregate_parent.to_bool() {
                rt::ok!((*aggregate_parent.deref_mut()).methods(ret, name));
                return;
            }
        }
        *ret.m() = vector::new_move(result.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodsClosure {
    pub name: string,
}

impl MethodsClosure {
    #[inline]
    pub unsafe fn call(&self, macro_: Ptr<Macro>) -> bool {
        crate::lib::string::eq(macro_.readable_name(), self.name.p())
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

impl rt::Destroy for MethodsClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MethodsClosure) { MethodsClosure::destroy(&*this) }
}

impl StructType {
    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) { add_str_copy(ret, c"struct ".p(), self.name()); }

    pub unsafe fn finalize(&self) {
        if self.is_finalized {
            return;
        }
        {
            rt::local!(scope_activator, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
            scope_activator.construct::<Namespace>(self.nspace());
            let _scope_activator = rt::guard(scope_activator);
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            position_activator.construct(self.decl.pos.p());
            let _position_activator = rt::guard(position_activator);
            rt::ok!(TypeVisitor::visit_struct_methods(self.p(), self.decl));
        }
        self.m().is_finalized = true;
        rt::ok!(self.check_for_duplicate_fields());
    }
}

impl ClassType {
    pub unsafe fn construct(
        &self,
        parent: Ptr<Type>,
        nspace: Ptr<Namespace>,
        name: Ptr<string>,
        flags: ClassFlags,
        generates: Ptr<string>,
        decl: Ptr<ClassDeclaration>,
        alias: Ptr<TypeAlias>,
    ) {
        AggregateType::construct(
            self,
            TypeBaseKind::ClassType,
            parent,
            nspace,
            name,
            Ptr::to(&mut rt::scoped(MaybeSpecializationKey::from_nullopt_t(NULLOPT)).0),
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CLASS_TYPE_VTABLE));
        self.m().size = ResidueClass::unknown();
        self.m().flags = flags;
        self.m().generates = string::new_copy(generates);

        self.m().decl = decl;
        self.m().alias = alias;
        self.m().own_instance_type = optional_2::<i32>::new();
        self.m().instance_type_range = optional::<pair<i32, i32>, OptionalMoveBaseI32Pair>::new();
    }

    pub unsafe fn get_generated_t_node_type_name_impl(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.generates.p());
    }

    pub unsafe fn get_generated_type_name_impl(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            if self.is_constexpr() {
                rt::ok!(self.get_generated_t_node_type_name(ret));
            } else {
                add_string(
                    ret,
                    {
                        add_str(t_2.p(), c"TNode<".p(), {
                            rt::ok!(self.get_generated_t_node_type_name(t.p()));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".p(),
                );
            }
        }
    }

    pub unsafe fn to_explicit_string(&self, ret: Ptr<string>) { add_str_copy(ret, c"class ".p(), self.name()); }

    pub unsafe fn allow_instantiation(&self) -> bool {
        (!self.is_extern() || self.nspace().is_default_namespace()) && !self.is_abstract()
    }

    pub unsafe fn finalize(&self) {
        if self.is_finalized {
            return;
        }
        rt::local!(scope_activator, ContextualVariableScope<CurrentScope, Ptr<Scope>>);
        scope_activator.construct_3(self.alias.parent_scope());
        let _scope_activator = rt::guard(scope_activator);
        rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        position_activator.construct(self.decl.pos.p());
        let _position_activator = rt::guard(position_activator);
        rt::ok!(TypeVisitor::visit_class_fields_and_methods(self.p(), self.decl));
        self.m().is_finalized = true;
        rt::ok!(self.check_for_duplicate_fields());
    }

    pub unsafe fn compute_all_fields(&self, ret: Ptr<vector<Field, allocator<Field>>>) {
        *ret.m() = vector::new();
        let _all_fields = rt::guard(ret);
        let super_class: Ptr<Self> = self.get_super_class();
        if !super_class.is_null() {
            {
                rt::temp!(t, vector<Field, allocator<Field>>);
                ret.assign_move_vector({
                    rt::ok!(super_class.compute_all_fields(t.p()));
                    t.live()
                });
            }
        }
        let fields: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.fields());
        ret.insert_copy_with_last_wrap_iter_ptr_3(
            __wrap_iter::<Ptr<Field>>::from_ptr(ret.end_mut()),
            fields.begin(),
            fields.end(),
        );
        core::mem::forget(_all_fields);
    }

    pub unsafe fn compute_header_fields(&self, ret: Ptr<vector<Field, allocator<Field>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range, vector<Field, allocator<Field>>);
            self.compute_all_fields(range);
            let _range = rt::guard(range);
            for field in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if field.index.to_bool_2() && !field.index_is_constant {
                    break;
                }
                // The header is allowed to end with an optional padding field of size 0.
                // DCHECK(std::get<0>(field.get_field_size_information()) == 0 || *field.offset < header_size());
                ret.push_back_move_5(field);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compute_array_fields(&self, ret: Ptr<vector<Field, allocator<Field>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range, vector<Field, allocator<Field>>);
            self.compute_all_fields(range);
            let _range = rt::guard(range);
            for field in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if !field.index.to_bool_2() || field.index_is_constant {
                    // The header is allowed to end with an optional padding field of size 0.
                    // DCHECK(std::get<0>(field.get_field_size_information()) == 0 || *field.offset < header_size());
                    continue;
                }
                ret.push_back_move_5(field);
            }
        }
        core::mem::forget(_result);
    }

    /// TODO(turbofan): We should no longer pass around types as const pointers, so
    /// that we can avoid mutable fields and const initializers for
    /// late-initialized portions of types like this one.
    pub unsafe fn initialize_instance_types(
        &self,
        own: optional_2<i32>,
        range: optional<pair<i32, i32>, OptionalMoveBaseI32Pair>,
    ) {
        // DCHECK(!own_instance_type.has_value());
        // DCHECK(!instance_type_range.has_value());
        self.m().own_instance_type = own;
        self.instance_type_range.assign_optional(range.p());
    }

    // DCHECK(GlobalContext::IsInstanceTypesInitialized());
    pub unsafe fn own_instance_type(&self) -> optional_2<i32> { self.own_instance_type }

    // DCHECK(GlobalContext::IsInstanceTypesInitialized());
    pub unsafe fn instance_type_range(&self) -> optional<pair<i32, i32>, OptionalMoveBaseI32Pair> {
        self.instance_type_range
    }
}

pub unsafe fn compute_slot_kinds_helper(
    slots: Ptr<vector<ObjectSlotKind, allocator<ObjectSlotKind>>>,
    start_offset: usize,
    fields: Ptr<vector<Field, allocator<Field>>>,
) {
    let mut offset = start_offset;
    for field in rt::each(fields.begin().__i, fields.end().__i) {
        let field_size: usize = {
            rt::temp!(t, TupleUsizeString);
            *get({
                field.get_field_size_information(t.p());
                t.live()
            })
        };
        // Support optional padding fields.
        if field_size == 0 {
            continue;
        }
        let slot_index: usize = rt::div(offset, TargetArchitecture::tagged_size());
        // Rounding-up division to find the number of slots occupied by all the
        // fields up to and including the current one.
        let used_slots: usize = rt::div(
            offset.wrapping_add(field_size).wrapping_add(TargetArchitecture::tagged_size()).wrapping_sub(1),
            TargetArchitecture::tagged_size(),
        );
        while used_slots > slots.size() {
            slots.push_back_move_4(ObjectSlotKind::NoPointer);
        }
        let type_ = field.name_and_type.type_;
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            compute_slot_kinds_helper(slots, offset, (*struct_type.deref_mut()).fields());
        } else {
            let mut kind = ObjectSlotKind::NoPointer;
            if type_.dyn_is_subtype_of(TypeOracle::get_object_type()) {
                if field.custom_weak_marking {
                    kind = ObjectSlotKind::CustomWeakPointer;
                } else {
                    kind = ObjectSlotKind::StrongPointer;
                }
            } else if type_.dyn_is_subtype_of(TypeOracle::get_tagged_type()) {
                rt::dcheck!(!field.custom_weak_marking);
                kind = ObjectSlotKind::MaybeObjectPointer;
            } else {
                kind = ObjectSlotKind::NoPointer;
            }
            // DCHECK(slots->at(slot_index) == ObjectSlotKind::NoPointer);
            *slots.at_mut_2(slot_index).m() = kind;
        }
        offset = offset.wrapping_add(field_size);
    }
}

impl ClassType {
    /// The slots of an object are the tagged pointer sized offsets in an object
    /// that may or may not require GC visiting. These helper functions determine
    /// what kind of GC visiting the individual slots require.
    pub unsafe fn compute_header_slot_kinds(&self, ret: Ptr<vector<ObjectSlotKind, allocator<ObjectSlotKind>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        rt::local!(header_fields, vector<Field, allocator<Field>>);
        self.compute_header_fields(header_fields);
        let _header_fields = rt::guard(header_fields);
        compute_slot_kinds_helper(ret, 0, header_fields);
        // DCHECK_EQ(std::ceil(static_cast<double>(header_size()) / TargetArchitecture::tagged_size()), result.size());
        core::mem::forget(_result);
    }

    pub unsafe fn compute_array_slot_kind(&self) -> optional_2<ObjectSlotKind> {
        rt::scoped!(vector<ObjectSlotKind, allocator<ObjectSlotKind>>, kinds = vector::<ObjectSlotKind, allocator<ObjectSlotKind>>::new());
        {
            rt::temp!(t, vector<Field, allocator<Field>>);
            compute_slot_kinds_helper(kinds.p(), 0, {
                self.compute_array_fields(t.p());
                t.live()
            });
        }
        if kinds.empty() {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        sort::<
            __wrap_iter<Ptr<ObjectSlotKind>>,
            Ptr<ObjectSlotKind>,
            _,
            __unwrap_iter_impl<__wrap_iter<Ptr<ObjectSlotKind>>>,
        >(kinds.begin_mut(), kinds.end_mut());
        if *kinds.front_mut() == *kinds.back_mut() {
            return optional_2::from_value_2(*kinds.front_mut());
        }
        if matches!(*kinds.front_mut(), ObjectSlotKind::StrongPointer)
            && matches!(*kinds.back_mut(), ObjectSlotKind::MaybeObjectPointer)
        {
            return optional_2::from_value(ObjectSlotKind::MaybeObjectPointer);
        }
        {
            rt::temp!(t, MessageBuilder);
            {
                ({
                    error_with_arg::<Ptr<[i8; 66]>, [i8; 66]>(
                        t.p(),
                        Ptr::new(rt::literal(b"Array fields mix types with different GC visitation requirements.\0")),
                    );
                    t.live()
                })
                .throw();
                return rt::nothing();
            }
        }
    }

    pub unsafe fn has_no_pointer_slots_except_map(&self) -> bool {
        rt::local!(header_slot_kinds, vector<ObjectSlotKind, allocator<ObjectSlotKind>>);
        self.compute_header_slot_kinds(header_slot_kinds);
        let _header_slot_kinds = rt::guard(header_slot_kinds);
        // DCHECK_GE(header_slot_kinds.size(), 1);
        // DCHECK_EQ(compute_header_fields()[0].name_and_type.type, TypeOracle::GetMapType());
        for i in 1..header_slot_kinds.size() {
            if !matches!(*header_slot_kinds.index(i), ObjectSlotKind::NoPointer) {
                return false;
            }
        }
        let slot: optional_2<ObjectSlotKind> = self.compute_array_slot_kind();
        if slot.to_bool() {
            if !matches!(*slot.deref_mut(), ObjectSlotKind::NoPointer) {
                return false;
            }
        }
        true
    }

    pub unsafe fn has_dynamic_indexed_fields_including_in_parents(&self) -> bool {
        for field in rt::each(self.fields.begin().__i, self.fields.end().__i) {
            if field.index.base.has_value_2() && !field.index_is_constant {
                return true;
            }
        }
        let parent: Ptr<Self> = self.get_super_class();
        if !parent.is_null() {
            return parent.has_dynamic_indexed_fields_including_in_parents();
        }
        false
    }

    pub unsafe fn get_field_preceding(&self, field_index: usize) -> Ptr<Field> {
        if field_index > 0 {
            return self.fields.index(field_index - 1);
        }
        let parent: Ptr<Self> = self.get_super_class();
        if !parent.is_null() {
            return parent.get_field_preceding(parent.fields.size());
        }
        Ptr::null()
    }

    /// Given that the field exists in this class or a superclass, returns the
    /// specific class that declared the field.
    pub unsafe fn get_class_declaring_field(&self, f: Ptr<Field>) -> Ptr<Self> {
        for field in rt::each(self.fields.begin().__i, self.fields.end().__i) {
            if crate::lib::string::eq(f.name_and_type.name.p(), field.name_and_type.name.p()) {
                return self.p();
            }
        }
        self.get_super_class().get_class_declaring_field(f)
    }

    pub unsafe fn get_slice_macro_name(&self, ret: Ptr<string>, field: Ptr<Field>) {
        let declarer: Ptr<Self> = self.get_class_declaring_field(field);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string(
                ret,
                {
                    add_str_copy(t.p(), c"FieldSlice".p(), declarer.name());
                    t.live()
                },
                {
                    camelify_string(t_2.p(), field.name_and_type.name.p());
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn generate_accessors(&self) {
        let mut at_or_after_dynamic_indexed_field = false;
        let parent: Ptr<Self> = self.get_super_class();
        if !parent.is_null() {
            at_or_after_dynamic_indexed_field = parent.has_dynamic_indexed_fields_including_in_parents();
        }
        // For each field, construct AST snippets that implement a CSA accessor
        // function. The implementation iterator will turn the snippets into code.
        let mut field_index: usize = 0;
        while field_index < self.fields.size() {
            'next: {
                let field: Ptr<Field> = self.fields.index_mut(field_index);
                if field.name_and_type.type_ == rt::ok!(TypeOracle::get_void_type()) {
                    break 'next;
                }
                at_or_after_dynamic_indexed_field =
                    at_or_after_dynamic_indexed_field || (field.index.base.has_value_2() && !field.index_is_constant);
                rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                position_activator.construct(field.pos.p());
                let _position_activator = rt::guard(position_activator);
                let parameter: Ptr<IdentifierExpression> = make_identifier_expression(Ptr::to(
                    &mut rt::scoped(string::with_value(c"o".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                let index: Ptr<IdentifierExpression> = make_identifier_expression(Ptr::to(
                    &mut rt::scoped(string::with_value(c"i".p(), rt::zeroed!(allocator<i8>))).0,
                ));
                rt::local!(camel_field_name, string);
                camelify_string(camel_field_name, field.name_and_type.name.p());
                let _camel_field_name = rt::guard(camel_field_name);
                if at_or_after_dynamic_indexed_field || field.index.base.has_value_2() {
                    if !field.index.base.has_value_2() {
                        // There's no fundamental reason we couldn't generate functions to get
                        // references instead of slices, but it's not yet implemented.
                        {
                            report_error_with_arg::<Ptr<[i8; 67]>, [i8; 67]>(Ptr::new(rt::literal(
                                b"Torque doesn't yet support non-indexed fields after indexed fields\0",
                            )));
                            return rt::nothing();
                        };
                    }
                    rt::ok!(self.generate_slice_accessor(field_index));
                }
                // For now, only generate indexed accessors for simple types
                if field.index.base.has_value_2() && field.name_and_type.type_.is_struct_type() {
                    break 'next;
                }
                // An explicit index is only used for indexed fields not marked as optional.
                // Optional fields implicitly load or store item zero.
                let use_index = field.index.to_bool_2() && !field.index.arrow_mut_2().optional;
                // Load accessor
                let mut load_macro_name = rt::room!(string);
                {
                    rt::temp!(t, string);
                    add_string_string_copy(
                        load_macro_name.p(),
                        {
                            add_str_copy(t.p(), c"Load".p(), self.name());
                            t.live()
                        },
                        camel_field_name,
                    );
                }
                let _load_macro_name = rt::guard(load_macro_name.p());
                rt::local!(load_signature, Signature);
                load_signature.construct();
                let _load_signature = rt::guard(load_signature);
                load_signature.parameter_names.push_back_move_4(make_node_identifier_str(c"o".p()));
                load_signature.parameter_types.types.push_back_move_4(self.p().cast());
                if use_index {
                    load_signature.parameter_names.push_back_move_4(make_node_identifier_str(c"i".p()));
                    load_signature.parameter_types.types.push_back_move_4(rt::ok!(TypeOracle::get_int_ptr_type()));
                }
                load_signature.m().parameter_types.var_args = false;
                load_signature.m().return_type = field.name_and_type.type_;
                let mut load_expression = make_field_access_expression(
                    parameter.cast(),
                    Ptr::to(&mut rt::scoped(string::new_copy(field.name_and_type.name.p())).0),
                )
                .base
                .base
                .p();
                if use_index {
                    load_expression =
                        make_node_element_access_expression_identifier_expression(load_expression, index).cast();
                }
                let load_body = make_node_return_statement_expression(load_expression).cast::<Statement>();
                let load_macro: Ptr<Macro> = rt::ok!(Declarations::declare_macro(
                    load_macro_name.p(),
                    true,
                    Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
                    load_signature,
                    optional_2::from_value_2(load_body),
                    Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
                    true
                ));
                load_macro.set_identifier_position(field.pos.p());
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_function_definition(load_macro.cast());
                }
                // Store accessor
                if !field.const_qualified {
                    let value: Ptr<IdentifierExpression> = make_identifier_expression(Ptr::to(
                        &mut rt::scoped(string::with_value(c"v".p(), rt::zeroed!(allocator<i8>))).0,
                    ));
                    let mut store_macro_name = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        add_string_string_copy(
                            store_macro_name.p(),
                            {
                                add_str_copy(t.p(), c"Store".p(), self.name());
                                t.live()
                            },
                            camel_field_name,
                        );
                    }
                    let _store_macro_name = rt::guard(store_macro_name.p());
                    rt::local!(store_signature, Signature);
                    store_signature.construct();
                    let _store_signature = rt::guard(store_signature);
                    store_signature.parameter_names.push_back_move_4(make_node_identifier_str(c"o".p()));
                    store_signature.parameter_types.types.push_back_move_4(self.p().cast());
                    if use_index {
                        store_signature.parameter_names.push_back_move_4(make_node_identifier_str(c"i".p()));
                        store_signature.parameter_types.types.push_back_move_4(rt::ok!(TypeOracle::get_int_ptr_type()));
                    }
                    store_signature.parameter_names.push_back_move_4(make_node_identifier_str(c"v".p()));
                    store_signature.parameter_types.types.push_back_copy_4(field.name_and_type.type_);
                    store_signature.m().parameter_types.var_args = false;
                    // TODO(danno): Store macros probably should return their value argument
                    store_signature.m().return_type = rt::ok!(TypeOracle::get_void_type());
                    let mut store_expression = make_field_access_expression(
                        parameter.cast(),
                        Ptr::to(&mut rt::scoped(string::new_copy(field.name_and_type.name.p())).0),
                    )
                    .base
                    .base
                    .p();
                    if use_index {
                        store_expression =
                            make_node_element_access_expression_identifier_expression(store_expression, index).cast();
                    }
                    let store_body = make_node_expression_statement_ptr::<AssignmentExpression>(
                        make_node_assignment_expression(store_expression, value),
                    )
                    .cast::<Statement>();
                    let store_macro: Ptr<Macro> = rt::ok!(Declarations::declare_macro(
                        store_macro_name.p(),
                        true,
                        Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
                        store_signature,
                        optional_2::from_value_2(store_body),
                        Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
                        false
                    ));
                    store_macro.set_identifier_position(field.pos.p());
                    if GlobalContext::collect_kythe_data() {
                        KytheData::add_function_definition(store_macro.cast());
                    }
                }
            }
            field_index += 1;
        }
    }

    pub unsafe fn generate_slice_accessor(&self, field_index: usize) {
        // Generate a Torque macro for getting a Slice to this field. This macro can
        // be called by the dot operator for this field. In Torque, this function for
        // class "ClassName" and field "field_name" and field type "FieldType" would
        // be written as one of the following:
        //
        // If the field has a known offset (in this example, 16):
        // FieldSliceClassNameFieldName(o: ClassName) {
        //   return torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //     /*object:*/ o,
        //     /*offset:*/ 16,
        //     /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                     o, "field_name")
        //   );
        // }
        //
        // If the field has an unknown offset, and the previous field is named p, is
        // not const, and is of type PType with size 4:
        // FieldSliceClassNameFieldName(o: ClassName) {
        //   const previous = %FieldSlice<ClassName, MutableSlice<PType>>(o, "p");
        //   return torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //     /*object:*/ o,
        //     /*offset:*/ previous.offset + 4 * previous.length,
        //     /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                     o, "field_name")
        //   );
        // }
        let field: Ptr<Field> = self.fields.index_mut(field_index);
        rt::local!(macro_name, string);
        self.get_slice_macro_name(macro_name, field);
        let _macro_name = rt::guard(macro_name);
        rt::local!(signature, Signature);
        signature.construct();
        let _signature = rt::guard(signature);
        let parameter_identifier: Ptr<Identifier> = make_node_identifier_str(c"o".p());
        signature.parameter_names.push_back_copy_4(parameter_identifier);
        signature.parameter_types.types.push_back_move_4(self.p().cast());
        signature.m().parameter_types.var_args = false;
        signature.m().return_type = if field.const_qualified {
            rt::ok!(TypeOracle::get_const_slice_type(field.name_and_type.type_))
        } else {
            rt::ok!(TypeOracle::get_mutable_slice_type(field.name_and_type.type_))
        };
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            statements = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let parameter: Ptr<IdentifierExpression> = make_node_identifier_expression_identifier(parameter_identifier);
        let mut offset_expression: Ptr<Expression>;
        if field.offset.has_value() {
            offset_expression = make_node_integer_literal_expression(IntegerLiteral::new(*field.offset.deref())).cast();
        } else {
            let previous: Ptr<Field> = self.get_field_preceding(field_index);
            rt::dcheck!(!previous.is_null());
            let previous_slice_type: Ptr<Type> = if previous.const_qualified {
                rt::ok!(TypeOracle::get_const_slice_type(previous.name_and_type.type_))
            } else {
                rt::ok!(TypeOracle::get_mutable_slice_type(previous.name_and_type.type_))
            };
            // %FieldSlice<ClassName, MutableSlice<PType>>(o, "p")
            let previous_expression: Ptr<Expression> = {
                rt::temp!(t, [string; 1]);
                rt::temp!(t_2, vector<string, allocator<string>>);
                rt::temp!(t_3, string);
                rt::temp!(t_4, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
                rt::temp!(t_5, string);
                rt::temp!(t_6, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                rt::temp!(t_7, NameVector);
                make_call_expression(
                    make_identifier_expression_vector(
                        {
                            *t_2.p().m() =
                                vector::from_initializer_list_initializer_list_2(initializer_list::<string>::of(
                                    ({
                                        *t.p().m() =
                                            [string::with_value(c"torque_internal".p(), rt::zeroed!(allocator<i8>))];
                                        t.live()
                                    })
                                    .raw(),
                                ));
                            t_2.live()
                        },
                        {
                            *t_3.p().m() = string::with_value(c"%FieldSlice".p(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        {
                            *t_4.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                                make_node_precomputed_type_expression_class_type(self.p()).cast(),
                                make_node_precomputed_type_expression_type(previous_slice_type).cast(),
                            ]));
                            t_4.live()
                        },
                    ),
                    {
                        *t_6.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                            parameter.cast(),
                            make_node_string_literal_expression({
                                string_literal_quote(t_5.p(), previous.name_and_type.name.p());
                                t_5.live()
                            })
                            .cast(),
                        ]));
                        t_6.live()
                    },
                    {
                        *t_7.p().m() = NameVector::new();
                        t_7.live()
                    },
                )
                .cast()
            };
            // const previous = %FieldSlice<ClassName, MutableSlice<PType>>(o, "p");
            let define_previous = make_const_declaration_statement(
                Ptr::to(&mut rt::scoped(string::with_value(c"previous".p(), rt::zeroed!(allocator<i8>))).0),
                previous_expression,
            )
            .cast::<Statement>();
            statements.push_back_copy_4(define_previous);
            // 4
            let mut previous_element_size: usize = 0;
            {
                rt::temp!(t, OptionalUsizeTuple);
                let a = (*{
                    rt::ok!(size_of_(t.p(), previous.name_and_type.type_));
                    t.live()
                })
                .deref_move();
                Ptr::to(&mut tie_with_2_args::<_, __ignore_type>(previous_element_size.p(), IGNORE_STATIC.p()))
                    .assign_move::<string, _>(a);
            }
            let previous_element_size_expression =
                make_node_integer_literal_expression(IntegerLiteral::new(previous_element_size)).cast::<Expression>();
            // previous.length
            let previous_length_expression = make_field_access_expression(
                make_identifier_expression(Ptr::to(
                    &mut rt::scoped(string::with_value(c"previous".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"length".p(), rt::zeroed!(allocator<i8>))).0),
            )
            .base
            .base
            .p();
            // previous.offset
            let previous_offset_expression = make_field_access_expression(
                make_identifier_expression(Ptr::to(
                    &mut rt::scoped(string::with_value(c"previous".p(), rt::zeroed!(allocator<i8>))).0,
                ))
                .cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"offset".p(), rt::zeroed!(allocator<i8>))).0),
            )
            .base
            .base
            .p();
            // 4 * previous.length
            // In contrast to the code used for allocation, we don't need overflow
            // checks here because we already know all the offsets fit into memory.
            offset_expression = make_call_expression_string(
                Ptr::to(&mut rt::scoped(string::with_value(c"*".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[previous_element_size_expression, previous_length_expression]),
                    ))
                    .0,
                ),
                Ptr::to(&mut rt::scoped(NameVector::new()).0),
            )
            .cast();
            // previous.offset + 4 * previous.length
            offset_expression = make_call_expression_string(
                Ptr::to(&mut rt::scoped(string::with_value(c"+".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[previous_offset_expression, offset_expression]),
                    ))
                    .0,
                ),
                Ptr::to(&mut rt::scoped(NameVector::new()).0),
            )
            .cast();
        }
        // torque_internal::%IndexedFieldLength<ClassName>(o, "field_name")
        let length_expression: Ptr<Expression> = {
            rt::temp!(t, [string; 1]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            rt::temp!(t_3, string);
            rt::temp!(t_4, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>);
            rt::temp!(t_5, string);
            rt::temp!(t_6, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            rt::temp!(t_7, NameVector);
            make_call_expression(
                make_identifier_expression_vector(
                    {
                        *t_2.p().m() =
                            vector::from_initializer_list_initializer_list_2(initializer_list::<string>::of(
                                ({
                                    *t.p().m() =
                                        [string::with_value(c"torque_internal".p(), rt::zeroed!(allocator<i8>))];
                                    t.live()
                                })
                                .raw(),
                            ));
                        t_2.live()
                    },
                    {
                        *t_3.p().m() = string::with_value(c"%IndexedFieldLength".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    {
                        *t_4.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                            make_node_precomputed_type_expression_class_type(self.p()).cast(),
                        ]));
                        t_4.live()
                    },
                ),
                {
                    *t_6.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[
                        parameter.cast(),
                        make_node_string_literal_expression({
                            string_literal_quote(t_5.p(), field.name_and_type.name.p());
                            t_5.live()
                        })
                        .cast(),
                    ]));
                    t_6.live()
                },
                {
                    *t_7.p().m() = NameVector::new();
                    t_7.live()
                },
            )
            .cast()
        };
        // torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //   /*object:*/ o,
        //   /*offset:*/ <<offset_expression>>,
        //   /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                   o, "field_name")
        // )
        let new_struct: Ptr<IdentifierExpression> = make_identifier_expression_vector(
            Ptr::to(
                &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"torque_internal".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"unsafe".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    ),
                ))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if field.const_qualified { c"NewConstSlice".p() } else { c"NewMutableSlice".p() },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(
                    vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            make_node_precomputed_type_expression_type(field.name_and_type.type_).cast()
                        ]),
                    ),
                )
                .0,
            ),
        );
        let slice_expression = make_call_expression(
            new_struct,
            Ptr::to(
                &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::from_initializer_list_ptr(
                    initializer_list::of(&[parameter.cast(), offset_expression, length_expression]),
                ))
                .0,
            ),
            Ptr::to(&mut rt::scoped(NameVector::new()).0),
        )
        .cast::<Expression>();
        statements.push_back_move_4(make_node_return_statement_expression(slice_expression).cast());
        let block = make_node_vector_2::<BlockStatement, _, _>(
            /* deferred= */ false,
            Ptr::to(&mut rt::scoped(vector::new_move(statements.p())).0),
        )
        .cast::<Statement>();
        let macro_: Ptr<Macro> = rt::ok!(Declarations::declare_macro(
            macro_name,
            true,
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
            signature,
            optional_2::from_value_2(block),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
            true
        ));
        macro_.set_identifier_position(field.pos.p());
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_.cast());
        }
        if self.should_generate_cpp_object_layout_definition_asserts() {
            GlobalContext::ensure_in_cc_debug_output_list(TorqueMacro::cast(macro_.cast()), macro_.position().source);
        }
    }

    pub unsafe fn has_static_size(&self) -> bool {
        if self.is_subtype_of(rt::ok!(TypeOracle::get_js_object_type())) && !self.is_shape() {
            return false;
        }
        rt::ok!(self.size()).single_value().has_value()
    }

    pub unsafe fn attributed_to_file(&self) -> SourceId {
        let in_test_directory: bool = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            string_starts_with(
                {
                    SourceFileMap::path_from_v8_root(self.get_position().source).substr(t.p(), 0, usize::MAX);
                    t.live()
                },
                {
                    *t_2.p().m() = string::with_value(c"test/".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            )
        };
        if !in_test_directory && (self.is_extern() || self.should_export()) {
            return self.get_position().source;
        }
        SourceFileMap::get_source_id(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"src/objects/torque-defined-classes.tq".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ))
    }
}

pub unsafe fn print_signature(os: Ptr<ostream>, sig: Ptr<Signature>, with_names: bool) {
    print_str(os, c"(".p());
    let mut i: usize = 0;
    while i < sig.parameter_types.types.size() {
        if i == 0 && sig.implicit_count != 0 {
            print_str(os, c"implicit ".p());
        }
        if sig.implicit_count > 0 && sig.implicit_count == i {
            print_str(os, c")(".p());
        } else if i > 0 {
            print_str(os, c", ".p());
        }
        if with_names && !sig.parameter_names.empty() {
            if i < sig.parameter_names.size() {
                print_str(print_identifier(os, *sig.parameter_names.index(i)), c": ".p());
            }
        }
        rt::ok!(print_type(os, *sig.parameter_types.types.index(i)));
        i += 1;
    }
    if sig.parameter_types.var_args {
        if !sig.parameter_names.empty() {
            print_str(os, c", ".p());
        }
        print_str(os, c"...".p());
    }
    print_str(os, c")".p());
    rt::ok!(print_type(print_str(os, c": ".p()), sig.return_type));
    if sig.labels.empty() {
        return;
    }
    print_str(os, c" labels ".p());
    let mut i: usize = 0;
    while i < sig.labels.size() {
        if i > 0 {
            print_str(os, c", ".p());
        }
        print_identifier(os, sig.labels.index(i).name);
        if !sig.labels.index(i).types.empty() {
            print_str(rt::ok!(print_type_vector(print_str(os, c"(".p()), sig.labels.index(i).types.p())), c")".p());
        }
        i += 1;
    }
}

pub unsafe fn print_name_and_type(os: Ptr<ostream>, name_and_type: Ptr<NameAndType>) -> Ptr<ostream> {
    print_string(os, name_and_type.name.p());
    print_str(os, c": ".p());
    print_type(os, name_and_type.type_);
    os
}

pub unsafe fn print_field(os: Ptr<ostream>, field: Ptr<Field>) -> Ptr<ostream> {
    print_name_and_type(os, field.name_and_type.p());
    if field.custom_weak_marking {
        print_str(os, c" (custom weak)".p());
    }
    os
}

pub unsafe fn print_signature_2(os: Ptr<ostream>, sig: Ptr<Signature>) -> Ptr<ostream> {
    rt::ok!(print_signature(os, sig, true));
    os
}

pub unsafe fn print_type_vector(os: Ptr<ostream>, types: Ptr<TypeVector>) -> Ptr<ostream> {
    rt::ok!(print_comma_separated_list_type_vector(os, types));
    os
}

rt::forward!(Ptr<ostream> as OpShl<TypeVector>: op_shl(os: Self, types: Ptr<TypeVector>) -> Self = print_type_vector);

pub unsafe fn print_parameter_types(os: Ptr<ostream>, p: Ptr<ParameterTypes>) -> Ptr<ostream> {
    rt::ok!(print_comma_separated_list_type_vector(os, p.types.p()));
    if p.var_args {
        if !p.types.empty() {
            print_str(os, c", ".p());
        }
        print_str(os, c"...".p());
    }
    os
}

impl Signature {
    pub unsafe fn has_same_types_as(&self, other: Ptr<Self>, mode: ParameterMode) -> bool {
        rt::scoped!(TypeVector, compare_types = TypeVector::new_copy_2(self.types()));
        rt::scoped!(TypeVector, other_compare_types = TypeVector::new_copy_2(other.types()));
        if matches!(mode, ParameterMode::IgnoreImplicit) {
            {
                rt::temp!(t, TypeVector);
                compare_types.assign_move_move_2({
                    self.get_explicit_types(t.p());
                    t.live()
                });
            }
            {
                rt::temp!(t, TypeVector);
                other_compare_types.assign_move_move_2({
                    other.get_explicit_types(t.p());
                    t.live()
                });
            }
        }
        if !(eq(compare_types.p(), other_compare_types.p())
            && self.parameter_types.var_args == other.parameter_types.var_args
            && self.return_type == other.return_type)
        {
            return false;
        }
        if self.labels.size() != other.labels.size() {
            return false;
        }
        let mut i: usize = 0;
        for l in rt::each(self.labels.begin().__i, self.labels.end().__i) {
            let is = !eq(l.types.p(), other.labels.index(i).types.p());
            i = i.wrapping_add(1);
            if is {
                return false;
            }
        }
        true
    }
}

pub unsafe fn first_type_is_context(parameter_types: Ptr<TypeVector>) -> bool {
    !parameter_types.empty()
        && (*parameter_types.index(0) == rt::ok!(TypeOracle::get_context_type())
            || *parameter_types.index(0) == rt::ok!(TypeOracle::get_no_context_type()))
}

impl Signature {
    pub unsafe fn has_context_parameter(&self) -> bool { rt::ok!(first_type_is_context(self.types())) }
}

impl BuiltinPointerType {
    pub unsafe fn has_context_parameter(&self) -> bool { rt::ok!(first_type_is_context(self.parameter_types())) }
}

pub unsafe fn is_assignable_from(to: Ptr<Type>, from: Ptr<Type>) -> bool {
    if to == from {
        return true;
    }
    if from.dyn_is_subtype_of(to) {
        return true;
    }
    rt::ok!(TypeOracle::implicitly_convertable_from(to, from)).has_value()
}

pub unsafe fn lt(a: Ptr<Type>, b: Ptr<Type>) -> bool { a.id() < b.id() }

pub unsafe fn project_struct_field(ret: Ptr<VisitResult>, structure: Ptr<VisitResult>, fieldname: Ptr<string>) {
    let mut begin: BottomOffset = structure.stack_range().begin();
    // Check constructor this super classes for fields.
    let type_ = *(*Ptr::to(&mut structure.type_().struct_supertype())).deref_move();
    let fields: Ptr<vector<Field, allocator<Field>>> = rt::ok!(type_.fields());
    for field in rt::each(fields.begin().__i, fields.end().__i) {
        let end: BottomOffset = begin.add(rt::ok!(lowered_slot_count(field.name_and_type.type_)));
        if crate::lib::string::eq(field.name_and_type.name.p(), fieldname) {
            ret.construct_with_stack_range(field.name_and_type.type_, StackRange::new(begin, end));
            return;
        }
        begin = end;
    }
    {
        report_error_i8::<Ptr<string>, Ptr<string>, 9, string, 28, _, 2>(
            Ptr::new(rt::literal(b"struct '\0")),
            type_.name(),
            Ptr::new(rt::literal(b"' doesn't contain a field '\0")),
            fieldname,
            Ptr::new(rt::literal(b"'\0")),
        );
        return rt::nothing();
    }
}

pub unsafe fn append_lowered_types(type_: Ptr<Type>, result: Ptr<TypeVector>) {
    if type_.dyn_is_constexpr() {
        return;
    }
    if type_.is_void_or_never() {
        return;
    }
    let s: optional_2<Ptr<StructType>> = type_.struct_supertype();
    if s.to_bool() {
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*s.deref_mut()).fields());
        for field in rt::each(range.begin().__i, range.end().__i) {
            rt::ok!(append_lowered_types(field.name_and_type.type_, result));
        }
    } else {
        result.push_back_copy_4(type_);
    }
}

pub unsafe fn lower_type(ret: Ptr<TypeVector>, type_: Ptr<Type>) {
    *ret.m() = TypeVector::new();
    let _result = rt::guard(ret);
    rt::ok!(append_lowered_types(type_, ret));
    core::mem::forget(_result);
}

pub unsafe fn lowered_slot_count(type_: Ptr<Type>) -> usize {
    rt::temp!(t, TypeVector);
    ({
        rt::ok!(lower_type(t.p(), type_));
        t.live()
    })
    .size()
}

pub unsafe fn lower_parameter_types(ret: Ptr<TypeVector>, parameters: Ptr<TypeVector>) {
    *ret.m() = TypeVector::new();
    let _result = rt::guard(ret);
    for t in rt::values(parameters.begin().__i, parameters.end().__i) {
        rt::ok!(append_lowered_types(t, ret));
    }
    core::mem::forget(_result);
}

pub unsafe fn lower_parameter_types_parameter_types(
    ret: Ptr<TypeVector>,
    parameter_types: Ptr<ParameterTypes>,
    arg_count: usize,
) {
    rt::ok!(lower_parameter_types(ret, parameter_types.types.p()));
    let _result = rt::guard(ret);
    let mut i: usize = parameter_types.types.size();
    while i < arg_count {
        rt::dcheck!(parameter_types.var_args);
        rt::ok!(append_lowered_types(rt::ok!(TypeOracle::get_object_type()), ret));
        i += 1;
    }
    core::mem::forget(_result);
}

impl VisitResult {
    pub unsafe fn never_result(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().type_ = rt::ok!(TypeOracle::get_never_type());
        core::mem::forget(_result);
    }

    pub unsafe fn top_type_result(ret: Ptr<Self>, top_reason: Ptr<string>, from_type: Ptr<Type>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().type_ =
            TypeOracle::get_top_type(Ptr::to(&mut rt::scoped(string::new_move(top_reason)).0), from_type).cast();
        core::mem::forget(_result);
    }
}

impl Field {
    /// TODO(danno): This likely should be refactored, the handling of the types
    /// using the universal grab-bag utility with std::tie, as well as the
    /// reliance of string types is quite clunky.
    pub unsafe fn get_field_size_information(&self, ret: Ptr<TupleUsizeString>) {
        rt::local!(optional, OptionalUsizeTuple);
        rt::ok!(size_of_(optional, self.name_and_type.type_));
        let _optional = rt::guard(optional);
        if __optional_storage_base::<TupleUsizeString, __optional_destruct_base<TupleUsizeString>>::has_value(
            &optional.base,
        ) {
            *ret.m() = TupleUsizeString::new_copy((*optional).deref_mut());
            return;
        }
        {
            rt::temp!(t, MessageBuilder);
            {
                ({
                    rt::ok!(error_i8_i8::<16, _, 25>(
                        t.p(),
                        Ptr::new(rt::literal(b"fields of type \0")),
                        self.name_and_type.type_,
                        Ptr::new(rt::literal(b" are not (yet) supported\0"))
                    ));
                    t.live()
                })
                .position(self.pos)
                .throw();
                return rt::nothing();
            }
        }
    }
}

impl Type {
    #[inline(always)]
    pub unsafe fn dyn_alignment_log2(&self) -> usize {
        rt::ok!(((*self.p().cast::<Ptr<TypeVtable>>()).alignment_log2)(self.p().raw()))
    }

    pub unsafe fn alignment_log2(&self) -> usize {
        if !self.parent().is_null() {
            return rt::ok!(self.parent().dyn_alignment_log2());
        }
        TargetArchitecture::tagged_size()
    }
}

impl AbstractType {
    pub unsafe fn alignment_log2(&self) -> usize {
        let mut alignment: usize = if self.p().cast() == rt::ok!(TypeOracle::get_tagged_type()) {
            TargetArchitecture::tagged_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_raw_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_external_pointer_type()) {
            TargetArchitecture::external_pointer_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_cpp_heap_pointer_type()) {
            TargetArchitecture::cpp_heap_pointer_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_trusted_pointer_type()) {
            TargetArchitecture::trusted_pointer_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_protected_pointer_type()) {
            TargetArchitecture::protected_pointer_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_void_type()) {
            1
        } else if self.p().cast() == rt::ok!(TypeOracle::get_int8_type()) {
            UINT8_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_uint8_type()) {
            UINT8_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_int16_type()) {
            UINT16_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_uint16_type()) {
            UINT16_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_int32_type()) {
            INT32_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_uint32_type()) {
            INT32_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_float64_type()) {
            DOUBLE_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_int64_type()) {
            INT64_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_uint64_type()) {
            UINT64_SIZE as usize
        } else if self.p().cast() == rt::ok!(TypeOracle::get_int_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else if self.p().cast() == rt::ok!(TypeOracle::get_uint_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else {
            return rt::ok!(Type::alignment_log2(self));
        };
        alignment = alignment.min(TargetArchitecture::tagged_size());
        which_power_of_two(alignment) as usize
    }
}

impl StructType {
    pub unsafe fn alignment_log2(&self) -> usize {
        if self.p().cast() == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
            return rt::ok!(rt::ok!(TypeOracle::get_float64_type()).dyn_alignment_log2());
        }
        let mut alignment_log_2: usize = 0;
        let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!(self.fields());
        for field in rt::each(range.begin().__i, range.end().__i) {
            alignment_log_2 = alignment_log_2.max(rt::ok!(field.name_and_type.type_.dyn_alignment_log2()));
        }
        alignment_log_2
    }
}

impl Field {
    pub unsafe fn validate_alignment(&self, mut at_offset: ResidueClass) {
        let type_ = self.name_and_type.type_;
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool()
            && ne_struct_type(
                struct_type.p(),
                Ptr::to(&mut rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type())),
            )
        {
            let range: Ptr<vector<Self, allocator<Self>>> = rt::ok!((*struct_type.deref_mut()).fields());
            for field in rt::each(range.begin().__i, range.end().__i) {
                rt::ok!(field.validate_alignment(at_offset));
                let field_size: usize = {
                    rt::temp!(t, TupleUsizeString);
                    *get({
                        rt::ok!(field.get_field_size_information(t.p()));
                        t.live()
                    })
                };
                at_offset.add_assign(Ptr::to(&mut ResidueClass::new(field_size, ResidueClass::MAX_MODULUS_LOG2)));
            }
        } else {
            let alignment_log_2: usize = rt::ok!(self.name_and_type.type_.dyn_alignment_log2());
            if at_offset.alignment_log2() < alignment_log_2 {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    ({
                        error_3::<Ptr<ResidueClass>, usize, 7, 12, _, 9, usize, 15>(
                            t_2.p(),
                            Ptr::new(rt::literal(b"field \0")),
                            self.name_and_type.name.p(),
                            Ptr::new(rt::literal(b" at offset \0")),
                            at_offset.p(),
                            Ptr::new(rt::literal(b" is not \0")),
                            {
                                t = 1usize.wrapping_shl(alignment_log_2 as u32);
                                t.p()
                            },
                            Ptr::new(rt::literal(b"-byte aligned.\0")),
                        );
                        t_2.live()
                    })
                    .position(self.pos);
                }
            }
        }
    }
}

pub unsafe fn size_of_(ret: Ptr<OptionalUsizeTuple>, type_: Ptr<Type>) {
    rt::scoped!(string, size_string = string::new());
    let size: usize;
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
        size = TargetArchitecture::tagged_size();
        size_string.assign_str_2(c"kTaggedSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_raw_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        size_string.assign_str_2(c"kSystemPointerSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_external_pointer_type())) {
        size = TargetArchitecture::external_pointer_size();
        size_string.assign_str_2(c"kExternalPointerSlotSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_cpp_heap_pointer_type())) {
        size = TargetArchitecture::cpp_heap_pointer_size();
        size_string.assign_str_2(c"kCppHeapPointerSlotSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_trusted_pointer_type())) {
        size = TargetArchitecture::trusted_pointer_size();
        size_string.assign_str_2(c"kTrustedPointerSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_protected_pointer_type())) {
        size = TargetArchitecture::protected_pointer_size();
        size_string.assign_str_2(c"kTaggedSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_void_type())) {
        size = 0;
        size_string.assign_str_2(c"0".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int8_type())) {
        size = UINT8_SIZE as usize;
        size_string.assign_str_2(c"kUInt8Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint8_type())) {
        size = UINT8_SIZE as usize;
        size_string.assign_str_2(c"kUInt8Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int16_type())) {
        size = UINT16_SIZE as usize;
        size_string.assign_str_2(c"kUInt16Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint16_type())) {
        size = UINT16_SIZE as usize;
        size_string.assign_str_2(c"kUInt16Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int32_type())) {
        size = INT32_SIZE as usize;
        size_string.assign_str_2(c"kInt32Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint32_type())) {
        size = INT32_SIZE as usize;
        size_string.assign_str_2(c"kInt32Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_float64_type())) {
        size = DOUBLE_SIZE as usize;
        size_string.assign_str_2(c"kDoubleSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int64_type())) {
        size = INT64_SIZE as usize;
        size_string.assign_str_2(c"kInt64Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint64_type())) {
        size = UINT64_SIZE as usize;
        size_string.assign_str_2(c"kUInt64Size".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        size_string.assign_str_2(c"kIntptrSize".p());
    } else if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        size_string.assign_str_2(c"kIntptrSize".p());
    } else {
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            if type_ == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                size = DOUBLE_SIZE as usize;
                size_string.assign_str_2(c"kDoubleSize".p());
            } else {
                size = rt::ok!((*struct_type.deref_mut()).packed_size());
                {
                    rt::temp!(t, string);
                    size_string.assign_move({
                        to_string_usize(t.p().raw(), size);
                        t.live()
                    });
                }
            }
        } else {
            *ret.m() = OptionalUsizeTuple::new();
            return;
        }
    }
    *ret.m() = {
        rt::temp!(t, TupleUsizeString);
        OptionalUsizeTuple::from_value({
            make_tuple_with_2_args_2::<Ptr<usize>, Ptr<string>, TupleUsizeString, _, _>(t.p(), size, size_string.p());
            t.live()
        })
    };
}

pub unsafe fn is_any_unsigned_integer(type_: Ptr<Type>) -> bool {
    type_ == rt::ok!(TypeOracle::get_uint32_type())
        || type_ == rt::ok!(TypeOracle::get_uint31_type())
        || type_ == rt::ok!(TypeOracle::get_uint16_type())
        || type_ == rt::ok!(TypeOracle::get_uint8_type())
        || type_ == rt::ok!(TypeOracle::get_uint_ptr_type())
}

pub unsafe fn is_allowed_as_bit_field(type_: Ptr<Type>) -> bool {
    if type_.is_bit_field_struct_type() {
        // No nested bitfield structs for now. We could reconsider if there's a
        // compelling use case.
        return false;
    }
    // Any integer-ish type, including bools and enums which inherit from integer
    // types, are allowed. Note, however, that we always zero-extend during
    // decoding regardless of signedness.
    rt::ok!(is_pointer_size_integral_type(type_)) || rt::ok!(is32_bit_integral_type(type_))
}

pub unsafe fn is_pointer_size_integral_type(type_: Ptr<Type>) -> bool {
    type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint_ptr_type()))
        || type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int_ptr_type()))
}

pub unsafe fn is32_bit_integral_type(type_: Ptr<Type>) -> bool {
    type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint32_type()))
        || type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int32_type()))
        || type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_bool_type()))
}

pub unsafe fn extract_simple_field_array_size(
    ret: Ptr<OptionalNameAndType>,
    class_type: Ptr<ClassType>,
    array_size: Ptr<Expression>,
) {
    let identifier: Ptr<IdentifierExpression> = IdentifierExpression::dynamic_cast(array_size.cast());
    if identifier.is_null() || !identifier.generic_arguments.empty() || !identifier.namespace_qualification.empty() {
        *ret.m() = OptionalNameAndType::new();
        return;
    }
    if !class_type.has_field(identifier.name.value.p()) {
        *ret.m() = OptionalNameAndType::new();
        return;
    }
    *ret.m() = OptionalNameAndType::from_value_2(class_type.lookup_field(identifier.name.value.p()).name_and_type.p());
}

impl Type {
    pub unsafe fn get_runtime_type(&self, ret: Ptr<string>) {
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
            *ret.m() = string::with_value(c"Tagged<Smi>".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_string(
                    ret,
                    {
                        add_str(t_2.p(), c"Tagged<".p(), {
                            rt::ok!(self.get_generated_t_node_type_name(t.p()));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".p(),
                );
            }
            return;
        }
        let struct_type: optional_2<Ptr<StructType>> = self.struct_supertype();
        if struct_type.to_bool() {
            rt::local!(result, stringstream);
            result.construct();
            let _result = rt::guard(result);
            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"std::tuple<".p());
            let mut first = true;
            {
                rt::local!(range, TypeVector);
                rt::ok!(lower_type(range, (*struct_type.deref_mut()).cast()));
                let _range = rt::guard(range);
                for field_type in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    if !first {
                        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                    }
                    first = false;
                    {
                        rt::temp!(t, string);
                        print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                            rt::ok!(field_type.dyn_get_runtime_type(t.p()));
                            t.live()
                        });
                    }
                }
            }
            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
            result.str(ret);
            return;
        }
        rt::ok!(self.dyn_constexpr_version().get_generated_type_name(ret));
    }

    pub unsafe fn get_debug_type(&self, ret: Ptr<string>) {
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
            *ret.m() = string::with_value(c"uintptr_t".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if self.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
            *ret.m() = string::with_value(c"uintptr_t".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        let struct_type: optional_2<Ptr<StructType>> = self.struct_supertype();
        if struct_type.to_bool() {
            rt::local!(result, stringstream);
            result.construct();
            let _result = rt::guard(result);
            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"std::tuple<".p());
            let mut first = true;
            {
                rt::local!(range, TypeVector);
                rt::ok!(lower_type(range, (*struct_type.deref_mut()).cast()));
                let _range = rt::guard(range);
                for field_type in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    if !first {
                        print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
                    }
                    first = false;
                    {
                        rt::temp!(t, string);
                        print_string(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                            rt::ok!(field_type.dyn_get_debug_type(t.p()));
                            t.live()
                        });
                    }
                }
            }
            print_str(result.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c">".p());
            result.str(ret);
            return;
        }
        rt::ok!(self.dyn_constexpr_version().get_generated_type_name(ret));
    }
}
