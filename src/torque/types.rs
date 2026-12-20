// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/types.cc, src/torque/types.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::lib::{set, string};
use crate::lib::algorithm::{__unwrap_iter_impl, reverse_ptr___wrap_iter, sort};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapAggregateType, __map_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalGenericType, OptionalI32Pair, OptionalMoveBaseNameAndType, OptionalMoveBaseUsizeTuple,
    OptionalStorageBaseClassFieldIndexInfo, OptionalStorageBaseUsizeTuple, OptionalStringBasicString, eq_x, optional,
    optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::{SetStringString, SetType};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move, add_move_move, add_move_str, add_str, add_str_move, basic_string, eq_str};
use crate::lib::tree::{
    TreeConstIteratorStringBasicString, TreeConstIteratorType, TreeIteratorAggregateType, TreeNodeI8CharTraitsString,
    __tree_node, ne_tree_const_iterator,
};
use crate::lib::tuple::{IGNORE_STATIC, TupleStringBasicStringUsize, __ignore_type, get_move, make_tuple_3, tie, tuple_2};
use crate::lib::utility::PairStringBasicStringConstAggregateType;
use crate::lib::vector::{
    VectorAggregateTypePtrAllocator, VectorBitField, VectorExpressionPtrAllocator_2, VectorField, VectorIdentifier_2,
    VectorLabelDeclaration, VectorMethod, VectorObjectSlotKind, VectorStatementPtrAllocator_2, VectorStringAllocator,
    VectorTypeChecker, VectorTypeExpression, VectorTypePtrAllocator, VectorVisitResult,
};
use crate::opaque::ValueTypeAggregateType;
use crate::src::base::bits::which_power_of_two;
use crate::src::base::contextual::ContextualVariableScope;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::hash_value_v_const;
use crate::src::base::logging::unreachable;
use crate::src::codegen::signature::Eq;
use crate::src::common::globals::{DOUBLE_SIZE, INT32_SIZE, INT64_SIZE, UINT16_SIZE, UINT64_SIZE, UINT8_SIZE};
use crate::src::compiler::common_operator::HashValue;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AssignmentExpression, AstNode, BitFieldStructDeclaration, BlockStatement, ClassDeclaration, ClassFieldIndexInfo,
    Expression, Identifier, IdentifierExpression, InstanceTypeConstraints, Statement, StructDeclaration,
    TypeExpression, make_call_expression, make_call_expression_string, make_const_declaration_statement,
    make_field_access_expression, make_identifier_expression, make_identifier_expression_vector,
    make_node_assignment_expression, make_node_element_access_expression_identifier_expression,
    make_node_expression_statement_ptr, make_node_identifier_expression_identifier, make_node_identifier_str,
    make_node_integer_literal_expression, make_node_precomputed_type_expression_class_type,
    make_node_precomputed_type_expression_type, make_node_return_statement_expression_ptr,
    make_node_string_literal_expression, make_node_vector, print_identifier,
};
use crate::src::torque::constants::{
    AbstractTypeFlag, CONSTEXPR_BOOL_TYPE_STRING, ClassFlag, FLOAT32_TYPE_STRING, FLOAT64_TYPE_STRING,
    FieldSynchronization, NEVER_TYPE_STRING, StructFlag, VOID_TYPE_STRING,
};
use crate::src::torque::copies::lib::algorithm::copy_if_method;
use crate::src::torque::copies::lib::optional::{eq_stack_range, eq_string, ne_struct_type};
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::copies::src::base::hashing::hash_combine_usize;
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, GenericType, Macro, Method, Namespace, PrintType, Scope, TorqueMacro, TypeAlias,
};
use crate::src::torque::declarations::Declarations;
use crate::src::torque::global_context::{GlobalContext, TargetArchitecture};
use crate::src::torque::kythe_data::KytheData;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::type_visitor::TypeVisitor;
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, ResidueClass, StackRange, camelify_string, erase_if, error, error_i8_2, error_i8_6,
    error_i8_7, print_comma_separated_list_type, report_error, report_error_2, report_error_3, report_error_4,
    report_error_5, report_error_i8_2, report_error_i8_4, report_error_i8_5, string_literal_quote, string_starts_with,
    to_string_type,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeBase {
    pub vptr: *const rt::Table,
    pub kind: TypeBaseKind,
}

impl TypeBase {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { vptr: &raw const TYPE_BASE_VTABLE.0.0.slots as *const rt::Table, kind: (*p1).kind }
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
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn is_top_type(this: *const Self) -> bool { matches!(Self::kind(this), TypeBaseKind::TopType) }

    #[inline]
    pub unsafe fn is_abstract_type(this: *const Self) -> bool { matches!(Self::kind(this), TypeBaseKind::AbstractType) }

    #[inline]
    pub unsafe fn is_builtin_pointer_type(this: *const Self) -> bool {
        matches!(Self::kind(this), TypeBaseKind::BuiltinPointerType)
    }

    #[inline]
    pub unsafe fn is_union_type(this: *const Self) -> bool { matches!(Self::kind(this), TypeBaseKind::UnionType) }

    #[inline]
    pub unsafe fn is_bit_field_struct_type(this: *const Self) -> bool {
        matches!(Self::kind(this), TypeBaseKind::BitFieldStructType)
    }

    #[inline]
    pub unsafe fn is_struct_type(this: *const Self) -> bool { matches!(Self::kind(this), TypeBaseKind::StructType) }

    #[inline]
    pub unsafe fn is_class_type(this: *const Self) -> bool { matches!(Self::kind(this), TypeBaseKind::ClassType) }

    #[inline]
    pub unsafe fn is_aggregate_type(this: *const Self) -> bool {
        Self::is_struct_type(this) || Self::is_class_type(this)
    }

    #[inline]
    pub unsafe fn new(kind: TypeBaseKind) -> Self {
        Self { vptr: &raw const TYPE_BASE_VTABLE.0.0.slots as *const rt::Table, kind }
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> TypeBaseKind { (*this).kind }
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
    unsafe fn destroy(this: *mut TypeBase) { TypeBase::destroy(this) }
}

pub static TYPE_BASE_VTABLE: rt::Const<(rt::VTable<TypeBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_BASE_TYPE_INFO.p(),
    slots: TypeBaseVtable {
        destroy: TypeBase::destroy,
        delete: |p0| unsafe {
            TypeBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationKey<T> {
    pub generic: *mut T,
    pub specialized_types: VectorTypePtrAllocator,
}

impl<T: Copy> SpecializationKey<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtrAllocator::destroy_3(&raw mut (*this).specialized_types); }
}

impl SpecializationKey<GenericType> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            generic: (*p1).generic,
            specialized_types: VectorTypePtrAllocator::new_move(&raw mut (*p1).specialized_types),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).generic = (*p1).generic;
        VectorTypePtrAllocator::construct_copy_2(
            &raw mut (*this).specialized_types,
            &raw const (*p1).specialized_types,
        );
    }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for SpecializationKey<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SpecializationKey::<T>::destroy(this) }
}

impl New<*mut SpecializationKey<GenericType>, false, (), (), (), false> for SpecializationKey<GenericType> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { SpecializationKey::<GenericType>::new_move(p1) }
}

impl ConstructCopy<*const SpecializationKey<GenericType>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for SpecializationKey<GenericType>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SpecializationKey::<GenericType>::construct_copy(this, p1)
    }
}

impl<T: Copy> rt::Destroy for SpecializationKey<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpecializationKey<T>) { SpecializationKey::<T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeChecker {
    /// The type of the object. This string is not guaranteed to correspond to a
    /// C++ class, but just to a type checker function: for any type "Foo" here,
    /// the function IsFoo must exist.
    pub type_: basic_string<i8>,
    /// If {type} is "MaybeObject", then {weak_ref_to} indicates the corresponding
    /// strong object type. Otherwise, {weak_ref_to} is empty.
    pub weak_ref_to: basic_string<i8>,
}

impl TypeChecker {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).type_, &raw const (*p1).type_);

        <basic_string<i8>>::construct_copy(&raw mut (*this).weak_ref_to, &raw const (*p1).weak_ref_to);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::construct_move(&raw mut (*this).weak_ref_to, &raw mut (*p1).weak_ref_to);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).type_, &raw const (*p1).type_);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).weak_ref_to, &raw const (*p1).weak_ref_to);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).type_, &raw mut (*p1).type_);
        <basic_string<i8>>::assign_move(&raw mut (*this).weak_ref_to, &raw mut (*p1).weak_ref_to);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).weak_ref_to);
        <basic_string<i8>>::destroy(&raw mut (*this).type_);
    }
}

impl ConstructCopy<*const TypeChecker, 0, (), (), (), (), (), (), (), (), (), (), 0> for TypeChecker {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TypeChecker::construct_copy(this, p1) }
}

impl ConstructCopy<*mut TypeChecker, 0, (), (), (), (), (), (), (), (), (), (), 0> for TypeChecker {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { TypeChecker::construct_move(this, p1) }
}

impl AssignMove<*const TypeChecker, (), ()> for TypeChecker {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { TypeChecker::assign(this, p1) }
}

impl AssignMove<*mut TypeChecker, (), ()> for TypeChecker {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { TypeChecker::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeChecker::destroy(this) }
}

impl rt::Destroy for TypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeChecker) { TypeChecker::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Type {
    pub base: TypeBase,
    /// If {parent} is not nullptr, then this type is a subtype of {parent}.
    pub parent: *const Type,
    pub aliases: SetStringString,
    pub id: usize,
    pub specialized_from: OptionalGenericType,
    pub constexpr_version: *const Type,
}

impl Type {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TYPE_VTABLE.0.0.slots as *const rt::Table;
        OptionalGenericType::destroy(&raw mut (*this).specialized_from);
        SetStringString::destroy_6(&raw mut (*this).aliases);
        TypeBase::destroy(this as *mut TypeBase);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandleKind {
    Indirect,
    Direct,
}

impl Type {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *const Self { (*this).parent }

    #[inline]
    pub unsafe fn is_void(this: *const Self) -> bool {
        rt::temp!(t, basic_string<i8>);
        Self::is_abstract_name(this, {
            <basic_string<i8>>::construct_with_s(t.p(), *VOID_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn is_never(this: *const Self) -> bool {
        rt::temp!(t, basic_string<i8>);
        Self::is_abstract_name(this, {
            <basic_string<i8>>::construct_with_s(t.p(), *NEVER_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn is_constexpr_bool(this: *const Self) -> bool {
        rt::temp!(t, basic_string<i8>);
        Self::is_abstract_name(this, {
            <basic_string<i8>>::construct_with_s(t.p(), *CONSTEXPR_BOOL_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn is_void_or_never(this: *const Self) -> bool { Self::is_void(this) || Self::is_never(this) }

    #[inline]
    pub unsafe fn is_float32(this: *const Self) -> bool {
        rt::temp!(t, basic_string<i8>);
        Self::is_abstract_name(this, {
            <basic_string<i8>>::construct_with_s(t.p(), *FLOAT32_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn is_float64(this: *const Self) -> bool {
        rt::temp!(t, basic_string<i8>);
        Self::is_abstract_name(this, {
            <basic_string<i8>>::construct_with_s(t.p(), *FLOAT64_TYPE_STRING.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    }

    #[inline]
    pub unsafe fn is_constexpr(this: *const Self) -> bool {
        if !Self::parent(this).is_null() {}
        false
    }

    #[inline]
    pub unsafe fn is_transient(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn non_constexpr_version(this: *const Self) -> *const Self { this }

    #[inline]
    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) { *ret = VectorTypeChecker::new(); }

    #[inline]
    pub unsafe fn add_alias(this: *const Self, alias: *mut basic_string<i8>) {
        SetStringString::insert_move_string(&raw mut (*(this as *mut Self)).aliases, alias);
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id }

    #[inline]
    pub unsafe fn get_specialized_from(this: *const Self) -> *const OptionalGenericType {
        &raw const (*this).specialized_from
    }

    #[inline]
    pub unsafe fn set_constexpr_version(this: *const Self, type_: *const Self) {
        (*(this as *mut Self)).constexpr_version = type_;
    }

    #[inline]
    pub unsafe fn constexpr_version(this: *const Self) -> *const Self {
        if !(*(this as *mut Self)).constexpr_version.is_null() {
            return (*(this as *mut Self)).constexpr_version;
        }
        if ((**(this as *const *const TypeVtable)).is_constexpr)(this) {
            return this;
        }
        if !Self::parent(this).is_null() {
            let object = Self::parent(this);
            return ((**(object as *const *const TypeVtable)).constexpr_version)(object);
        }
        std::ptr::null::<Self>()
    }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, t: *const Self) { (*this).parent = t; }
}

pub static TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque4TypeE", TYPE_BASE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeVtable {
    pub destroy: unsafe fn(*mut Type),
    pub delete: unsafe fn(*mut Type),
    pub is_subtype_of: unsafe fn(*const Type, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const Type),
    pub is_constexpr: unsafe fn(*const Type) -> bool,
    pub is_transient: unsafe fn(*const Type) -> bool,
    pub non_constexpr_version: unsafe fn(*const Type) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const Type),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const Type),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const Type),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const Type),
    pub set_constexpr_version: unsafe fn(*const Type, *const Type),
    pub constexpr_version: unsafe fn(*const Type) -> *const Type,
    pub alignment_log2: unsafe fn(*const Type) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const Type),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const Type),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const Type),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const Type),
}

impl rt::Destroy for Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut Type) { Type::destroy(this) }
}

pub static TYPE_VTABLE: rt::Const<(rt::VTable<TypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeVtable {
        destroy: Type::destroy,
        delete: |p0| unsafe {
            Type::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: Type::is_subtype_of,
        simple_name: Type::simple_name,
        is_constexpr: Type::is_constexpr,
        is_transient: Type::is_transient,
        non_constexpr_version: Type::non_constexpr_version,
        get_constexpr_generated_type_name: Type::get_constexpr_generated_type_name,
        get_type_checkers: Type::get_type_checkers,
        get_runtime_type: Type::get_runtime_type,
        get_debug_type: Type::get_debug_type,
        set_constexpr_version: Type::set_constexpr_version,
        constexpr_version: Type::constexpr_version,
        alignment_log2: Type::alignment_log2,
        to_explicit_string: |p0, p1| rt::pure_virtual(),
        get_generated_type_name_impl: |p0, p1| rt::pure_virtual(),
        get_generated_t_node_type_name_impl: |p0, p1| rt::pure_virtual(),
        simple_name_impl: |p0, p1| rt::pure_virtual(),
    },
},));

#[inline]
pub unsafe fn hash_value(types: *const VectorTypePtrAllocator) -> usize {
    let mut hash: usize = 0;
    for t in rt::values(VectorTypePtrAllocator::begin_const(types).__i, VectorTypePtrAllocator::end_const(types).__i) {
        hash = hash_combine_usize(hash, &raw const t);
    }
    hash
}

impl HashValue for *const VectorTypePtrAllocator {
    #[inline(always)]
    unsafe fn hash_value(types: Self) -> usize { hash_value(types) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndType {
    pub name: basic_string<i8>,
    pub type_: *const Type,
}

impl NameAndType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, &raw const (*p1).name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).name, &raw const (*p1).name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl ConstructCopy<*const NameAndType, 0, (), (), (), (), (), (), (), (), (), (), 0> for NameAndType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { NameAndType::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { NameAndType::destroy(this) }
}

impl rt::Destroy for NameAndType {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameAndType) { NameAndType::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Field {
    pub pos: SourcePosition,
    pub aggregate: *const AggregateType,
    pub index: optional<ClassFieldIndexInfo>,
    pub name_and_type: NameAndType,
    /// The byte offset of this field from the beginning of the containing class or
    /// struct. Most structs are never packed together in memory, and are only used
    /// to hold a batch of related CSA TNode values, in which case |offset| is
    /// irrelevant.
    /// The offset may be unknown because the field is after an indexed field or
    /// because we don't support the struct field for on-heap layouts.
    pub offset: optional<usize>,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub index_is_constant: bool,
    pub synchronization: FieldSynchronization,
}

impl Field {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::construct_copy(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::construct_move(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::assign(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        (*this).aggregate = (*p1).aggregate;
        (*this).index = (*p1).index;
        NameAndType::assign_move(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).index_is_constant = (*p1).index_is_constant;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameAndType::destroy(&raw mut (*this).name_and_type); }
}

impl ConstructCopy<*const Field, 0, (), (), (), (), (), (), (), (), (), (), 0> for Field {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Field::construct_copy(this, p1) }
}

impl ConstructCopy<*mut Field, 0, (), (), (), (), (), (), (), (), (), (), 0> for Field {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Field::construct_move(this, p1) }
}

impl AssignMove<*const Field, (), ()> for Field {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { Field::assign(this, p1) }
}

impl AssignMove<*mut Field, (), ()> for Field {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { Field::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Field {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Field::destroy(this) }
}

impl rt::Destroy for Field {
    #[inline(always)]
    unsafe fn destroy(this: *mut Field) { Field::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopType {
    pub base: Type,
    pub reason: basic_string<i8>,
    pub source_type: *const Type,
}

impl TopType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).reason);
        Type::destroy(this as *mut Type);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_top_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) { unreachable!() }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::get_generated_t_node_type_name(ret, (*this).source_type));
    }

    #[inline]
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                add_str_move(t_2.p(), c"inaccessible ".as_ptr(), {
                    rt::ok!(Type::to_string(t.p(), (*this).source_type));
                    t.live()
                });
                t_2.live()
            });
        }
        basic_stringstream::str(ret, s);
    }

    #[inline]
    pub unsafe fn source_type(this: *const Self) -> *const Type { (*this).source_type }

    #[inline]
    pub unsafe fn reason(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).reason);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, reason: *mut basic_string<i8>, source_type: *const Type) {
        Type::construct(
            this as *mut Type,
            TypeBaseKind::TopType,
            std::ptr::null::<Type>(),
            &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
        );

        (*this).base.base.vptr = &raw const TOP_TYPE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).reason, reason);
        (*this).source_type = source_type;
    }

    #[inline]
    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_with_s(ret, c"TopType".as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

pub static TOP_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque7TopTypeE",
    TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopTypeVtable {
    pub destroy: unsafe fn(*mut TopType),
    pub delete: unsafe fn(*mut TopType),
    pub is_subtype_of: unsafe fn(*const TopType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub is_constexpr: unsafe fn(*const TopType) -> bool,
    pub is_transient: unsafe fn(*const TopType) -> bool,
    pub non_constexpr_version: unsafe fn(*const TopType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const TopType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub set_constexpr_version: unsafe fn(*const TopType, *const Type),
    pub constexpr_version: unsafe fn(*const TopType) -> *const Type,
    pub alignment_log2: unsafe fn(*const TopType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const TopType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const TopType),
}

pub static TOP_TYPE_VTABLE: rt::Const<(rt::VTable<TopTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TOP_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TopTypeVtable {
        destroy: TopType::destroy,
        delete: |p0| unsafe {
            TopType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
        is_transient: |p0| unsafe { Type::is_transient(p0 as *const Type) },
        non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
        },
        get_type_checkers: |p0, p1| unsafe { Type::get_type_checkers(p0, p1 as *const Type) },
        get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
        get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
        to_explicit_string: TopType::to_explicit_string,
        get_generated_type_name_impl: TopType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: TopType::get_generated_t_node_type_name_impl,
        simple_name_impl: TopType::simple_name_impl,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractType {
    pub base: Type,
    pub flags: Flags<AbstractTypeFlag, i32>,
    pub name: basic_string<i8>,
    pub generated_type: basic_string<i8>,
    pub non_constexpr_version: *const Type,
}

impl AbstractType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).generated_type);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        Type::destroy(this as *mut Type);
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }

    #[inline]
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, Self::name(this));
    }

    #[inline]
    pub unsafe fn is_constexpr(this: *const Self) -> bool {
        let is_constexpr = bitand_4::<AbstractTypeFlag, i32>((*this).flags, AbstractTypeFlag::Constexpr).to_i32() != 0;
        is_constexpr
    }

    #[inline]
    pub unsafe fn non_constexpr_version(this: *const Self) -> *const Type {
        if !(*this).non_constexpr_version.is_null() {
            return (*this).non_constexpr_version;
        }
        if !Self::is_constexpr(this) {
            return this as *const Type;
        }
        if !Type::parent(this as *const Type).is_null() {
            let object = Type::parent(this as *const Type);
            return ((**(object as *const *const TypeVtable)).non_constexpr_version)(object);
        }
        std::ptr::null::<Type>()
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        parent: *const Type,
        flags: Flags<AbstractTypeFlag, i32>,
        name: *const basic_string<i8>,
        generated_type: *const basic_string<i8>,
        non_constexpr_version: *const Type,
        specialized_from: *mut OptionalGenericType,
    ) {
        {
            rt::temp!(t, OptionalGenericType);
            Type::construct(this as *mut Type, TypeBaseKind::AbstractType, parent, {
                OptionalGenericType::construct_copy(t.p(), specialized_from);
                t.live()
            });
        }

        (*this).base.base.vptr = &raw const ABSTRACT_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags = flags;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        <basic_string<i8>>::construct_copy(&raw mut (*this).generated_type, generated_type);
        (*this).non_constexpr_version = non_constexpr_version;
        if !parent.is_null() {}
    }

    #[inline]
    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        if Self::is_constexpr(this) {
            let non_constexpr_version: *const Type = Self::non_constexpr_version(this);
            if non_constexpr_version.is_null() {
                {
                    report_error_5::<[i8; 49], Self>(
                        rt::literal(b"Cannot find non-constexpr type corresponding to \0"),
                        this,
                    );
                    return rt::nothing();
                };
            }
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(ret, c"constexpr_".as_ptr(), {
                    rt::ok!(Type::simple_name(t.p(), non_constexpr_version));
                    t.live()
                });
            }
            return;
        }
        <basic_string<i8>>::construct_copy(ret, Self::name(this));
    }

    #[inline]
    pub unsafe fn is_transient(this: *const Self) -> bool {
        bitand_4::<AbstractTypeFlag, i32>((*this).flags, AbstractTypeFlag::Transient).to_i32() != 0
    }

    #[inline]
    pub unsafe fn use_parent_type_checker(this: *const Self) -> bool {
        bitand_4::<AbstractTypeFlag, i32>((*this).flags, AbstractTypeFlag::UseParentTypeChecker).to_i32() != 0
    }
}

pub static ABSTRACT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque12AbstractTypeE", TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeVtable {
    pub destroy: unsafe fn(*mut AbstractType),
    pub delete: unsafe fn(*mut AbstractType),
    pub is_subtype_of: unsafe fn(*const AbstractType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub is_constexpr: unsafe fn(*const AbstractType) -> bool,
    pub is_transient: unsafe fn(*const AbstractType) -> bool,
    pub non_constexpr_version: unsafe fn(*const AbstractType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const AbstractType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub set_constexpr_version: unsafe fn(*const AbstractType, *const Type),
    pub constexpr_version: unsafe fn(*const AbstractType) -> *const Type,
    pub alignment_log2: unsafe fn(*const AbstractType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const AbstractType),
}

pub static ABSTRACT_TYPE_VTABLE: rt::Const<(rt::VTable<AbstractTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ABSTRACT_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AbstractTypeVtable {
        destroy: AbstractType::destroy,
        delete: |p0| unsafe {
            AbstractType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: AbstractType::is_constexpr,
        is_transient: AbstractType::is_transient,
        non_constexpr_version: AbstractType::non_constexpr_version,
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
        },
        get_type_checkers: AbstractType::get_type_checkers,
        get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
        get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: AbstractType::alignment_log2,
        to_explicit_string: AbstractType::to_explicit_string,
        get_generated_type_name_impl: AbstractType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: AbstractType::get_generated_t_node_type_name_impl,
        simple_name_impl: AbstractType::simple_name_impl,
    },
},));

/// For now, builtin pointers are restricted to Torque-defined builtins.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerType {
    pub base: Type,
    pub parameter_types: VectorTypePtrAllocator,
    pub return_type: *const Type,
    pub function_pointer_type_id: usize,
}

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Type::construct_copy(this as *mut Type, &raw const (*p1).base);

        (*this).base.base.vptr = &raw const BUILTIN_POINTER_TYPE_VTABLE.0.0.slots as *const rt::Table;
        VectorTypePtrAllocator::construct_copy_2(&raw mut (*this).parameter_types, &raw const (*p1).parameter_types);
        (*this).return_type = (*p1).return_type;
        (*this).function_pointer_type_id = (*p1).function_pointer_type_id;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorTypePtrAllocator::destroy_3(&raw mut (*this).parameter_types);
        Type::destroy(this as *mut Type);
    }
}

impl ConstructCopy<*mut BuiltinPointerType, 0, (), (), (), (), (), (), (), (), (), (), 0> for BuiltinPointerType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BuiltinPointerType::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BuiltinPointerType::destroy(this) }
}

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_builtin_pointer_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::get_generated_type_name(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::get_generated_t_node_type_name(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn parameter_types(this: *const Self) -> *const VectorTypePtrAllocator {
        &raw const (*this).parameter_types
    }

    #[inline]
    pub unsafe fn return_type(this: *const Self) -> *const Type { (*this).return_type }
}

#[inline]
pub unsafe fn hash_value_builtin_pointer_type(p: *const BuiltinPointerType) -> usize {
    let mut result: usize = hash_value_v_const::<Type>((*p).return_type);
    for parameter in rt::values(
        VectorTypePtrAllocator::begin_const(&raw const (*p).parameter_types).__i,
        VectorTypePtrAllocator::end_const(&raw const (*p).parameter_types).__i,
    ) {
        result = hash_combine_usize(result, &raw const parameter);
    }
    result
}

impl BuiltinPointerType {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).parameter_types, &raw const (*other).parameter_types)
            && (*this).return_type == (*other).return_type
    }

    #[inline]
    pub unsafe fn function_pointer_type_id(this: *const Self) -> usize { (*this).function_pointer_type_id }

    #[inline]
    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) {
        {
            rt::temp!(t, [TypeChecker; 1]);
            VectorTypeChecker::construct_from_initializer_list_initializer_list_5(
                ret,
                initializer_list::<TypeChecker> {
                    __begin: {
                        let a = t.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::construct_with_s(
                                &raw mut (*a).type_,
                                c"Smi".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );

                            <basic_string<i8>>::construct_with_s(
                                &raw mut (*a).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t.live()
                    } as *const TypeChecker,
                    __size: 1,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        parent: *const Type,
        parameter_types: *mut VectorTypePtrAllocator,
        return_type: *const Type,
        function_pointer_type_id: usize,
    ) {
        Type::construct(
            this as *mut Type,
            TypeBaseKind::BuiltinPointerType,
            parent,
            &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
        );

        (*this).base.base.vptr = &raw const BUILTIN_POINTER_TYPE_VTABLE.0.0.slots as *const rt::Table;
        VectorTypePtrAllocator::construct_copy_2(&raw mut (*this).parameter_types, parameter_types);
        (*this).return_type = return_type;
        (*this).function_pointer_type_id = function_pointer_type_id;
    }
}

pub static BUILTIN_POINTER_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque18BuiltinPointerTypeE", TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinPointerTypeVtable {
    pub destroy: unsafe fn(*mut BuiltinPointerType),
    pub delete: unsafe fn(*mut BuiltinPointerType),
    pub is_subtype_of: unsafe fn(*const BuiltinPointerType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub is_constexpr: unsafe fn(*const BuiltinPointerType) -> bool,
    pub is_transient: unsafe fn(*const BuiltinPointerType) -> bool,
    pub non_constexpr_version: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const BuiltinPointerType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub set_constexpr_version: unsafe fn(*const BuiltinPointerType, *const Type),
    pub constexpr_version: unsafe fn(*const BuiltinPointerType) -> *const Type,
    pub alignment_log2: unsafe fn(*const BuiltinPointerType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const BuiltinPointerType),
}

impl rt::Destroy for BuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinPointerType) { BuiltinPointerType::destroy(this) }
}

pub static BUILTIN_POINTER_TYPE_VTABLE: rt::Const<(rt::VTable<BuiltinPointerTypeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BUILTIN_POINTER_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BuiltinPointerTypeVtable {
            destroy: BuiltinPointerType::destroy,
            delete: |p0| unsafe {
                BuiltinPointerType::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
            simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
            is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
            is_transient: |p0| unsafe { Type::is_transient(p0 as *const Type) },
            non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
            get_constexpr_generated_type_name: |p0, p1| unsafe {
                Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
            },
            get_type_checkers: BuiltinPointerType::get_type_checkers,
            get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
            get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
            set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
            constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
            alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
            to_explicit_string: BuiltinPointerType::to_explicit_string,
            get_generated_type_name_impl: BuiltinPointerType::get_generated_type_name_impl,
            get_generated_t_node_type_name_impl: BuiltinPointerType::get_generated_t_node_type_name_impl,
            simple_name_impl: BuiltinPointerType::simple_name_impl,
        },
    },));

impl HashValue for *const BuiltinPointerType {
    #[inline(always)]
    unsafe fn hash_value(p: Self) -> usize { hash_value_builtin_pointer_type(p) }
}

impl Eq for BuiltinPointerType {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { BuiltinPointerType::eq(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeLess {
    pub _empty: u8,
}

impl TypeLess {
    #[inline]
    pub unsafe fn call(self, a: *const Type, b: *const Type) -> bool { lt(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionType {
    pub base: Type,
    pub types: SetType,
}

impl UnionType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        Type::construct_copy(this as *mut Type, p1 as *const Type);

        (*this).base.base.vptr = &raw const UNION_TYPE_VTABLE.0.0.slots as *const rt::Table;
        SetType::construct_copy(&raw mut (*this).types, &raw const (*p1).types);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Type::construct_copy(this as *mut Type, &raw const (*p1).base);
        (*this).base.base.vptr = &raw const UNION_TYPE_VTABLE.0.0.slots as *const rt::Table;
        SetType::construct_move(&raw mut (*this).types, &raw mut (*p1).types);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetType::destroy_4(&raw mut (*this).types);
        Type::destroy(this as *mut Type);
    }
}

impl ConstructCopy<*mut UnionType, 0, (), (), (), (), (), (), (), (), (), (), 0> for UnionType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { UnionType::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnionType::destroy(this) }
}

impl UnionType {
    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_union_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str_move(t_2.p(), c"TNode<".as_ptr(), {
                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), this as *const Type));
                        t.live()
                    });
                    t_2.live()
                },
                c">".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn hash_value_union_type(p: *const UnionType) -> usize {
    let mut result: usize = 0;
    let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*p).types);
    let end: TreeConstIteratorType = SetType::end_const(&raw const (*p).types);
    while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
        let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
        result = hash_combine_usize(result, &raw const t);
        TreeConstIteratorType::inc(&raw mut begin);
    }
    result
}

impl UnionType {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        set::eq::<*const Type, TypeLess, __tree_node<*const Type, *const Type>>(
            &raw const (*this).types,
            &raw const (*other).types,
        )
    }

    #[inline]
    pub unsafe fn get_single_member(this: *const Self) -> optional<*const Type> {
        if SetType::size(&raw const (*this).types) == 1 {
            return optional::from_v_2(*TreeConstIteratorType::deref::<*const Type>(&SetType::begin_const(
                &raw const (*this).types,
            )));
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }

    #[inline]
    pub unsafe fn is_subtype_of(this: *const Self, other: *const Type) -> bool {
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let member = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if !((**(member as *const *const TypeVtable)).is_subtype_of)(member, other) {
                return false;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn is_supertype_of(this: *const Self, other: *const Type) -> bool {
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let member = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if ((**(other as *const *const TypeVtable)).is_subtype_of)(other, member) {
                return true;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn is_transient(this: *const Self) -> bool {
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let member = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if ((**(member as *const *const TypeVtable)).is_transient)(member) {
                return true;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        false
    }

    #[inline]
    pub unsafe fn is_constexpr(this: *const Self) -> bool {
        let object = Type::parent(this as *const Type);
        ((**(object as *const *const TypeVtable)).is_constexpr)(object)
    }

    #[inline]
    pub unsafe fn non_constexpr_version(this: *const Self) -> *const Type {
        if !Self::is_constexpr(this) {
            return this as *const Type;
        }
        let object = Type::parent(this as *const Type);
        ((**(object as *const *const TypeVtable)).non_constexpr_version)(object)
    }

    #[inline]
    pub unsafe fn extend(this: *mut Self, mut t: *const Type) {
        let union_type: *const Self = Self::dynamic_cast(t as *const TypeBase);
        if !union_type.is_null() {
            let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*union_type).types);
            let end: TreeConstIteratorType = SetType::end_const(&raw const (*union_type).types);
            while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
                let member = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
                rt::ok!(Self::extend(this, member));
                TreeConstIteratorType::inc(&raw mut begin);
            }
        } else {
            if ((**(t as *const *const TypeVtable)).is_subtype_of)(t, this as *const Type) {
                return;
            }
            Type::set_parent(this as *mut Type, rt::ok!(Type::common_supertype(Type::parent(this as *const Type), t)));
            erase_if(&raw mut (*this).types, ExtendClosure { t: &raw mut t });
            SetType::insert_3(&raw mut (*this).types, &raw const t);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendClosure {
    pub t: *mut *const Type,
}

impl ExtendClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, member: *const Type) -> bool {
        ((**(member as *const *const TypeVtable)).is_subtype_of)(member, *(*this).t)
    }
}

impl UnionType {
    #[inline]
    pub unsafe fn from_type(ret: *mut Self, t: *const Type) {
        let union_type: *const Self = Self::dynamic_cast(t as *const TypeBase);
        if !union_type.is_null() {
            Self::construct_copy(ret, union_type);
        } else {
            Self::construct(ret, t);
        }
    }

    #[inline]
    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) {
        *ret = VectorTypeChecker::new();
        let _result = rt::guard(ret);
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            {
                let member = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
                let mut sub_result = rt::room!(VectorTypeChecker);
                ((**(member as *const *const TypeVtable)).get_type_checkers)(&raw mut sub_result, member);
                let _sub_result = rt::guard(&raw mut sub_result);
                VectorTypeChecker::insert_with_last_ptr___wrap_iter_ptr___wrap_iter_2(
                    ret,
                    __wrap_iter::<*const TypeChecker>::from_ptr(VectorTypeChecker::end(ret)),
                    VectorTypeChecker::begin(&raw mut sub_result),
                    VectorTypeChecker::end(&raw mut sub_result),
                );
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, t: *const Type) {
        Type::construct(
            this as *mut Type,
            TypeBaseKind::UnionType,
            t,
            &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
        );

        (*this).base.base.vptr = &raw const UNION_TYPE_VTABLE.0.0.slots as *const rt::Table;
        SetType::construct_with_il_type_less(
            &raw mut (*this).types,
            initializer_list::<*const Type> {
                __begin: &[t] as *const [*const Type; 1] as *const *const Type,
                __size: 1,
            },
            rt::zeroed!(TypeLess),
        );
    }
}

pub static UNION_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque9UnionTypeE", TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeVtable {
    pub destroy: unsafe fn(*mut UnionType),
    pub delete: unsafe fn(*mut UnionType),
    pub is_subtype_of: unsafe fn(*const UnionType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub is_constexpr: unsafe fn(*const UnionType) -> bool,
    pub is_transient: unsafe fn(*const UnionType) -> bool,
    pub non_constexpr_version: unsafe fn(*const UnionType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const UnionType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub set_constexpr_version: unsafe fn(*const UnionType, *const Type),
    pub constexpr_version: unsafe fn(*const UnionType) -> *const Type,
    pub alignment_log2: unsafe fn(*const UnionType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const UnionType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const UnionType),
}

impl rt::Destroy for UnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnionType) { UnionType::destroy(this) }
}

pub static UNION_TYPE_VTABLE: rt::Const<(rt::VTable<UnionTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: UNION_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: UnionTypeVtable {
        destroy: UnionType::destroy,
        delete: |p0| unsafe {
            UnionType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: UnionType::is_subtype_of,
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: UnionType::is_constexpr,
        is_transient: UnionType::is_transient,
        non_constexpr_version: UnionType::non_constexpr_version,
        get_constexpr_generated_type_name: UnionType::get_constexpr_generated_type_name,
        get_type_checkers: UnionType::get_type_checkers,
        get_runtime_type: UnionType::get_runtime_type,
        get_debug_type: UnionType::get_debug_type,
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
        to_explicit_string: UnionType::to_explicit_string,
        get_generated_type_name_impl: UnionType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: UnionType::get_generated_t_node_type_name_impl,
        simple_name_impl: UnionType::simple_name_impl,
    },
},));

impl HashValue for *const UnionType {
    #[inline(always)]
    unsafe fn hash_value(p: Self) -> usize { hash_value_union_type(p) }
}

impl Eq for UnionType {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { UnionType::eq(this, other) }
}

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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).pos = (*p1).pos;
        NameAndType::construct_copy(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        NameAndType::construct_move(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        NameAndType::assign(&raw mut (*this).name_and_type, &raw const (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).pos = (*p1).pos;
        NameAndType::assign_move(&raw mut (*this).name_and_type, &raw mut (*p1).name_and_type);
        (*this).offset = (*p1).offset;
        (*this).num_bits = (*p1).num_bits;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameAndType::destroy(&raw mut (*this).name_and_type); }
}

impl ConstructCopy<*const BitField, 0, (), (), (), (), (), (), (), (), (), (), 0> for BitField {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BitField::construct_copy(this, p1) }
}

impl ConstructCopy<*mut BitField, 0, (), (), (), (), (), (), (), (), (), (), 0> for BitField {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { BitField::construct_move(this, p1) }
}

impl AssignMove<*mut BitField, (), ()> for BitField {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { BitField::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BitField::destroy(this) }
}

impl rt::Destroy for BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitField) { BitField::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructType {
    pub base: Type,
    pub namespace: *mut Namespace,
    pub decl: *const BitFieldStructDeclaration,
    pub fields: VectorBitField,
}

impl BitFieldStructType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorBitField::destroy_8(&raw mut (*this).fields);
        Type::destroy(this as *mut Type);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_bit_field_struct_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::get_generated_type_name(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(Type::get_generated_t_node_type_name(ret, Type::parent(this as *const Type)));
    }

    #[inline]
    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) {
        let object = Type::parent(this as *const Type);
        ((**(object as *const *const TypeVtable)).get_type_checkers)(ret, object);
    }

    #[inline]
    pub unsafe fn set_constexpr_version(this: *const Self, p1: *const Type) { unreachable!() }

    #[inline]
    pub unsafe fn constexpr_version(this: *const Self) -> *const Type {
        let object = Type::parent(this as *const Type);
        ((**(object as *const *const TypeVtable)).constexpr_version)(object)
    }

    #[inline]
    pub unsafe fn register_field(this: *mut Self, field: *mut BitField) {
        VectorBitField::push_back_move_move_10(&raw mut (*this).fields, field);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*(*(*this).decl).base.name).value }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> *const VectorBitField { &raw const (*this).fields }

    #[inline]
    pub unsafe fn cpp_scope(this: *const Self) -> *const OptionalStringBasicString {
        &raw const (*(*this).decl).cpp_scope
    }

    #[inline]
    pub unsafe fn get_position(this: *const Self) -> SourcePosition { (*((*this).decl as *const AstNode)).pos }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        nspace: *mut Namespace,
        parent: *const Type,
        decl: *const BitFieldStructDeclaration,
    ) {
        Type::construct(
            this as *mut Type,
            TypeBaseKind::BitFieldStructType,
            parent,
            &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
        );

        (*this).base.base.vptr = &raw const BIT_FIELD_STRUCT_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).namespace = nspace;
        (*this).decl = decl;
        (*this).fields = VectorBitField::new();
    }

    #[inline]
    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, Self::name(this));
    }
}

pub static BIT_FIELD_STRUCT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque18BitFieldStructTypeE", TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructTypeVtable {
    pub destroy: unsafe fn(*mut BitFieldStructType),
    pub delete: unsafe fn(*mut BitFieldStructType),
    pub is_subtype_of: unsafe fn(*const BitFieldStructType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub is_constexpr: unsafe fn(*const BitFieldStructType) -> bool,
    pub is_transient: unsafe fn(*const BitFieldStructType) -> bool,
    pub non_constexpr_version: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const BitFieldStructType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub set_constexpr_version: unsafe fn(*const BitFieldStructType, *const Type),
    pub constexpr_version: unsafe fn(*const BitFieldStructType) -> *const Type,
    pub alignment_log2: unsafe fn(*const BitFieldStructType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const BitFieldStructType),
}

pub static BIT_FIELD_STRUCT_TYPE_VTABLE: rt::Const<(rt::VTable<BitFieldStructTypeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BIT_FIELD_STRUCT_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BitFieldStructTypeVtable {
            destroy: BitFieldStructType::destroy,
            delete: |p0| unsafe {
                BitFieldStructType::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
            simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
            is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
            is_transient: |p0| unsafe { Type::is_transient(p0 as *const Type) },
            non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
            get_constexpr_generated_type_name: |p0, p1| unsafe {
                Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
            },
            get_type_checkers: BitFieldStructType::get_type_checkers,
            get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
            get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
            set_constexpr_version: BitFieldStructType::set_constexpr_version,
            constexpr_version: BitFieldStructType::constexpr_version,
            alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
            to_explicit_string: BitFieldStructType::to_explicit_string,
            get_generated_type_name_impl: BitFieldStructType::get_generated_type_name_impl,
            get_generated_t_node_type_name_impl: BitFieldStructType::get_generated_t_node_type_name_impl,
            simple_name_impl: BitFieldStructType::simple_name_impl,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateType {
    pub base: Type,
    pub is_finalized: bool,
    pub fields: VectorField,
    pub namespace: *mut Namespace,
    pub name: basic_string<i8>,
    pub methods: VectorMethod,
}

impl AggregateType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const AGGREGATE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        VectorMethod::destroy_3(&raw mut (*this).methods);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        VectorField::destroy_8(&raw mut (*this).fields);
        Type::destroy(this as *mut Type);
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_aggregate_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) { unreachable!() }

    #[inline]
    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) { unreachable!() }

    #[inline]
    pub unsafe fn fields(this: *const Self) -> *const VectorField {
        if !(*(this as *mut Self)).is_finalized {
            rt::ok!(((**(this as *const *const AggregateTypeVtable)).finalize)(this));
        }
        &raw const (*this).fields
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).name }

    #[inline]
    pub unsafe fn nspace(this: *const Self) -> *mut Namespace { (*this).namespace }

    #[inline]
    pub unsafe fn register_field(this: *mut Self, field: *mut Field) -> *const Field {
        VectorField::push_back_9(&raw mut (*this).fields, field);
        VectorField::back(&raw mut (*this).fields)
    }

    #[inline]
    pub unsafe fn register_method(this: *mut Self, method: *mut Method) {
        VectorMethod::push_back_4(&raw mut (*this).methods, method);
    }

    #[inline]
    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) {
        {
            rt::temp!(t, [TypeChecker; 1]);
            VectorTypeChecker::construct_from_initializer_list_initializer_list_5(
                ret,
                initializer_list::<TypeChecker> {
                    __begin: {
                        let a = t.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::construct_copy(&raw mut (*a).type_, &raw const (*this).name);

                            <basic_string<i8>>::construct_with_s(
                                &raw mut (*a).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t.live()
                    } as *const TypeChecker,
                    __size: 1,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: TypeBaseKind,
        parent: *const Type,
        nspace: *mut Namespace,
        name: *const basic_string<i8>,
        specialized_from: *mut OptionalGenericType,
    ) {
        {
            rt::temp!(t, OptionalGenericType);
            Type::construct(this as *mut Type, kind, parent, {
                OptionalGenericType::construct_copy(t.p(), specialized_from);
                t.live()
            });
        }

        (*this).base.base.vptr = &raw const AGGREGATE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_finalized = false;
        (*this).fields = VectorField::new();

        (*this).namespace = nspace;
        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);

        (*this).methods = VectorMethod::new();
    }

    #[inline]
    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).name);
    }
}

pub static AGGREGATE_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13AggregateTypeE", TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateTypeVtable {
    pub destroy: unsafe fn(*mut AggregateType),
    pub delete: unsafe fn(*mut AggregateType),
    pub is_subtype_of: unsafe fn(*const AggregateType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub is_constexpr: unsafe fn(*const AggregateType) -> bool,
    pub is_transient: unsafe fn(*const AggregateType) -> bool,
    pub non_constexpr_version: unsafe fn(*const AggregateType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const AggregateType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub set_constexpr_version: unsafe fn(*const AggregateType, *const Type),
    pub constexpr_version: unsafe fn(*const AggregateType) -> *const Type,
    pub alignment_log2: unsafe fn(*const AggregateType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const AggregateType),
    pub finalize: unsafe fn(*const AggregateType),
    pub register_field: unsafe fn(*mut AggregateType, *mut Field) -> *const Field,
}

impl rt::Destroy for AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateType) { AggregateType::destroy(this) }
}

pub static AGGREGATE_TYPE_VTABLE: rt::Const<(rt::VTable<AggregateTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AGGREGATE_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AggregateTypeVtable {
        destroy: AggregateType::destroy,
        delete: |p0| unsafe {
            AggregateType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
        is_transient: |p0| unsafe { Type::is_transient(p0 as *const Type) },
        non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
        },
        get_type_checkers: AggregateType::get_type_checkers,
        get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
        get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
        to_explicit_string: |p0, p1| rt::pure_virtual(),
        get_generated_type_name_impl: AggregateType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: AggregateType::get_generated_t_node_type_name_impl,
        simple_name_impl: AggregateType::simple_name_impl,
        finalize: |p0| rt::pure_virtual(),
        register_field: AggregateType::register_field,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub base: AggregateType,
    pub decl: *const StructDeclaration,
    pub generated_type_name: basic_string<i8>,
}

impl StructType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).generated_type_name);
        AggregateType::destroy(this as *mut AggregateType);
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
    pub unsafe fn dynamic_cast_2(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_struct_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut TypeBase) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !TypeBase::is_struct_type(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }
}

pub static STRUCT_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque10StructTypeE", AGGREGATE_TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructTypeVtable {
    pub destroy: unsafe fn(*mut StructType),
    pub delete: unsafe fn(*mut StructType),
    pub is_subtype_of: unsafe fn(*const StructType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub is_constexpr: unsafe fn(*const StructType) -> bool,
    pub is_transient: unsafe fn(*const StructType) -> bool,
    pub non_constexpr_version: unsafe fn(*const StructType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const StructType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub set_constexpr_version: unsafe fn(*const StructType, *const Type),
    pub constexpr_version: unsafe fn(*const StructType) -> *const Type,
    pub alignment_log2: unsafe fn(*const StructType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const StructType),
    pub finalize: unsafe fn(*const StructType),
    pub register_field: unsafe fn(*mut StructType, *mut Field) -> *const Field,
}

pub static STRUCT_TYPE_VTABLE: rt::Const<(rt::VTable<StructTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: STRUCT_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StructTypeVtable {
        destroy: StructType::destroy,
        delete: |p0| unsafe {
            StructType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
        is_transient: |p0| unsafe { Type::is_transient(p0 as *const Type) },
        non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
        },
        get_type_checkers: |p0, p1| unsafe { AggregateType::get_type_checkers(p0, p1 as *const AggregateType) },
        get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
        get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: StructType::alignment_log2,
        to_explicit_string: StructType::to_explicit_string,
        get_generated_type_name_impl: StructType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: |p0, p1| unsafe {
            AggregateType::get_generated_t_node_type_name_impl(p0, p1 as *const AggregateType)
        },
        simple_name_impl: StructType::simple_name_impl,
        finalize: StructType::finalize,
        register_field: |p0, p1| unsafe { AggregateType::register_field(p0 as *mut AggregateType, p1) },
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
    pub flags: Flags<ClassFlag, i32>,
    pub generates: basic_string<i8>,
    pub decl: *const ClassDeclaration,
    pub alias: *const TypeAlias,
    pub own_instance_type: optional<i32>,
    pub instance_type_range: OptionalI32Pair,
}

impl ClassType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).generates);
        AggregateType::destroy(this as *mut AggregateType);
    }

    #[inline]
    pub unsafe fn dynamic_cast_2(declarable: *const TypeBase) -> *const Self {
        if declarable.is_null() {
            return std::ptr::null::<Self>();
        }
        if !TypeBase::is_class_type(declarable) {
            return std::ptr::null::<Self>();
        }
        declarable as *const Self
    }

    #[inline]
    pub unsafe fn dynamic_cast(declarable: *mut TypeBase) -> *mut Self {
        if declarable.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !TypeBase::is_class_type(declarable) {
            return std::ptr::null_mut::<Self>();
        }
        declarable as *mut Self
    }

    #[inline]
    pub unsafe fn cast(declarable: *const TypeBase) -> *const Self { declarable as *const Self }

    #[inline]
    pub unsafe fn is_extern(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::Extern).to_i32() != 0
    }

    #[inline]
    pub unsafe fn do_not_generate_instance_type_check(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::DoNotGenerateInstanceTypeCheck).to_i32()
            != 0
    }

    #[inline]
    pub unsafe fn is_transient(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::Transient).to_i32() != 0
    }

    #[inline]
    pub unsafe fn is_abstract(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::Abstract).to_i32() != 0
    }

    #[inline]
    pub unsafe fn is_layout_defined_in_cpp(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::CppObjectLayoutDefinition).to_i32() != 0
    }

    #[inline]
    pub unsafe fn has_same_instance_type_as_parent(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::HasSameInstanceTypeAsParent).to_i32() != 0
    }

    #[inline]
    pub unsafe fn should_generate_cpp_object_layout_definition_asserts(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::CppObjectLayoutDefinition).to_i32() != 0
            && bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::GenerateCppClassDefinitions).to_i32()
                != 0
    }

    #[inline]
    pub unsafe fn should_export(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::Export).to_i32() != 0
    }

    #[inline]
    pub unsafe fn is_shape(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::IsShape).to_i32() != 0
    }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> usize {
        if !(*(&raw const (*this).base as *mut AggregateType)).is_finalized {
            rt::ok!(Self::finalize(this));
        }
        (*this).header_size
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> ResidueClass {
        if !(*(&raw const (*this).base as *mut AggregateType)).is_finalized {
            rt::ok!(Self::finalize(this));
        }
        (*this).size
    }

    #[inline]
    pub unsafe fn get_super_class(this: *const Self) -> *const Self {
        if Type::parent(this as *const Type).is_null() {
            return std::ptr::null::<Self>();
        }
        if TypeBase::is_class_type(Type::parent(this as *const Type) as *const TypeBase) {
            Self::dynamic_cast_2(Type::parent(this as *const Type) as *const TypeBase)
        } else {
            std::ptr::null::<Self>()
        }
    }

    #[inline]
    pub unsafe fn register_field(this: *mut Self, field: *mut Field) -> *const Field {
        rt::temp!(t, Field);
        AggregateType::register_field(this as *mut AggregateType, {
            Field::construct_copy(t.p(), field);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn get_instance_type_constraints(this: *const Self) -> *const InstanceTypeConstraints {
        &raw const (*(*this).decl).instance_type_constraints
    }

    #[inline]
    pub unsafe fn is_highest_instance_type_within_parent(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::HighestInstanceTypeWithinParent).to_i32()
            != 0
    }

    #[inline]
    pub unsafe fn is_lowest_instance_type_within_parent(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::LowestInstanceTypeWithinParent).to_i32()
            != 0
    }

    #[inline]
    pub unsafe fn has_undefined_layout(this: *const Self) -> bool {
        bitand_4::<ClassFlag, i32>((*(this as *mut Self)).flags, ClassFlag::UndefinedLayout).to_i32() != 0
    }

    #[inline]
    pub unsafe fn get_position(this: *const Self) -> SourcePosition { (*((*this).decl as *const AstNode)).pos }
}

pub static CLASS_TYPE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque9ClassTypeE", AGGREGATE_TYPE_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassTypeVtable {
    pub destroy: unsafe fn(*mut ClassType),
    pub delete: unsafe fn(*mut ClassType),
    pub is_subtype_of: unsafe fn(*const ClassType, *const Type) -> bool,
    pub simple_name: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub is_constexpr: unsafe fn(*const ClassType) -> bool,
    pub is_transient: unsafe fn(*const ClassType) -> bool,
    pub non_constexpr_version: unsafe fn(*const ClassType) -> *const Type,
    pub get_constexpr_generated_type_name: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub get_type_checkers: unsafe fn(*mut VectorTypeChecker, *const ClassType),
    pub get_runtime_type: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub get_debug_type: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub set_constexpr_version: unsafe fn(*const ClassType, *const Type),
    pub constexpr_version: unsafe fn(*const ClassType) -> *const Type,
    pub alignment_log2: unsafe fn(*const ClassType) -> usize,
    pub to_explicit_string: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub get_generated_type_name_impl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub get_generated_t_node_type_name_impl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub simple_name_impl: unsafe fn(*mut basic_string<i8>, *const ClassType),
    pub finalize: unsafe fn(*const ClassType),
    pub register_field: unsafe fn(*mut ClassType, *mut Field) -> *const Field,
}

pub static CLASS_TYPE_VTABLE: rt::Const<(rt::VTable<ClassTypeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_TYPE_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassTypeVtable {
        destroy: ClassType::destroy,
        delete: |p0| unsafe {
            ClassType::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_subtype_of: |p0, p1| unsafe { Type::is_subtype_of(p0 as *const Type, p1) },
        simple_name: |p0, p1| unsafe { Type::simple_name(p0, p1 as *const Type) },
        is_constexpr: |p0| unsafe { Type::is_constexpr(p0 as *const Type) },
        is_transient: ClassType::is_transient,
        non_constexpr_version: |p0| unsafe { Type::non_constexpr_version(p0 as *const Type) },
        get_constexpr_generated_type_name: |p0, p1| unsafe {
            Type::get_constexpr_generated_type_name(p0, p1 as *const Type)
        },
        get_type_checkers: |p0, p1| unsafe { AggregateType::get_type_checkers(p0, p1 as *const AggregateType) },
        get_runtime_type: |p0, p1| unsafe { Type::get_runtime_type(p0, p1 as *const Type) },
        get_debug_type: |p0, p1| unsafe { Type::get_debug_type(p0, p1 as *const Type) },
        set_constexpr_version: |p0, p1| unsafe { Type::set_constexpr_version(p0 as *const Type, p1) },
        constexpr_version: |p0| unsafe { Type::constexpr_version(p0 as *const Type) },
        alignment_log2: |p0| unsafe { Type::alignment_log2(p0 as *const Type) },
        to_explicit_string: ClassType::to_explicit_string,
        get_generated_type_name_impl: ClassType::get_generated_type_name_impl,
        get_generated_t_node_type_name_impl: ClassType::get_generated_t_node_type_name_impl,
        simple_name_impl: |p0, p1| unsafe { AggregateType::simple_name_impl(p0, p1 as *const AggregateType) },
        finalize: ClassType::finalize,
        register_field: ClassType::register_field,
    },
},));

#[inline]
pub unsafe fn print_type(os: *mut basic_ostream, t: *const Type) -> *mut basic_ostream {
    {
        rt::temp!(t_2, basic_string<i8>);
        print_string(os, {
            rt::ok!(Type::to_string(t_2.p(), t));
            t_2.live()
        });
    }
    os
}

impl PrintType<Type> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_type(os: Self, t: *const Type) -> Self { print_type(os, t) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResult {
    pub type_: *const Type,
    pub constexpr_value: OptionalStringBasicString,
    pub stack_range: optional<StackRange>,
}

impl VisitResult {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        OptionalStringBasicString::construct_copy(&raw mut (*this).constexpr_value, &raw const (*p1).constexpr_value);
        (*this).stack_range = (*p1).stack_range;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        OptionalStringBasicString::construct_move(&raw mut (*this).constexpr_value, &raw mut (*p1).constexpr_value);
        (*this).stack_range = (*p1).stack_range;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        OptionalStringBasicString::assign_optional_string(
            &raw mut (*this).constexpr_value,
            &raw const (*p1).constexpr_value,
        );
        (*this).stack_range = (*p1).stack_range;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        OptionalStringBasicString::assign_move_string_basic_string(
            &raw mut (*this).constexpr_value,
            &raw mut (*p1).constexpr_value,
        );
        (*this).stack_range = (*p1).stack_range;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).constexpr_value); }
}

impl ConstructCopy<*const VisitResult, 0, (), (), (), (), (), (), (), (), (), (), 0> for VisitResult {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { VisitResult::construct_copy(this, p1) }
}

impl ConstructCopy<*mut VisitResult, 0, (), (), (), (), (), (), (), (), (), (), 0> for VisitResult {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { VisitResult::construct_move(this, p1) }
}

impl AssignMove<*const VisitResult, (), ()> for VisitResult {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { VisitResult::assign(this, p1) }
}

impl AssignMove<*mut VisitResult, (), ()> for VisitResult {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { VisitResult::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VisitResult::destroy(this) }
}

impl VisitResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: std::ptr::null::<Type>(),
            constexpr_value: OptionalStringBasicString::new(),
            stack_range: optional::<StackRange>::new(),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, type_: *const Type, constexpr_value: *const basic_string<i8>) {
        (*this).type_ = type_;
        OptionalStringBasicString::construct_from_v_3(&raw mut (*this).constexpr_value, constexpr_value);

        (*this).stack_range = optional::<StackRange>::new();
    }

    #[inline]
    pub unsafe fn construct_with_stack_range(this: *mut Self, type_: *const Type, stack_range: StackRange) {
        (*this).type_ = type_;
        (*this).constexpr_value = OptionalStringBasicString::new();

        (*this).stack_range = optional::<StackRange>::from_v_ref(stack_range);
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> *const Type { (*this).type_ }

    #[inline]
    pub unsafe fn constexpr_value(this: *const Self) -> *const basic_string<i8> {
        OptionalStringBasicString::deref(&raw const (*this).constexpr_value)
    }

    #[inline]
    pub unsafe fn stack_range(this: *const Self) -> *const StackRange {
        optional::<StackRange>::deref_2(&raw const (*this).stack_range)
    }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, new_type: *const Type) { (*this).type_ = new_type; }

    #[inline]
    pub unsafe fn is_on_stack(this: *const Self) -> bool {
        !eq_x::<optional<StackRange>>(&raw const (*this).stack_range, NULLOPT)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).type_ == (*other).type_
            && eq_string(&raw const (*this).constexpr_value, &raw const (*other).constexpr_value)
            && eq_stack_range(&raw const (*this).stack_range, &raw const (*other).stack_range)
    }
}

impl rt::Destroy for VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResult) { VisitResult::destroy(this) }
}

impl scope::New for VisitResult {
    #[inline(always)]
    unsafe fn new() -> Self { VisitResult::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitResultVector {
    pub base: VectorVisitResult,
}

impl VisitResultVector {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { base: VectorVisitResult::new_move(p1 as *mut VectorVisitResult) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorVisitResult::construct_copy_3(this as *mut VectorVisitResult, p1 as *const VectorVisitResult);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        VectorVisitResult::assign_move_vector_move_2(this as *mut VectorVisitResult, p1 as *mut VectorVisitResult);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorVisitResult::destroy_8(this as *mut VectorVisitResult); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: VectorVisitResult::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, init: initializer_list<VisitResult>) {
        VectorVisitResult::construct_from_initializer_list_initializer_list_5(this as *mut VectorVisitResult, init);
    }

    #[inline]
    pub unsafe fn compute_type_vector(ret: *mut VectorTypePtrAllocator, this: *const Self) {
        *ret = VectorTypePtrAllocator::new();
        let _result = rt::guard(ret);
        for visit_result in rt::each(
            VectorVisitResult::begin_const(this as *const VectorVisitResult).__i,
            VectorVisitResult::end_const(this as *const VectorVisitResult).__i,
        ) {
            VectorTypePtrAllocator::push_back_move_move_5(ret, VisitResult::type_(visit_result));
        }
        core::mem::forget(_result);
    }
}

impl rt::Destroy for VisitResultVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VisitResultVector) { VisitResultVector::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelDeclaration {
    pub name: *mut Identifier,
    pub types: VectorTypePtrAllocator,
}

impl LabelDeclaration {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { name: (*p1).name, types: VectorTypePtrAllocator::new_move(&raw mut (*p1).types) }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        VectorTypePtrAllocator::construct_copy_2(&raw mut (*this).types, &raw const (*p1).types);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtrAllocator::destroy_3(&raw mut (*this).types); }
}

impl New<*mut LabelDeclaration, false, (), (), (), false> for LabelDeclaration {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { LabelDeclaration::new_move(p1) }
}

impl ConstructCopy<*const LabelDeclaration, 0, (), (), (), (), (), (), (), (), (), (), 0> for LabelDeclaration {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { LabelDeclaration::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for LabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LabelDeclaration::destroy(this) }
}

impl rt::Destroy for LabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclaration) { LabelDeclaration::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterTypes {
    pub types: VectorTypePtrAllocator,
    pub var_args: bool,
}

impl ParameterTypes {
    #[inline]
    pub unsafe fn new() -> Self { Self { types: VectorTypePtrAllocator::new(), var_args: false } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { types: VectorTypePtrAllocator::new_move(&raw mut (*p1).types), var_args: (*p1).var_args }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorTypePtrAllocator::construct_copy_2(&raw mut (*this).types, &raw const (*p1).types);
        (*this).var_args = (*p1).var_args;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        VectorTypePtrAllocator::assign_x_vector(&raw mut (*this).types, &raw const (*p1).types);
        (*this).var_args = (*p1).var_args;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypePtrAllocator::destroy_3(&raw mut (*this).types); }
}

impl rt::Destroy for ParameterTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterTypes) { ParameterTypes::destroy(this) }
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
    pub parameter_names: VectorIdentifier_2,
    pub arguments_variable: OptionalStringBasicString,
    pub parameter_types: ParameterTypes,
    pub implicit_count: usize,
    pub return_type: *const Type,
    pub labels: VectorLabelDeclaration,
    pub transitioning: bool,
}

impl Signature {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorIdentifier_2::construct_copy_2(&raw mut (*this).parameter_names, &raw const (*p1).parameter_names);

        OptionalStringBasicString::construct_copy(
            &raw mut (*this).arguments_variable,
            &raw const (*p1).arguments_variable,
        );

        ParameterTypes::construct_copy(&raw mut (*this).parameter_types, &raw const (*p1).parameter_types);

        (*this).implicit_count = (*p1).implicit_count;
        (*this).return_type = (*p1).return_type;
        VectorLabelDeclaration::construct_copy_3(&raw mut (*this).labels, &raw const (*p1).labels);
        (*this).transitioning = (*p1).transitioning;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).parameter_names = VectorIdentifier_2::new_move(&raw mut (*p1).parameter_names);
        OptionalStringBasicString::construct_move(
            &raw mut (*this).arguments_variable,
            &raw mut (*p1).arguments_variable,
        );
        (*this).parameter_types = ParameterTypes::new_move(&raw mut (*p1).parameter_types);
        (*this).implicit_count = (*p1).implicit_count;
        (*this).return_type = (*p1).return_type;
        (*this).labels = VectorLabelDeclaration::new_move(&raw mut (*p1).labels);
        (*this).transitioning = (*p1).transitioning;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorLabelDeclaration::destroy_8(&raw mut (*this).labels);
        ParameterTypes::destroy(&raw mut (*this).parameter_types);
        OptionalStringBasicString::destroy(&raw mut (*this).arguments_variable);
        VectorIdentifier_2::destroy_3(&raw mut (*this).parameter_names);
    }
}

impl ConstructCopy<*const Signature, 0, (), (), (), (), (), (), (), (), (), (), 0> for Signature {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Signature::construct_copy(this, p1) }
}

impl ConstructCopy<*mut Signature, 0, (), (), (), (), (), (), (), (), (), (), 0> for Signature {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Signature::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Signature {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Signature::destroy(this) }
}

impl Signature {
    #[inline]
    pub unsafe fn construct_with_n(
        this: *mut Self,
        n: *mut VectorIdentifier_2,
        arguments_variable: *mut OptionalStringBasicString,
        p: *mut ParameterTypes,
        i: usize,
        r: *const Type,
        l: *mut VectorLabelDeclaration,
        transitioning: bool,
    ) {
        (*this).parameter_names = VectorIdentifier_2::new_move(n);

        OptionalStringBasicString::construct_copy(&raw mut (*this).arguments_variable, arguments_variable);

        (*this).parameter_types = ParameterTypes::new_move(p);

        (*this).implicit_count = i;
        (*this).return_type = r;
        (*this).labels = VectorLabelDeclaration::new_move(l);
        (*this).transitioning = transitioning;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).parameter_names = VectorIdentifier_2::new();
        (*this).arguments_variable = OptionalStringBasicString::new();
        (*this).parameter_types = ParameterTypes::new();
        (*this).implicit_count = 0;
        (*this).labels = VectorLabelDeclaration::new();
        (*this).transitioning = false;
    }

    #[inline]
    pub unsafe fn types(this: *const Self) -> *const VectorTypePtrAllocator { &raw const (*this).parameter_types.types }

    #[inline]
    pub unsafe fn explicit_count(this: *const Self) -> usize {
        VectorTypePtrAllocator::size(Self::types(this)).wrapping_sub((*this).implicit_count)
    }

    #[inline]
    pub unsafe fn get_explicit_types(ret: *mut VectorTypePtrAllocator, this: *const Self) {
        VectorTypePtrAllocator::construct_with_first_first_type(
            ret,
            VectorTypePtrAllocator::begin_const(&raw const (*this).parameter_types.types)
                .add((*this).implicit_count as isize),
            VectorTypePtrAllocator::end_const(&raw const (*this).parameter_types.types),
        );
    }
}

impl rt::Destroy for Signature {
    #[inline(always)]
    unsafe fn destroy(this: *mut Signature) { Signature::destroy(this) }
}

impl Type {
    /// This custom copy constructor doesn't copy aliases and id because they
    /// should be distinct for each type.
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut TypeBase) = TypeBase::new_copy(other as *const TypeBase);
        (*this).base.vptr = &raw const TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent = (*other).parent;
        SetStringString::construct(&raw mut (*this).aliases);
        (*this).id = TypeOracle::fresh_type_id();
        (*this).specialized_from = OptionalGenericType::new();
        (*this).constexpr_version = (*(other as *mut Self)).constexpr_version;
    }

    pub unsafe fn construct(
        this: *mut Self,
        kind: TypeBaseKind,
        parent: *const Self,
        specialized_from: *mut OptionalGenericType,
    ) {
        *(this as *mut TypeBase) = TypeBase::new(kind);

        (*this).base.vptr = &raw const TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent = parent;
        SetStringString::construct(&raw mut (*this).aliases);

        (*this).id = TypeOracle::fresh_type_id();
        OptionalGenericType::construct_copy(&raw mut (*this).specialized_from, specialized_from);
        (*this).constexpr_version = std::ptr::null::<Self>();
    }

    /// Default rendering for error messages etc.
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        if SetStringString::empty(&raw const (*(this as *mut Self)).aliases) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, OptionalGenericType);
                rt::ok!(Self::compute_name(
                    ret,
                    {
                        rt::ok!(((**(this as *const *const TypeVtable)).to_explicit_string)(t.p(), this));
                        t.live()
                    },
                    {
                        OptionalGenericType::construct_copy(t_2.p(), Self::get_specialized_from(this));
                        t_2.live()
                    }
                ));
            }
            return;
        }
        if SetStringString::size(&raw const (*(this as *mut Self)).aliases) == 1 {
            <basic_string<i8>>::construct_copy(
                ret,
                TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&SetStringString::begin(
                    &raw mut (*(this as *mut Self)).aliases,
                )),
            );
            return;
        }
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        let mut i: i32 = 0;
        {
            let mut begin: TreeConstIteratorStringBasicString =
                SetStringString::begin(&raw mut (*(this as *mut Self)).aliases);
            let end: TreeConstIteratorStringBasicString = SetStringString::end(&raw mut (*(this as *mut Self)).aliases);
            while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
                let alias: *const basic_string<i8> =
                    TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
                if i == 0 {
                    print_str(
                        print_string(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            alias,
                        ),
                        c" (aka. ".as_ptr(),
                    );
                } else if i == 1 {
                    print_string(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        alias,
                    );
                } else {
                    print_string(
                        print_str(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c", ".as_ptr(),
                        ),
                        alias,
                    );
                }
                i = i.wrapping_add(1);
                TreeConstIteratorStringBasicString::inc(&raw mut begin);
            }
        }
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c")".as_ptr(),
        );
        basic_stringstream::str(ret, result);
    }

    /// This name is not unique, but short and somewhat descriptive.
    /// Used for naming generated code.
    pub unsafe fn simple_name(ret: *mut basic_string<i8>, this: *const Self) {
        if SetStringString::empty(&raw const (*(this as *mut Self)).aliases) {
            rt::local!(result, basic_stringstream);
            basic_stringstream::construct(result);
            let _result = rt::guard(result);
            {
                rt::temp!(t, basic_string<i8>);
                print_string((result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                    rt::ok!(((**(this as *const *const TypeVtable)).simple_name_impl)(t.p(), this));
                    t.live()
                });
            }
            if OptionalGenericType::to_bool(Self::get_specialized_from(this)) {
                let range =
                    &raw const (*OptionalGenericType::arrow(Self::get_specialized_from(this))).specialized_types;
                for t in rt::values(
                    VectorTypePtrAllocator::begin_const(range).__i,
                    VectorTypePtrAllocator::end_const(range).__i,
                ) {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        print_string(
                            print_str(
                                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"_".as_ptr(),
                            ),
                            {
                                rt::ok!(Self::simple_name(t_2.p(), t));
                                t_2.live()
                            },
                        );
                    }
                }
            }
            basic_stringstream::str(ret, result);
            return;
        }
        <basic_string<i8>>::construct_copy(
            ret,
            TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&SetStringString::begin(
                &raw mut (*(this as *mut Self)).aliases,
            )),
        );
    }

    pub unsafe fn get_handle_type_name(
        ret: *mut basic_string<i8>,
        this: *const Self,
        kind: HandleKind,
        type_name: *const basic_string<i8>,
    ) {
        match kind {
            HandleKind::Indirect => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"Handle<".as_ptr(), type_name);
                        t.live()
                    },
                    c">".as_ptr(),
                );
            }
            HandleKind::Direct => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"DirectHandle<".as_ptr(), type_name);
                        t.live()
                    },
                    c">".as_ptr(),
                );
            }
        }
    }

    /// TODO(danno): handlified_cpp_type_name should be used universally in Torque
    /// where the C++ type of a Torque object is required.
    pub unsafe fn handlified_cpp_type_name(ret: *mut basic_string<i8>, this: *const Self, kind: HandleKind) {
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, TypeOracle::get_smi_type()) {
            <basic_string<i8>>::construct_with_s(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, TypeOracle::get_tagged_type()) {
            {
                rt::temp!(t, basic_string<i8>);
                Self::get_handle_type_name(ret, this, kind, {
                    ((**(this as *const *const TypeVtable)).get_constexpr_generated_type_name)(t.p(), this);
                    t.live()
                });
            }
        } else {
            ((**(this as *const *const TypeVtable)).get_constexpr_generated_type_name)(ret, this);
        }
    }

    pub unsafe fn tagglified_cpp_type_name(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_smi_type())) {
            <basic_string<i8>>::construct_with_s(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_tagged_type())) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str_move(t_2.p(), c"Tagged<".as_ptr(), {
                            rt::ok!(((**(this as *const *const TypeVtable)).get_constexpr_generated_type_name)(
                                t.p(),
                                this
                            ));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".as_ptr(),
                );
            }
        } else {
            rt::ok!(((**(this as *const *const TypeVtable)).get_constexpr_generated_type_name)(ret, this));
        }
    }

    pub unsafe fn is_subtype_of(this: *const Self, supertype: *const Self) -> bool {
        if TypeBase::is_top_type(supertype as *const TypeBase) {
            return true;
        }
        if Self::is_never(this) {
            return true;
        }
        let union_type: *const UnionType = UnionType::dynamic_cast(supertype as *const TypeBase);
        if !union_type.is_null() {
            return UnionType::is_supertype_of(union_type, this);
        }
        let mut subtype = this;
        while !subtype.is_null() {
            if subtype == supertype {
                return true;
            }
            subtype = Self::parent(subtype);
        }
        false
    }

    pub unsafe fn get_constexpr_generated_type_name(ret: *mut basic_string<i8>, this: *const Self) {
        let constexpr_version: *const Self = ((**(this as *const *const TypeVtable)).constexpr_version)(this);
        if constexpr_version.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, MessageBuilder);
                error_i8_6::<7, *mut basic_string<i8>, 38, basic_string<i8>>(
                    t_2.p(),
                    rt::literal(b"Type '\0"),
                    {
                        rt::ok!(Self::to_string(t.p(), this));
                        t.live()
                    },
                    rt::literal(b"' requires a constexpr representation\0"),
                );
                t_2.live();
            }
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        rt::ok!(Self::get_generated_type_name(ret, constexpr_version));
    }

    pub unsafe fn class_supertype(this: *const Self) -> optional<*const ClassType> {
        let mut t = this;
        while !t.is_null() {
            let class_type: *const ClassType = ClassType::dynamic_cast_2(t as *const TypeBase);
            if !class_type.is_null() {
                return optional::from_v(class_type);
            }
            t = Self::parent(t);
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }

    pub unsafe fn struct_supertype(this: *const Self) -> optional<*const StructType> {
        let mut t = this;
        while !t.is_null() {
            let struct_type: *const StructType = StructType::dynamic_cast_2(t as *const TypeBase);
            if !struct_type.is_null() {
                return optional::from_v(struct_type);
            }
            t = Self::parent(t);
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }

    pub unsafe fn aggregate_supertype(this: *const Self) -> optional<*const AggregateType> {
        let mut t = this;
        while !t.is_null() {
            let aggregate_type: *const AggregateType = AggregateType::dynamic_cast(t as *const TypeBase);
            if !aggregate_type.is_null() {
                return optional::from_v(aggregate_type);
            }
            t = Self::parent(t);
        }
        optional::from_nullopt_t_nullopt_t_2(NULLOPT)
    }

    pub unsafe fn common_supertype(a: *const Self, b: *const Self) -> *const Self {
        let mut diff: i32 = Self::depth(a).wrapping_sub(Self::depth(b));
        let mut a_supertype = a;
        let mut b_supertype = b;
        while diff > 0 {
            a_supertype = Self::parent(a_supertype);
            diff -= 1;
        }
        while diff < 0 {
            b_supertype = Self::parent(b_supertype);
            diff += 1;
        }
        while !a_supertype.is_null() && !b_supertype.is_null() {
            if a_supertype == b_supertype {
                return a_supertype;
            }
            a_supertype = Self::parent(a_supertype);
            b_supertype = Self::parent(b_supertype);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            {
                report_error::<*mut basic_string<i8>, basic_string<i8>>({
                    add_move_str(
                        t_6.p(),
                        {
                            add_move_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_str_move(t_4.p(), c"types ".as_ptr(), {
                                                rt::ok!(Self::to_string(t.p(), a));
                                                t.live()
                                            });
                                            t_4.live()
                                        },
                                        c" and ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    rt::ok!(Self::to_string(t_5.p(), b));
                                    t_5.live()
                                },
                            );
                            t_2.live()
                        },
                        c" have no common supertype".as_ptr(),
                    );
                    t_6.live()
                });
                return rt::nothing();
            }
        }
    }

    pub unsafe fn depth(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let mut current = (*this).parent;
        while !current.is_null() {
            result = result.wrapping_add(1);
            current = (*current).parent;
        }
        result
    }

    pub unsafe fn is_abstract_name(this: *const Self, name: *const basic_string<i8>) -> bool {
        if !TypeBase::is_abstract_type(this as *const TypeBase) {
            return false;
        }
        string::eq(AbstractType::name(AbstractType::cast(this as *const TypeBase)), name)
    }

    pub unsafe fn get_generated_type_name(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(((**(this as *const *const TypeVtable)).get_generated_type_name_impl)(ret, this));
        let _result = rt::guard(ret);
        if <basic_string<i8>>::empty(ret) || eq_str(ret, c"TNode<>".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error_i8_5::<38, *mut basic_string<i8>, 41, basic_string<i8>>(
                        rt::literal(b"Generated type is required for type '\0"),
                        {
                            rt::ok!(Self::to_string(t.p(), this));
                            t.live()
                        },
                        rt::literal(b"'. Use 'generates' clause in definition.\0"),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn get_generated_t_node_type_name(ret: *mut basic_string<i8>, this: *const Self) {
        rt::ok!(((**(this as *const *const TypeVtable)).get_generated_t_node_type_name_impl)(ret, this));
        let _result = rt::guard(ret);
        if <basic_string<i8>>::empty(ret) || ((**(this as *const *const TypeVtable)).is_constexpr)(this) {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error_i8_5::<44, *mut basic_string<i8>, 41, basic_string<i8>>(
                        rt::literal(b"Generated TNode type is required for type '\0"),
                        {
                            rt::ok!(Self::to_string(t.p(), this));
                            t.live()
                        },
                        rt::literal(b"'. Use 'generates' clause in definition.\0"),
                    );
                    return rt::nothing();
                }
            }
        }
        core::mem::forget(_result);
    }
}

impl AbstractType {
    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        // A special case that is not very well represented by the "generates"
        // syntax in the .tq files: Lazy<T> represents a std::function that
        // produces a TNode of the wrapped type.
        let mut type_wrapped_in_lazy: optional<*const Type> =
            Type::match_unary_generic(this as *const Type, rt::ok!(TypeOracle::get_lazy_generic()));
        if type_wrapped_in_lazy.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str_move(t_2.p(), c"std::function<".as_ptr(), {
                            rt::ok!(Type::get_generated_type_name(
                                t.p(),
                                *optional::<*const Type>::deref_mut(&raw mut type_wrapped_in_lazy)
                            ));
                            t.live()
                        });
                        t_2.live()
                    },
                    c"()>".as_ptr(),
                );
            }
            return;
        }
        if <basic_string<i8>>::empty(&raw const (*this).generated_type) {
            rt::ok!(Type::get_generated_type_name(ret, Type::parent(this as *const Type)));
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            if Self::is_constexpr(this) {
                <basic_string<i8>>::construct_copy(ret, &raw const (*this).generated_type);
            } else {
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"TNode<".as_ptr(), &raw const (*this).generated_type);
                        t.live()
                    },
                    c">".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        if <basic_string<i8>>::empty(&raw const (*this).generated_type) {
            rt::ok!(Type::get_generated_t_node_type_name(ret, Type::parent(this as *const Type)));
            return;
        }
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).generated_type);
    }

    pub unsafe fn get_type_checkers(ret: *mut VectorTypeChecker, this: *const Self) {
        if Self::use_parent_type_checker(this) {
            let object = Type::parent(this as *const Type);
            ((**(object as *const *const TypeVtable)).get_type_checkers)(ret, object);
            return;
        }
        rt::local!(type_name, basic_string<i8>);
        <basic_string<i8>>::construct_copy(type_name, Self::name(this));
        let _type_name = rt::guard(type_name);
        let mut strong_type: optional<*const Type> =
            Type::match_unary_generic(this as *const Type, TypeOracle::get_weak_generic());
        if strong_type.to_bool() {
            let mut strong_runtime_types = rt::room!(VectorTypeChecker);
            let object = *optional::<*const Type>::deref_mut(&raw mut strong_type);
            ((**(object as *const *const TypeVtable)).get_type_checkers)(&raw mut strong_runtime_types, object);
            let _strong_runtime_types = rt::guard(&raw mut strong_runtime_types);
            *ret = VectorTypeChecker::new();
            let _result = rt::guard(ret);
            for type_ in rt::each(
                VectorTypeChecker::begin(&raw mut strong_runtime_types).__i,
                VectorTypeChecker::end(&raw mut strong_runtime_types).__i,
            ) {
                // Generic parameter in Weak<T> should have already been checked to
                // extend HeapObject, so it couldn't itself be another weak type.
                {
                    rt::temp!(t, TypeChecker);
                    VectorTypeChecker::push_back_move_move_10(ret, {
                        {
                            let v = t.p();
                            <basic_string<i8>>::construct_copy(&raw mut (*v).type_, type_name);

                            <basic_string<i8>>::construct_copy(&raw mut (*v).weak_ref_to, &raw const (*type_).type_);
                        }
                        t.live()
                    });
                }
            }
            core::mem::forget(_result);
            return;
        }
        {
            rt::temp!(t, [TypeChecker; 1]);
            VectorTypeChecker::construct_from_initializer_list_initializer_list_5(
                ret,
                initializer_list::<TypeChecker> {
                    __begin: {
                        let a = t.p() as *mut TypeChecker;
                        {
                            <basic_string<i8>>::construct_copy(&raw mut (*a).type_, type_name);

                            <basic_string<i8>>::construct_with_s(
                                &raw mut (*a).weak_ref_to,
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t.live()
                    } as *const TypeChecker,
                    __size: 1,
                },
            );
        }
    }
}

impl BuiltinPointerType {
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"builtin (".as_ptr(),
        );
        rt::ok!(print_comma_separated_list_type(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            &raw const (*this).parameter_types
        ));
        rt::ok!(print_type(
            print_str(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c") => ".as_ptr()
            ),
            (*this).return_type
        ));
        basic_stringstream::str(ret, result);
    }

    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"BuiltinPointer".as_ptr(),
        );
        {
            for t in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*this).parameter_types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*this).parameter_types).__i,
            ) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    print_string(
                        print_str(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"_".as_ptr(),
                        ),
                        {
                            rt::ok!(Type::simple_name(t_2.p(), t));
                            t_2.live()
                        },
                    );
                }
            }
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            print_string(
                print_str(
                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"_".as_ptr(),
                ),
                {
                    rt::ok!(Type::simple_name(t_2.p(), (*this).return_type));
                    t_2.live()
                },
            );
        }
        basic_stringstream::str(ret, result);
    }
}

impl UnionType {
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"(".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
            let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
            while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
                let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
                if !first {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c" | ".as_ptr(),
                    );
                }
                first = false;
                rt::ok!(print_type(
                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    t
                ));
                TreeConstIteratorType::inc(&raw mut begin);
            }
        }
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c")".as_ptr(),
        );
        basic_stringstream::str(ret, result);
    }

    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        let mut first = true;
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if !first {
                print_str(
                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"_OR_".as_ptr(),
                );
            }
            first = false;
            {
                rt::temp!(t_2, basic_string<i8>);
                print_string((result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                    rt::ok!(Type::simple_name(t_2.p(), t));
                    t_2.live()
                });
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        basic_stringstream::str(ret, result);
    }

    pub unsafe fn insert_generated_t_node_type_name(names: *mut SetStringString, t: *const Type) {
        if TypeBase::is_union_type(t as *const TypeBase) {
            let range = &raw const (*(t as *const Self)).types;
            let mut begin: TreeConstIteratorType = SetType::begin_const(range);
            let end: TreeConstIteratorType = SetType::end_const(range);
            while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
                let u = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    SetStringString::insert_move_string(names, {
                        rt::ok!(Type::get_generated_t_node_type_name(t_2.p(), u));
                        t_2.live()
                    });
                }
                TreeConstIteratorType::inc(&raw mut begin);
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                SetStringString::insert_move_string(names, {
                    rt::ok!(Type::get_generated_t_node_type_name(t_2.p(), t));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        // For non-tagged unions, use the parent get_generated_t_node_type_name.
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if !((**(t as *const *const TypeVtable)).is_subtype_of)(t, rt::ok!(TypeOracle::get_tagged_type())) {
                rt::ok!(Type::get_generated_t_node_type_name(ret, Type::parent(this as *const Type)));
                return;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        rt::local!(simple_name, basic_string<i8>);
        rt::ok!(Type::simple_name(simple_name, this as *const Type));
        let _simple_name = rt::guard(simple_name);
        if eq_str(simple_name, c"Object".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"Number".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"Numeric".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"JSAny".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"JSPrimitive".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        rt::local!(names, SetStringString);
        SetStringString::construct(names);
        let _names = rt::guard(names);
        let mut begin_2: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end_2: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin_2, end_2) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin_2);
            rt::ok!(Self::insert_generated_t_node_type_name(names, t));
            TreeConstIteratorType::inc(&raw mut begin_2);
        }
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"Union<".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin_3: TreeConstIteratorStringBasicString = SetStringString::begin(names);
            let end_3: TreeConstIteratorStringBasicString = SetStringString::end(names);
            while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin_3, end_3) {
                let name: *const basic_string<i8> =
                    TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin_3);
                if !first {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", ".as_ptr(),
                    );
                }
                first = false;
                print_string(
                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    name,
                );
                TreeConstIteratorStringBasicString::inc(&raw mut begin_3);
            }
        }
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c">".as_ptr(),
        );
        basic_stringstream::str(ret, result);
    }

    pub unsafe fn get_runtime_type(ret: *mut basic_string<i8>, this: *const Self) {
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if !((**(t as *const *const TypeVtable)).is_subtype_of)(t, rt::ok!(TypeOracle::get_tagged_type())) {
                let object = Type::parent(this as *const Type);
                rt::ok!(((**(object as *const *const TypeVtable)).get_runtime_type)(ret, object));
                return;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str_move(t_2.p(), c"Tagged<".as_ptr(), {
                        rt::ok!(Self::get_constexpr_generated_type_name(t.p(), this));
                        t.live()
                    });
                    t_2.live()
                },
                c">".as_ptr(),
            );
        }
    }

    pub unsafe fn insert_constexpr_generated_type_name(names: *mut SetStringString, t: *const Type) {
        if TypeBase::is_union_type(t as *const TypeBase) {
            let range = &raw const (*(t as *const Self)).types;
            let mut begin: TreeConstIteratorType = SetType::begin_const(range);
            let end: TreeConstIteratorType = SetType::end_const(range);
            while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
                let u = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
                {
                    rt::temp!(t_2, basic_string<i8>);
                    SetStringString::insert_move_string(names, {
                        rt::ok!(((**(u as *const *const TypeVtable)).get_constexpr_generated_type_name)(t_2.p(), u));
                        t_2.live()
                    });
                }
                TreeConstIteratorType::inc(&raw mut begin);
            }
        } else {
            {
                rt::temp!(t_2, basic_string<i8>);
                SetStringString::insert_move_string(names, {
                    rt::ok!(((**(t as *const *const TypeVtable)).get_constexpr_generated_type_name)(t_2.p(), t));
                    t_2.live()
                });
            }
        }
    }

    pub unsafe fn get_constexpr_generated_type_name(ret: *mut basic_string<i8>, this: *const Self) {
        // For non-tagged unions, use the superclass get_constexpr_generated_type_name.
        let mut begin: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if !((**(t as *const *const TypeVtable)).is_subtype_of)(t, rt::ok!(TypeOracle::get_tagged_type())) {
                rt::ok!(Type::get_constexpr_generated_type_name(ret, this as *const Type));
                return;
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        // Allow some aliased simple names to be used as-is.
        rt::local!(simple_name, basic_string<i8>);
        rt::ok!(Type::simple_name(simple_name, this as *const Type));
        let _simple_name = rt::guard(simple_name);
        if eq_str(simple_name, c"Object".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"Number".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"Numeric".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"JSAny".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        if eq_str(simple_name, c"JSPrimitive".as_ptr()) {
            <basic_string<i8>>::construct_move(ret, simple_name);
            return;
        }
        // Deduplicate generated typenames and flatten unions.
        rt::local!(names, SetStringString);
        SetStringString::construct(names);
        let _names = rt::guard(names);
        let mut begin_2: TreeConstIteratorType = SetType::begin_const(&raw const (*this).types);
        let end_2: TreeConstIteratorType = SetType::end_const(&raw const (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin_2, end_2) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin_2);
            rt::ok!(Self::insert_constexpr_generated_type_name(names, t));
            TreeConstIteratorType::inc(&raw mut begin_2);
        }
        rt::local!(result, basic_stringstream);
        basic_stringstream::construct(result);
        let _result = rt::guard(result);
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"Union<".as_ptr(),
        );
        let mut first = true;
        {
            let mut begin_3: TreeConstIteratorStringBasicString = SetStringString::begin(names);
            let end_3: TreeConstIteratorStringBasicString = SetStringString::end(names);
            while ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin_3, end_3) {
                let name: *const basic_string<i8> =
                    TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin_3);
                if !first {
                    print_str(
                        (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", ".as_ptr(),
                    );
                }
                first = false;
                print_string(
                    (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    name,
                );
                TreeConstIteratorStringBasicString::inc(&raw mut begin_3);
            }
        }
        print_str(
            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c">".as_ptr(),
        );
        basic_stringstream::str(ret, result);
    }

    pub unsafe fn get_debug_type(ret: *mut basic_string<i8>, this: *const Self) {
        let object = Type::parent(this as *const Type);
        rt::ok!(((**(object as *const *const TypeVtable)).get_debug_type)(ret, object));
    }

    pub unsafe fn recompute_parent(this: *mut Self) {
        let mut parent: *const Type = std::ptr::null::<Type>();
        let mut begin: TreeConstIteratorType = SetType::begin(&raw mut (*this).types);
        let end: TreeConstIteratorType = SetType::end(&raw mut (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(begin, end) {
            let t = *TreeConstIteratorType::deref::<*const Type>(&raw const begin);
            if parent.is_null() {
                parent = t;
            } else {
                parent = rt::ok!(Type::common_supertype(parent, t));
            }
            TreeConstIteratorType::inc(&raw mut begin);
        }
        Type::set_parent(this as *mut Type, parent);
    }

    pub unsafe fn subtract(this: *mut Self, t: *const Type) {
        let mut it: TreeConstIteratorType = SetType::begin(&raw mut (*this).types);
        while ne_tree_const_iterator::<*const Type, __tree_node<*const Type, *const Type>>(
            it,
            SetType::end(&raw mut (*this).types),
        ) {
            let object = *TreeConstIteratorType::deref::<*const Type>(&raw const it);
            if ((**(object as *const *const TypeVtable)).is_subtype_of)(object, t) {
                it = SetType::erase_type(&raw mut (*this).types, it);
            } else {
                TreeConstIteratorType::inc(&raw mut it);
            }
        }
        if SetType::empty(&raw const (*this).types) {
            SetType::insert_move_ptr_move(&raw mut (*this).types, &mut rt::ok!(TypeOracle::get_never_type()));
        }
        rt::ok!(Self::recompute_parent(this));
    }
}

pub unsafe fn subtract_type(a: *const Type, b: *const Type) -> *const Type {
    let mut result = rt::room!(UnionType);
    UnionType::from_type(&raw mut result, a);
    let _result = rt::guard(&raw mut result);
    rt::ok!(UnionType::subtract(&raw mut result, b));
    {
        rt::temp!(t, UnionType);
        TypeOracle::get_union_type({
            UnionType::construct_copy(t.p(), &raw const result);
            t.live()
        })
    }
}

impl BitFieldStructType {
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        add_str(ret, c"bitfield struct ".as_ptr(), Self::name(this));
    }

    pub unsafe fn lookup_field(this: *const Self, name: *const basic_string<i8>) -> *const BitField {
        for field in rt::each(
            VectorBitField::begin_const(&raw const (*this).fields).__i,
            VectorBitField::end_const(&raw const (*this).fields).__i,
        ) {
            if string::eq(&raw const (*field).name_and_type.name, name) {
                return field;
            }
        }
        {
            report_error_i8_4::<24, *const basic_string<i8>, *const basic_string<i8>>(
                rt::literal(b"Couldn't find bitfield \0"),
                name,
            );
            return rt::nothing();
        }
    }
}

impl AggregateType {
    pub unsafe fn check_for_duplicate_fields(this: *const Self) {
        // Check the aggregate hierarchy and currently defined class for duplicate
        // field declarations.
        rt::local!(hierarchy, VectorAggregateTypePtrAllocator);
        rt::ok!(Self::get_hierarchy(hierarchy, this));
        let _hierarchy = rt::guard(hierarchy);
        rt::local!(field_names, MapAggregateType);
        MapAggregateType::construct(field_names);
        let _field_names = rt::guard(field_names);
        for aggregate_type in rt::values(
            VectorAggregateTypePtrAllocator::begin(hierarchy).__i,
            VectorAggregateTypePtrAllocator::end(hierarchy).__i,
        ) {
            let range: *const VectorField = rt::ok!(Self::fields(aggregate_type));
            for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                let field_name = &raw const (*field).name_and_type.name;
                let i: __map_iterator<TreeIteratorAggregateType> =
                    MapAggregateType::find_string(field_names, field_name);
                if ne::<
                    basic_string<i8>,
                    *const Self,
                    __tree_node<ValueTypeAggregateType, PairStringBasicStringConstAggregateType>,
                >(i, MapAggregateType::end(field_names))
                {
                    rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
                        current_source_position,
                        &raw const (*field).pos,
                    );
                    let _current_source_position = rt::guard(current_source_position);
                    rt::local!(aggregate_type_name, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        aggregate_type_name,
                        if TypeBase::is_class_type(aggregate_type as *const TypeBase) {
                            c"class".as_ptr()
                        } else {
                            c"struct".as_ptr()
                        },
                        rt::zeroed!(allocator<i8>),
                    );
                    let _aggregate_type_name = rt::guard(aggregate_type_name);
                    if (*__map_iterator::<TreeIteratorAggregateType>::arrow(&raw const i)).second == this {
                        {
                            report_error_3::<
                                *mut basic_string<i8>,
                                *const [i8; 3],
                                basic_string<i8>,
                                [i8; 35],
                                *const basic_string<i8>,
                                *const [i8; 17],
                                *const [i8; 17],
                            >(
                                aggregate_type_name,
                                rt::literal(b" '\0"),
                                Self::name(this),
                                rt::literal(b"' declares a field with the name '\0"),
                                field_name,
                                rt::literal(b"' more than once\0"),
                            );
                            return rt::nothing();
                        };
                    } else {
                        {
                            report_error_2::<
                                *mut basic_string<i8>,
                                *const [i8; 3],
                                basic_string<i8>,
                                [i8; 35],
                                basic_string<i8>,
                                [i8; 45],
                                basic_string<i8>,
                                *const [i8; 2],
                            >(
                                aggregate_type_name,
                                rt::literal(b" '\0"),
                                Self::name(this),
                                rt::literal(b"' declares a field with the name '\0"),
                                field_name,
                                rt::literal(b"' that masks an inherited field from class '\0"),
                                Self::name((*__map_iterator::<TreeIteratorAggregateType>::arrow(&raw const i)).second),
                                rt::literal(b"'\0"),
                            );
                            return rt::nothing();
                        };
                    }
                }
                *MapAggregateType::index_string(field_names, field_name) = aggregate_type;
            }
        }
    }

    pub unsafe fn get_hierarchy(ret: *mut VectorAggregateTypePtrAllocator, this: *const Self) {
        if !(*(this as *mut Self)).is_finalized {
            rt::ok!(((**(this as *const *const AggregateTypeVtable)).finalize)(this));
        }
        *ret = VectorAggregateTypePtrAllocator::new();
        let _hierarchy = rt::guard(ret);
        let mut current_container_type = this;
        while !current_container_type.is_null() {
            VectorAggregateTypePtrAllocator::push_back_4(ret, current_container_type);
            current_container_type = if TypeBase::is_class_type(current_container_type as *const TypeBase) {
                ClassType::get_super_class(ClassType::cast(current_container_type as *const TypeBase))
            } else {
                std::ptr::null::<ClassType>()
            } as *const Self;
        }
        reverse_ptr___wrap_iter::<*const Self>(
            VectorAggregateTypePtrAllocator::begin(ret),
            VectorAggregateTypePtrAllocator::end(ret),
        );
        core::mem::forget(_hierarchy);
    }

    pub unsafe fn has_field(this: *const Self, name: *const basic_string<i8>) -> bool {
        if !(*(this as *mut Self)).is_finalized {
            rt::ok!(((**(this as *const *const AggregateTypeVtable)).finalize)(this));
        }
        for field in rt::each(
            VectorField::begin_const(&raw const (*this).fields).__i,
            VectorField::end_const(&raw const (*this).fields).__i,
        ) {
            if string::eq(&raw const (*field).name_and_type.name, name) {
                return true;
            }
        }
        if !Type::parent(this as *const Type).is_null() {
            let parent_class: *const ClassType =
                ClassType::dynamic_cast_2(Type::parent(this as *const Type) as *const TypeBase);
            if !parent_class.is_null() {
                return rt::ok!(Self::has_field(parent_class as *const Self, name));
            }
        }
        false
    }

    /// Use this lookup if you do not want to trigger finalization on this type.
    pub unsafe fn lookup_field_internal(this: *const Self, name: *const basic_string<i8>) -> *const Field {
        for field in rt::each(
            VectorField::begin_const(&raw const (*this).fields).__i,
            VectorField::end_const(&raw const (*this).fields).__i,
        ) {
            if string::eq(&raw const (*field).name_and_type.name, name) {
                return field;
            }
        }
        if !Type::parent(this as *const Type).is_null() {
            let parent_class: *const ClassType =
                ClassType::dynamic_cast_2(Type::parent(this as *const Type) as *const TypeBase);
            if !parent_class.is_null() {
                return rt::ok!(Self::lookup_field(parent_class as *const Self, name));
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            {
                report_error_4::<10, *const basic_string<i8>, 11, *mut basic_string<i8>, basic_string<i8>>(
                    rt::literal(b"no field \0"),
                    name,
                    rt::literal(b" found in \0"),
                    {
                        rt::ok!(Type::to_string(t.p(), this as *const Type));
                        t.live()
                    },
                );
                return rt::nothing();
            }
        }
    }

    pub unsafe fn lookup_field(this: *const Self, name: *const basic_string<i8>) -> *const Field {
        if !(*(this as *mut Self)).is_finalized {
            rt::ok!(((**(this as *const *const AggregateTypeVtable)).finalize)(this));
        }
        rt::ok!(Self::lookup_field_internal(this, name))
    }
}

impl StructType {
    pub unsafe fn construct(
        this: *mut Self,
        nspace: *mut Namespace,
        decl: *const StructDeclaration,
        specialized_from: *mut OptionalGenericType,
    ) {
        {
            rt::temp!(t, OptionalGenericType);
            AggregateType::construct(
                this as *mut AggregateType,
                TypeBaseKind::StructType,
                std::ptr::null::<Type>(),
                nspace,
                &raw const (*(*decl).base.name).value,
                {
                    OptionalGenericType::construct_copy(t.p(), specialized_from);
                    t.live()
                },
            );
        }
        let _part = rt::part(this as *mut AggregateType);
        *(this as *mut *const rt::Table) = &raw const STRUCT_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).decl = decl;
        <basic_string<i8>>::construct(&raw mut (*this).generated_type_name);
        let _part_2 = rt::part(&raw mut (*this).generated_type_name);
        if bitand_4::<StructFlag, i32>((*decl).flags, StructFlag::Export).to_i32() != 0 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut (*this).generated_type_name, {
                    add_str(t.p(), c"TorqueStruct".as_ptr(), AggregateType::name(this as *const AggregateType));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut (*this).generated_type_name, {
                    GlobalContext::make_unique_name(t_3.p(), {
                        add_str_move(t_2.p(), c"TorqueStruct".as_ptr(), {
                            rt::ok!(Type::simple_name(t.p(), this as *const Type));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                });
            }
        }
    }

    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).generated_type_name);
    }

    /// Returns the sum of the size of all members.
    pub unsafe fn packed_size(this: *const Self) -> usize {
        let mut result: usize = 0;
        let range: *const VectorField = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            {
                rt::temp!(t, TupleStringBasicStringUsize);
                result = result.wrapping_add(*get_move::<usize, basic_string<i8>>({
                    rt::ok!(Field::get_field_size_information(t.p(), field));
                    t.live()
                }));
            }
        }
        result
    }

    /// Classifies a struct as containing tagged data, untagged data, or both.
    pub unsafe fn classify_contents(this: *const Self) -> Flags<ClassificationFlag, i32> {
        let mut result: Flags<ClassificationFlag, i32> =
            <Flags<ClassificationFlag, i32>>::from_flag_classification_flag(ClassificationFlag::Empty);
        let range: *const VectorField = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for struct_field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            let field_type = (*struct_field).name_and_type.type_;
            if ((**(field_type as *const *const TypeVtable)).is_subtype_of)(
                field_type,
                rt::ok!(TypeOracle::get_strong_tagged_type()),
            ) {
                <Flags<ClassificationFlag, i32>>::bitor_assign(&raw mut result, ClassificationFlag::StrongTagged);
            } else if ((**(field_type as *const *const TypeVtable)).is_subtype_of)(
                field_type,
                rt::ok!(TypeOracle::get_tagged_type()),
            ) {
                <Flags<ClassificationFlag, i32>>::bitor_assign(&raw mut result, ClassificationFlag::WeakTagged);
            } else {
                let mut field_as_struct: optional<*const Self> = Type::struct_supertype(field_type);
                if field_as_struct.to_bool() {
                    <Flags<ClassificationFlag, i32>>::bitor_assign_4(
                        &raw mut result,
                        rt::ok!(Self::classify_contents(*optional::<*const Self>::deref_mut(&raw mut field_as_struct))),
                    );
                } else {
                    <Flags<ClassificationFlag, i32>>::bitor_assign(&raw mut result, ClassificationFlag::Untagged);
                }
            }
        }
        result
    }
}

impl Type {
    pub unsafe fn compute_name(
        ret: *mut basic_string<i8>,
        basename: *const basic_string<i8>,
        specialized_from: *mut OptionalGenericType,
    ) {
        if !OptionalGenericType::to_bool(specialized_from) {
            <basic_string<i8>>::construct_copy(ret, basename);
            return;
        }
        if (*OptionalGenericType::arrow_mut_2(specialized_from)).generic
            == rt::ok!(TypeOracle::get_const_reference_generic())
        {
            rt::ok!(to_string_type::<8>(
                ret,
                rt::literal(b"const &\0"),
                *VectorTypePtrAllocator::index(
                    &raw mut (*OptionalGenericType::arrow_mut_2(specialized_from)).specialized_types,
                    0
                )
            ));
            return;
        }
        if (*OptionalGenericType::arrow_mut_2(specialized_from)).generic
            == rt::ok!(TypeOracle::get_mutable_reference_generic())
        {
            rt::ok!(to_string_type::<2>(
                ret,
                rt::literal(b"&\0"),
                *VectorTypePtrAllocator::index(
                    &raw mut (*OptionalGenericType::arrow_mut_2(specialized_from)).specialized_types,
                    0
                )
            ));
            return;
        }
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        print_str(
            print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, basename),
            c"<".as_ptr(),
        );
        let mut first = true;
        {
            let range = &raw mut (*OptionalGenericType::arrow_mut_2(specialized_from)).specialized_types;
            for t in rt::values(VectorTypePtrAllocator::begin(range).__i, VectorTypePtrAllocator::end(range).__i) {
                if !first {
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", ".as_ptr(),
                    );
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                        rt::ok!(Self::to_string(t_2.p(), t));
                        t_2.live()
                    });
                }
                first = false;
            }
        }
        print_str((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c">".as_ptr());
        basic_stringstream::str(ret, s);
    }
}

impl StructType {
    pub unsafe fn simple_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*(*(*this).decl).base.name).value);
    }
}

impl Type {
    pub unsafe fn match_unary_generic(type_: *const Self, generic: *mut GenericType) -> optional<*const Self> {
        if !OptionalGenericType::to_bool(Self::get_specialized_from(type_)) {
            return optional::from_nullopt_t_nullopt_t_2(NULLOPT);
        }
        let key: *const SpecializationKey<GenericType> =
            OptionalGenericType::value_generic_type(Self::get_specialized_from(type_));
        if (*key).generic != generic || VectorTypePtrAllocator::size(&raw const (*key).specialized_types) != 1 {
            return optional::from_nullopt_t_nullopt_t_2(NULLOPT);
        }
        optional::from_v_2(*VectorTypePtrAllocator::index_const(&raw const (*key).specialized_types, 0))
    }
}

impl AggregateType {
    pub unsafe fn methods(ret: *mut VectorMethod, this: *const Self, name: *const basic_string<i8>) {
        if !(*(this as *mut Self)).is_finalized {
            rt::ok!(((**(this as *const *const AggregateTypeVtable)).finalize)(this));
        }
        rt::scoped!(VectorMethod, result = VectorMethod::new());
        {
            rt::temp!(t, MethodsClosure);
            copy_if_method(
                VectorMethod::begin_const(&raw const (*this).methods),
                VectorMethod::end_const(&raw const (*this).methods),
                back_inserter::<VectorMethod>(&raw mut result),
                {
                    let v = t.p();
                    <basic_string<i8>>::construct_copy(&raw mut (*v).name, name);
                    t.live()
                },
            );
        }
        if VectorMethod::empty(&raw const result) && !Type::parent(this as *const Type).is_null() {
            let mut aggregate_parent: optional<*const Self> =
                Type::aggregate_supertype(Type::parent(this as *const Type));
            if aggregate_parent.to_bool() {
                rt::ok!(Self::methods(ret, *optional::<*const Self>::deref_mut(&raw mut aggregate_parent), name));
                return;
            }
        }
        *ret = VectorMethod::new_move(&raw mut result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodsClosure {
    pub name: basic_string<i8>,
}

impl MethodsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, macro_: *mut Macro) -> bool {
        string::eq(Callable::readable_name(macro_ as *const Callable), &raw const (*this).name)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).name); }
}

impl rt::Destroy for MethodsClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MethodsClosure) { MethodsClosure::destroy(this) }
}

impl StructType {
    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        add_str(ret, c"struct ".as_ptr(), AggregateType::name(this as *const AggregateType));
    }

    pub unsafe fn finalize(this: *const Self) {
        if (*(&raw const (*this).base as *mut AggregateType)).is_finalized {
            return;
        }
        {
            rt::local!(scope_activator, ContextualVariableScope<CurrentScope, *mut Scope>);
            ContextualVariableScope::<CurrentScope, *mut Scope>::construct_5::<Namespace>(
                scope_activator,
                AggregateType::nspace(this as *const AggregateType),
            );
            let _scope_activator = rt::guard(scope_activator);
            rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
                position_activator,
                &raw const (*((*this).decl as *const AstNode)).pos,
            );
            let _position_activator = rt::guard(position_activator);
            rt::ok!(TypeVisitor::visit_struct_methods(this as *mut Self, (*this).decl));
        }
        (*(&raw const (*this).base as *mut AggregateType)).is_finalized = true;
        rt::ok!(AggregateType::check_for_duplicate_fields(this as *const AggregateType));
    }
}

impl ClassType {
    pub unsafe fn construct(
        this: *mut Self,
        parent: *const Type,
        nspace: *mut Namespace,
        name: *const basic_string<i8>,
        flags: Flags<ClassFlag, i32>,
        generates: *const basic_string<i8>,
        decl: *const ClassDeclaration,
        alias: *const TypeAlias,
    ) {
        AggregateType::construct(
            this as *mut AggregateType,
            TypeBaseKind::ClassType,
            parent,
            nspace,
            name,
            &mut rt::scoped(OptionalGenericType::from_nullopt_t(NULLOPT)).0,
        );

        *(this as *mut *const rt::Table) = &raw const CLASS_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).size = ResidueClass::unknown();
        (*this).flags = flags;
        <basic_string<i8>>::construct_copy(&raw mut (*this).generates, generates);

        (*this).decl = decl;
        (*this).alias = alias;
        (*this).own_instance_type = optional::<i32>::new_2();
        (*this).instance_type_range = OptionalI32Pair::new();
    }

    pub unsafe fn get_generated_t_node_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).generates);
    }

    pub unsafe fn get_generated_type_name_impl(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            if Type::is_constexpr(this as *const Type) {
                rt::ok!(Type::get_generated_t_node_type_name(ret, this as *const Type));
            } else {
                add_move_str(
                    ret,
                    {
                        add_str_move(t_2.p(), c"TNode<".as_ptr(), {
                            rt::ok!(Type::get_generated_t_node_type_name(t.p(), this as *const Type));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn to_explicit_string(ret: *mut basic_string<i8>, this: *const Self) {
        add_str(ret, c"class ".as_ptr(), AggregateType::name(this as *const AggregateType));
    }

    pub unsafe fn allow_instantiation(this: *const Self) -> bool {
        (!Self::is_extern(this) || Namespace::is_default_namespace(AggregateType::nspace(this as *const AggregateType)))
            && !Self::is_abstract(this)
    }

    pub unsafe fn finalize(this: *const Self) {
        if (*(&raw const (*this).base as *mut AggregateType)).is_finalized {
            return;
        }
        rt::local!(scope_activator, ContextualVariableScope<CurrentScope, *mut Scope>);
        ContextualVariableScope::<CurrentScope, *mut Scope>::construct_6(
            scope_activator,
            Declarable::parent_scope((*this).alias as *const Declarable),
        );
        let _scope_activator = rt::guard(scope_activator);
        rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
            position_activator,
            &raw const (*((*this).decl as *const AstNode)).pos,
        );
        let _position_activator = rt::guard(position_activator);
        rt::ok!(TypeVisitor::visit_class_fields_and_methods(this as *mut Self, (*this).decl));
        (*(&raw const (*this).base as *mut AggregateType)).is_finalized = true;
        rt::ok!(AggregateType::check_for_duplicate_fields(this as *const AggregateType));
    }

    pub unsafe fn compute_all_fields(ret: *mut VectorField, this: *const Self) {
        *ret = VectorField::new();
        let _all_fields = rt::guard(ret);
        let super_class: *const Self = Self::get_super_class(this);
        if !super_class.is_null() {
            {
                rt::temp!(t, VectorField);
                VectorField::assign_move_vector_move_2(ret, {
                    rt::ok!(Self::compute_all_fields(t.p(), super_class));
                    t.live()
                });
            }
        }
        let fields: *const VectorField = rt::ok!(AggregateType::fields(this as *const AggregateType));
        VectorField::insert_with_last_field(
            ret,
            __wrap_iter::<*const Field>::from_ptr(VectorField::end(ret)),
            VectorField::begin_const(fields),
            VectorField::end_const(fields),
        );
        core::mem::forget(_all_fields);
    }

    pub unsafe fn compute_header_fields(ret: *mut VectorField, this: *const Self) {
        *ret = VectorField::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range, VectorField);
            Self::compute_all_fields(range, this);
            let _range = rt::guard(range);
            for field in rt::each(VectorField::begin(range).__i, VectorField::end(range).__i) {
                if optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) && !(*field).index_is_constant
                {
                    break;
                }
                // The header is allowed to end with an optional padding field of size 0.
                VectorField::push_back_move_move_10(ret, field);
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn compute_array_fields(ret: *mut VectorField, this: *const Self) {
        *ret = VectorField::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range, VectorField);
            Self::compute_all_fields(range, this);
            let _range = rt::guard(range);
            for field in rt::each(VectorField::begin(range).__i, VectorField::end(range).__i) {
                if !optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index) || (*field).index_is_constant
                {
                    // The header is allowed to end with an optional padding field of size 0.
                    continue;
                }
                VectorField::push_back_move_move_10(ret, field);
            }
        }
        core::mem::forget(_result);
    }

    /// TODO(turbofan): We should no longer pass around types as const pointers, so
    /// that we can avoid mutable fields and const initializers for
    /// late-initialized portions of types like this one.
    pub unsafe fn initialize_instance_types(this: *const Self, own: optional<i32>, range: OptionalI32Pair) {
        (*(this as *mut Self)).own_instance_type = own;
        OptionalI32Pair::assign_optional(&raw mut (*(this as *mut Self)).instance_type_range, &raw const range);
    }

    pub unsafe fn own_instance_type(this: *const Self) -> optional<i32> { (*(this as *mut Self)).own_instance_type }

    pub unsafe fn instance_type_range(this: *const Self) -> OptionalI32Pair {
        (*(this as *mut Self)).instance_type_range
    }
}

pub unsafe fn compute_slot_kinds_helper(
    slots: *mut VectorObjectSlotKind,
    start_offset: usize,
    fields: *const VectorField,
) {
    let mut offset = start_offset;
    for field in rt::each(VectorField::begin_const(fields).__i, VectorField::end_const(fields).__i) {
        let field_size: usize = {
            rt::temp!(t, TupleStringBasicStringUsize);
            *get_move::<usize, basic_string<i8>>({
                Field::get_field_size_information(t.p(), field);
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
        while used_slots > VectorObjectSlotKind::size(slots) {
            VectorObjectSlotKind::push_back_move_object_slot_kind(slots, ObjectSlotKind::NoPointer);
        }
        let type_ = (*field).name_and_type.type_;
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            compute_slot_kinds_helper(
                slots,
                offset,
                AggregateType::fields(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                ),
            );
        } else {
            let mut kind = ObjectSlotKind::NoPointer;
            if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, TypeOracle::get_object_type()) {
                if (*field).custom_weak_marking {
                    kind = ObjectSlotKind::CustomWeakPointer;
                } else {
                    kind = ObjectSlotKind::StrongPointer;
                }
            } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, TypeOracle::get_tagged_type()) {
                kind = ObjectSlotKind::MaybeObjectPointer;
            } else {
                kind = ObjectSlotKind::NoPointer;
            }
            *VectorObjectSlotKind::at_2(slots, slot_index) = kind;
        }
        offset = offset.wrapping_add(field_size);
    }
}

impl ClassType {
    /// The slots of an object are the tagged pointer sized offsets in an object
    /// that may or may not require GC visiting. These helper functions determine
    /// what kind of GC visiting the individual slots require.
    pub unsafe fn compute_header_slot_kinds(ret: *mut VectorObjectSlotKind, this: *const Self) {
        *ret = VectorObjectSlotKind::new();
        let _result = rt::guard(ret);
        rt::local!(header_fields, VectorField);
        Self::compute_header_fields(header_fields, this);
        let _header_fields = rt::guard(header_fields);
        compute_slot_kinds_helper(ret, 0, header_fields);
        core::mem::forget(_result);
    }

    pub unsafe fn compute_array_slot_kind(this: *const Self) -> optional<ObjectSlotKind> {
        rt::scoped!(VectorObjectSlotKind, kinds = VectorObjectSlotKind::new());
        {
            rt::temp!(t, VectorField);
            compute_slot_kinds_helper(&raw mut kinds, 0, {
                Self::compute_array_fields(t.p(), this);
                t.live()
            });
        }
        if VectorObjectSlotKind::empty(&raw const kinds) {
            return optional::<ObjectSlotKind>::from_nullopt_t_object_slot_kind(NULLOPT);
        }
        sort::<
            __wrap_iter<*mut ObjectSlotKind>,
            *mut ObjectSlotKind,
            __unwrap_iter_impl<__wrap_iter<*mut ObjectSlotKind>>,
        >(VectorObjectSlotKind::begin(&raw mut kinds), VectorObjectSlotKind::end(&raw mut kinds));
        if *VectorObjectSlotKind::front(&raw mut kinds) == *VectorObjectSlotKind::back(&raw mut kinds) {
            return optional::from_v_ref(*VectorObjectSlotKind::front(&raw mut kinds));
        }
        if matches!(*VectorObjectSlotKind::front(&raw mut kinds), ObjectSlotKind::StrongPointer)
            && matches!(*VectorObjectSlotKind::back(&raw mut kinds), ObjectSlotKind::MaybeObjectPointer)
        {
            return optional::from_v(ObjectSlotKind::MaybeObjectPointer);
        }
        {
            rt::temp!(t, MessageBuilder);
            {
                MessageBuilder::throw({
                    error::<*const [i8; 66], *const [i8; 66]>(
                        t.p(),
                        rt::literal(b"Array fields mix types with different GC visitation requirements.\0"),
                    );
                    t.live()
                });
                return rt::nothing();
            }
        }
    }

    pub unsafe fn has_no_pointer_slots_except_map(this: *const Self) -> bool {
        rt::local!(header_slot_kinds, VectorObjectSlotKind);
        Self::compute_header_slot_kinds(header_slot_kinds, this);
        let _header_slot_kinds = rt::guard(header_slot_kinds);
        for i in 1..VectorObjectSlotKind::size(header_slot_kinds) {
            if !matches!(*VectorObjectSlotKind::index_const(header_slot_kinds, i), ObjectSlotKind::NoPointer) {
                return false;
            }
        }
        let mut slot: optional<ObjectSlotKind> = Self::compute_array_slot_kind(this);
        if slot.to_bool() {
            if !matches!(*optional::<ObjectSlotKind>::deref_mut(&raw mut slot), ObjectSlotKind::NoPointer) {
                return false;
            }
        }
        true
    }

    pub unsafe fn has_dynamic_indexed_fields_including_in_parents(this: *const Self) -> bool {
        for field in rt::each(
            VectorField::begin_const(&raw const (*this).base.fields).__i,
            VectorField::end_const(&raw const (*this).base.fields).__i,
        ) {
            if OptionalStorageBaseClassFieldIndexInfo::has_value_3(&raw const (*field).index.base.base.base.base.base)
                && !(*field).index_is_constant
            {
                return true;
            }
        }
        let parent: *const Self = Self::get_super_class(this);
        if !parent.is_null() {
            return Self::has_dynamic_indexed_fields_including_in_parents(parent);
        }
        false
    }

    pub unsafe fn get_field_preceding(this: *const Self, field_index: usize) -> *const Field {
        if field_index > 0 {
            return VectorField::index_const(&raw const (*this).base.fields, field_index - 1);
        }
        let parent: *const Self = Self::get_super_class(this);
        if !parent.is_null() {
            return Self::get_field_preceding(parent, VectorField::size(&raw const (*parent).base.fields));
        }
        std::ptr::null::<Field>()
    }

    /// Given that the field exists in this class or a superclass, returns the
    /// specific class that declared the field.
    pub unsafe fn get_class_declaring_field(this: *const Self, f: *const Field) -> *const Self {
        for field in rt::each(
            VectorField::begin_const(&raw const (*this).base.fields).__i,
            VectorField::end_const(&raw const (*this).base.fields).__i,
        ) {
            if string::eq(&raw const (*f).name_and_type.name, &raw const (*field).name_and_type.name) {
                return this;
            }
        }
        Self::get_class_declaring_field(Self::get_super_class(this), f)
    }

    pub unsafe fn get_slice_macro_name(ret: *mut basic_string<i8>, this: *const Self, field: *const Field) {
        let declarer: *const Self = Self::get_class_declaring_field(this, field);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_move(
                ret,
                {
                    add_str(t.p(), c"FieldSlice".as_ptr(), AggregateType::name(declarer as *const AggregateType));
                    t.live()
                },
                {
                    camelify_string(t_2.p(), &raw const (*field).name_and_type.name);
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn generate_accessors(this: *mut Self) {
        let mut at_or_after_dynamic_indexed_field = false;
        let parent: *const Self = Self::get_super_class(this);
        if !parent.is_null() {
            at_or_after_dynamic_indexed_field = Self::has_dynamic_indexed_fields_including_in_parents(parent);
        }
        // For each field, construct AST snippets that implement a CSA accessor
        // function. The implementation iterator will turn the snippets into code.
        let mut field_index: usize = 0;
        while field_index < VectorField::size(&raw const (*this).base.fields) {
            'next: {
                let field: *mut Field = VectorField::index(&raw mut (*this).base.fields, field_index);
                if (*field).name_and_type.type_ == rt::ok!(TypeOracle::get_void_type()) {
                    break 'next;
                }
                at_or_after_dynamic_indexed_field = at_or_after_dynamic_indexed_field
                    || (OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                        &raw const (*field).index.base.base.base.base.base,
                    ) && !(*field).index_is_constant);
                rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    position_activator,
                    &raw mut (*field).pos,
                );
                let _position_activator = rt::guard(position_activator);
                let parameter: *mut IdentifierExpression = {
                    rt::temp!(t, basic_string<i8>);
                    make_identifier_expression({
                        <basic_string<i8>>::construct_with_s(t.p(), c"o".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    })
                };
                let index: *mut IdentifierExpression = {
                    rt::temp!(t, basic_string<i8>);
                    make_identifier_expression({
                        <basic_string<i8>>::construct_with_s(t.p(), c"i".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    })
                };
                rt::local!(camel_field_name, basic_string<i8>);
                camelify_string(camel_field_name, &raw const (*field).name_and_type.name);
                let _camel_field_name = rt::guard(camel_field_name);
                if at_or_after_dynamic_indexed_field
                    || OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                        &raw const (*field).index.base.base.base.base.base,
                    )
                {
                    if !OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                        &raw const (*field).index.base.base.base.base.base,
                    ) {
                        // There's no fundamental reason we couldn't generate functions to get
                        // references instead of slices, but it's not yet implemented.
                        {
                            report_error::<*const [i8; 67], *const [i8; 67]>(rt::literal(
                                b"Torque doesn't yet support non-indexed fields after indexed fields\0",
                            ));
                            return rt::nothing();
                        };
                    }
                    rt::ok!(Self::generate_slice_accessor(this, field_index));
                }
                // For now, only generate indexed accessors for simple types
                if OptionalStorageBaseClassFieldIndexInfo::has_value_3(
                    &raw const (*field).index.base.base.base.base.base,
                ) && TypeBase::is_struct_type((*field).name_and_type.type_ as *const TypeBase)
                {
                    break 'next;
                }
                // An explicit index is only used for indexed fields not marked as optional.
                // Optional fields implicitly load or store item zero.
                let use_index = optional::<ClassFieldIndexInfo>::to_bool_2(&raw const (*field).index)
                    && !(*optional::<ClassFieldIndexInfo>::arrow_mut(&raw mut (*field).index)).optional;
                // Load accessor
                let mut load_macro_name = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_move(
                        &raw mut load_macro_name,
                        {
                            add_str(t.p(), c"Load".as_ptr(), AggregateType::name(this as *const AggregateType));
                            t.live()
                        },
                        camel_field_name,
                    );
                }
                let _load_macro_name = rt::guard(&raw mut load_macro_name);
                rt::local!(load_signature, Signature);
                Signature::construct(load_signature);
                let _load_signature = rt::guard(load_signature);
                VectorIdentifier_2::push_back_move_move_5(
                    &raw mut (*load_signature).parameter_names,
                    make_node_identifier_str(c"o".as_ptr()),
                );
                VectorTypePtrAllocator::push_back_move_move_5(
                    &raw mut (*load_signature).parameter_types.types,
                    this as *const Type,
                );
                if use_index {
                    VectorIdentifier_2::push_back_move_move_5(
                        &raw mut (*load_signature).parameter_names,
                        make_node_identifier_str(c"i".as_ptr()),
                    );
                    VectorTypePtrAllocator::push_back_move_move_5(
                        &raw mut (*load_signature).parameter_types.types,
                        rt::ok!(TypeOracle::get_int_ptr_type()),
                    );
                }
                (*load_signature).parameter_types.var_args = false;
                (*load_signature).return_type = (*field).name_and_type.type_;
                let mut load_expression: *mut Expression = {
                    rt::temp!(t, basic_string<i8>);
                    &raw mut (*make_field_access_expression(parameter as *mut Expression, {
                        <basic_string<i8>>::construct_copy(t.p(), &raw const (*field).name_and_type.name);
                        t.live()
                    }))
                    .base
                    .base
                };
                if use_index {
                    load_expression = make_node_element_access_expression_identifier_expression(load_expression, index)
                        as *mut Expression;
                }
                let load_body = make_node_return_statement_expression_ptr(load_expression) as *mut Statement;
                let load_macro: *mut Macro = rt::ok!(Declarations::declare_macro(
                    &raw const load_macro_name,
                    true,
                    &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
                    load_signature,
                    optional::<*mut Statement>::from_v_ref(load_body),
                    &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
                    true
                ));
                Declarable::set_identifier_position(load_macro as *mut Declarable, &raw const (*field).pos);
                if GlobalContext::collect_kythe_data() {
                    KytheData::add_function_definition(load_macro as *mut Callable);
                }
                // Store accessor
                if !(*field).const_qualified {
                    let value: *mut IdentifierExpression = {
                        rt::temp!(t, basic_string<i8>);
                        make_identifier_expression({
                            <basic_string<i8>>::construct_with_s(t.p(), c"v".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        })
                    };
                    let mut store_macro_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_move(
                            &raw mut store_macro_name,
                            {
                                add_str(t.p(), c"Store".as_ptr(), AggregateType::name(this as *const AggregateType));
                                t.live()
                            },
                            camel_field_name,
                        );
                    }
                    let _store_macro_name = rt::guard(&raw mut store_macro_name);
                    rt::local!(store_signature, Signature);
                    Signature::construct(store_signature);
                    let _store_signature = rt::guard(store_signature);
                    VectorIdentifier_2::push_back_move_move_5(
                        &raw mut (*store_signature).parameter_names,
                        make_node_identifier_str(c"o".as_ptr()),
                    );
                    VectorTypePtrAllocator::push_back_move_move_5(
                        &raw mut (*store_signature).parameter_types.types,
                        this as *const Type,
                    );
                    if use_index {
                        VectorIdentifier_2::push_back_move_move_5(
                            &raw mut (*store_signature).parameter_names,
                            make_node_identifier_str(c"i".as_ptr()),
                        );
                        VectorTypePtrAllocator::push_back_move_move_5(
                            &raw mut (*store_signature).parameter_types.types,
                            rt::ok!(TypeOracle::get_int_ptr_type()),
                        );
                    }
                    VectorIdentifier_2::push_back_move_move_5(
                        &raw mut (*store_signature).parameter_names,
                        make_node_identifier_str(c"v".as_ptr()),
                    );
                    VectorTypePtrAllocator::push_back_4(
                        &raw mut (*store_signature).parameter_types.types,
                        (*field).name_and_type.type_,
                    );
                    (*store_signature).parameter_types.var_args = false;
                    // TODO(danno): Store macros probably should return their value argument
                    (*store_signature).return_type = rt::ok!(TypeOracle::get_void_type());
                    let mut store_expression: *mut Expression = {
                        rt::temp!(t, basic_string<i8>);
                        &raw mut (*make_field_access_expression(parameter as *mut Expression, {
                            <basic_string<i8>>::construct_copy(t.p(), &raw const (*field).name_and_type.name);
                            t.live()
                        }))
                        .base
                        .base
                    };
                    if use_index {
                        store_expression =
                            make_node_element_access_expression_identifier_expression(store_expression, index)
                                as *mut Expression;
                    }
                    let store_body = make_node_expression_statement_ptr::<AssignmentExpression>(
                        make_node_assignment_expression(store_expression, value),
                    ) as *mut Statement;
                    let store_macro: *mut Macro = rt::ok!(Declarations::declare_macro(
                        &raw const store_macro_name,
                        true,
                        &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
                        store_signature,
                        optional::<*mut Statement>::from_v_ref(store_body),
                        &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
                        false
                    ));
                    Declarable::set_identifier_position(store_macro as *mut Declarable, &raw const (*field).pos);
                    if GlobalContext::collect_kythe_data() {
                        KytheData::add_function_definition(store_macro as *mut Callable);
                    }
                }
            }
            field_index += 1;
        }
    }

    pub unsafe fn generate_slice_accessor(this: *mut Self, field_index: usize) {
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
        let field = VectorField::index(&raw mut (*this).base.fields, field_index) as *const Field;
        rt::local!(macro_name, basic_string<i8>);
        Self::get_slice_macro_name(macro_name, this, field);
        let _macro_name = rt::guard(macro_name);
        rt::local!(signature, Signature);
        Signature::construct(signature);
        let _signature = rt::guard(signature);
        let parameter_identifier: *mut Identifier = make_node_identifier_str(c"o".as_ptr());
        VectorIdentifier_2::push_back_4(&raw mut (*signature).parameter_names, parameter_identifier);
        VectorTypePtrAllocator::push_back_move_move_5(&raw mut (*signature).parameter_types.types, this as *const Type);
        (*signature).parameter_types.var_args = false;
        (*signature).return_type = if (*field).const_qualified {
            rt::ok!(TypeOracle::get_const_slice_type((*field).name_and_type.type_))
        } else {
            rt::ok!(TypeOracle::get_mutable_slice_type((*field).name_and_type.type_))
        };
        rt::scoped!(VectorStatementPtrAllocator_2, statements = VectorStatementPtrAllocator_2::new());
        let parameter: *mut IdentifierExpression = make_node_identifier_expression_identifier(parameter_identifier);
        let mut offset_expression: *mut Expression;
        if (*field).offset.base.base.base.base.base.has_value() {
            offset_expression = make_node_integer_literal_expression(IntegerLiteral::new::<usize>(
                *optional::<usize>::deref(&raw const (*field).offset),
            )) as *mut Expression;
        } else {
            let previous: *const Field = Self::get_field_preceding(this, field_index);
            let previous_slice_type: *const Type = if (*previous).const_qualified {
                rt::ok!(TypeOracle::get_const_slice_type((*previous).name_and_type.type_))
            } else {
                rt::ok!(TypeOracle::get_mutable_slice_type((*previous).name_and_type.type_))
            };
            // %FieldSlice<ClassName, MutableSlice<PType>>(o, "p")
            let previous_expression: *mut Expression = {
                rt::temp!(t, [basic_string<i8>; 1]);
                rt::temp!(t_2, VectorStringAllocator);
                rt::temp!(t_3, basic_string<i8>);
                let mut t_4 = rt::room!([*mut TypeExpression; 2]);
                rt::temp!(t_5, VectorTypeExpression);
                rt::temp!(t_7, basic_string<i8>);
                let mut t_8 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_6, VectorExpressionPtrAllocator_2);
                rt::temp!(t_9, VectorIdentifier_2);
                make_call_expression(
                    make_identifier_expression_vector(
                        {
                            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                t_2.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin: {
                                        let a = t.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::construct_with_s(
                                            a,
                                            c"torque_internal".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    } as *const basic_string<i8>,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"%FieldSlice".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut TypeExpression> {
                                    __begin: {
                                        t_4 = [
                                            make_node_precomputed_type_expression_class_type(this)
                                                as *mut TypeExpression,
                                            make_node_precomputed_type_expression_type(previous_slice_type)
                                                as *mut TypeExpression,
                                        ];
                                        &raw const t_4
                                    } as *const *mut TypeExpression,
                                    __size: 2,
                                },
                            );
                            t_5.live()
                        },
                    ),
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_8 = [
                                        parameter as *mut Expression,
                                        make_node_string_literal_expression({
                                            string_literal_quote(t_7.p(), &raw const (*previous).name_and_type.name);
                                            t_7.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_6.live()
                    },
                    {
                        *t_9.p() = VectorIdentifier_2::new();
                        t_9.live()
                    },
                ) as *mut Expression
            };
            // const previous = %FieldSlice<ClassName, MutableSlice<PType>>(o, "p");
            let define_previous: *mut Statement = {
                rt::temp!(t, basic_string<i8>);
                make_const_declaration_statement(
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    previous_expression,
                ) as *mut Statement
            };
            VectorStatementPtrAllocator_2::push_back_4(&raw mut statements, define_previous);
            // 4
            let mut previous_element_size: usize = 0;
            {
                rt::temp!(t, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
                let a = optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::deref_mut_6({
                    rt::ok!(size_of_(t.p(), (*previous).name_and_type.type_));
                    t.live()
                });
                tuple_2::<*mut usize, *const __ignore_type>::assign_tuple::<basic_string<i8>>(
                    &mut tie::<*mut usize, *const __ignore_type>(&raw mut previous_element_size, IGNORE_STATIC.p()),
                    a,
                );
            }
            let previous_element_size_expression =
                make_node_integer_literal_expression(IntegerLiteral::new::<usize>(previous_element_size))
                    as *mut Expression;
            // previous.length
            let previous_length_expression: *mut Expression = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                &raw mut (*make_field_access_expression(
                    make_identifier_expression({
                        <basic_string<i8>>::construct_with_s(t.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }) as *mut Expression,
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                ))
                .base
                .base
            };
            // previous.offset
            let previous_offset_expression: *mut Expression = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                &raw mut (*make_field_access_expression(
                    make_identifier_expression({
                        <basic_string<i8>>::construct_with_s(t.p(), c"previous".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }) as *mut Expression,
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"offset".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                ))
                .base
                .base
            };
            // 4 * previous.length
            // In contrast to the code used for allocation, we don't need overflow
            // checks here because we already know all the offsets fit into memory.
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator_2);
                rt::temp!(t_4, VectorIdentifier_2);
                offset_expression = make_call_expression_string(
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"*".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [previous_element_size_expression, previous_length_expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                    {
                        *t_4.p() = VectorIdentifier_2::new();
                        t_4.live()
                    },
                ) as *mut Expression;
            }
            // previous.offset + 4 * previous.length
            {
                rt::temp!(t, basic_string<i8>);
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator_2);
                rt::temp!(t_4, VectorIdentifier_2);
                offset_expression = make_call_expression_string(
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"+".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [previous_offset_expression, offset_expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                    {
                        *t_4.p() = VectorIdentifier_2::new();
                        t_4.live()
                    },
                ) as *mut Expression;
            }
        }
        // torque_internal::%IndexedFieldLength<ClassName>(o, "field_name")
        let length_expression: *mut Expression = {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_5, VectorTypeExpression);
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_8, VectorExpressionPtrAllocator_2);
            rt::temp!(t_9, VectorIdentifier_2);
            make_call_expression(
                make_identifier_expression_vector(
                    {
                        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                            t_2.p(),
                            initializer_list::<basic_string<i8>> {
                                __begin: {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"torque_internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                } as *const basic_string<i8>,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"%IndexedFieldLength".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    {
                        VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                            t_5.p(),
                            initializer_list::<*mut TypeExpression> {
                                __begin: {
                                    t_4 =
                                        [make_node_precomputed_type_expression_class_type(this) as *mut TypeExpression];
                                    &raw const t_4
                                } as *const *mut TypeExpression,
                                __size: 1,
                            },
                        );
                        t_5.live()
                    },
                ),
                {
                    VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                        t_8.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_7 = [
                                    parameter as *mut Expression,
                                    make_node_string_literal_expression({
                                        string_literal_quote(t_6.p(), &raw const (*field).name_and_type.name);
                                        t_6.live()
                                    }) as *mut Expression,
                                ];
                                &raw const t_7
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
                {
                    *t_9.p() = VectorIdentifier_2::new();
                    t_9.live()
                },
            ) as *mut Expression
        };
        // torque_internal::unsafe::New{Const,Mutable}Slice<FieldType>(
        //   /*object:*/ o,
        //   /*offset:*/ <<offset_expression>>,
        //   /*length:*/ torque_internal::%IndexedFieldLength<ClassName>(
        //                   o, "field_name")
        // )
        let new_struct: *mut IdentifierExpression = {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_5, VectorTypeExpression);
            make_identifier_expression_vector(
                {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"torque_internal".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"unsafe".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        if (*field).const_qualified { c"NewConstSlice".as_ptr() } else { c"NewMutableSlice".as_ptr() },
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
                {
                    VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut TypeExpression> {
                            __begin: {
                                t_4 = [make_node_precomputed_type_expression_type((*field).name_and_type.type_)
                                    as *mut TypeExpression];
                                &raw const t_4
                            } as *const *mut TypeExpression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
            )
        };
        let slice_expression: *mut Expression = {
            let mut t = rt::room!([*mut Expression; 3]);
            rt::temp!(t_2, VectorExpressionPtrAllocator_2);
            rt::temp!(t_3, VectorIdentifier_2);
            make_call_expression(
                new_struct,
                {
                    VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [parameter as *mut Expression, offset_expression, length_expression];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_3.p() = VectorIdentifier_2::new();
                    t_3.live()
                },
            ) as *mut Expression
        };
        VectorStatementPtrAllocator_2::push_back_move_move_5(
            &raw mut statements,
            make_node_return_statement_expression_ptr(slice_expression) as *mut Statement,
        );
        let block = make_node_vector::<bool, *mut Statement, BlockStatement>(
            /* deferred= */ false,
            &mut rt::scoped(VectorStatementPtrAllocator_2::new_move(&raw mut statements)).0,
        ) as *mut Statement;
        let macro_: *mut Macro = rt::ok!(Declarations::declare_macro(
            macro_name,
            true,
            &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
            signature,
            optional::<*mut Statement>::from_v_ref(block),
            &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
            true
        ));
        Declarable::set_identifier_position(macro_ as *mut Declarable, &raw const (*field).pos);
        if GlobalContext::collect_kythe_data() {
            KytheData::add_function_definition(macro_ as *mut Callable);
        }
        if Self::should_generate_cpp_object_layout_definition_asserts(this) {
            GlobalContext::ensure_in_cc_debug_output_list(
                TorqueMacro::cast(macro_ as *mut Declarable),
                Declarable::position(macro_ as *const Declarable).source,
            );
        }
    }

    pub unsafe fn has_static_size(this: *const Self) -> bool {
        if Type::is_subtype_of(this as *const Type, rt::ok!(TypeOracle::get_js_object_type())) && !Self::is_shape(this)
        {
            return false;
        }
        ResidueClass::single_value(&rt::ok!(Self::size(this))).base.base.base.base.base.has_value()
    }

    pub unsafe fn attributed_to_file(this: *const Self) -> SourceId {
        let in_test_directory: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            string_starts_with(
                {
                    <basic_string<i8>>::substr(
                        t.p(),
                        SourceFileMap::path_from_v8_root(Self::get_position(this).source),
                        0,
                        usize::MAX,
                    );
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"test/".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
            )
        };
        if !in_test_directory && (Self::is_extern(this) || Self::should_export(this)) {
            return Self::get_position(this).source;
        }
        {
            rt::temp!(t, basic_string<i8>);
            SourceFileMap::get_source_id({
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"src/objects/torque-defined-classes.tq".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            })
        }
    }
}

pub unsafe fn print_signature(os: *mut basic_ostream, sig: *const Signature, with_names: bool) {
    print_str(os, c"(".as_ptr());
    let mut i: usize = 0;
    while i < VectorTypePtrAllocator::size(&raw const (*sig).parameter_types.types) {
        if i == 0 && (*sig).implicit_count != 0 {
            print_str(os, c"implicit ".as_ptr());
        }
        if (*sig).implicit_count > 0 && (*sig).implicit_count == i {
            print_str(os, c")(".as_ptr());
        } else if i > 0 {
            print_str(os, c", ".as_ptr());
        }
        if with_names && !VectorIdentifier_2::empty(&raw const (*sig).parameter_names) {
            if i < VectorIdentifier_2::size(&raw const (*sig).parameter_names) {
                print_str(
                    print_identifier(os, *VectorIdentifier_2::index_const(&raw const (*sig).parameter_names, i)),
                    c": ".as_ptr(),
                );
            }
        }
        rt::ok!(print_type(os, *VectorTypePtrAllocator::index_const(&raw const (*sig).parameter_types.types, i)));
        i += 1;
    }
    if (*sig).parameter_types.var_args {
        if !VectorIdentifier_2::empty(&raw const (*sig).parameter_names) {
            print_str(os, c", ".as_ptr());
        }
        print_str(os, c"...".as_ptr());
    }
    print_str(os, c")".as_ptr());
    rt::ok!(print_type(print_str(os, c": ".as_ptr()), (*sig).return_type));
    if VectorLabelDeclaration::empty(&raw const (*sig).labels) {
        return;
    }
    print_str(os, c" labels ".as_ptr());
    let mut i: usize = 0;
    while i < VectorLabelDeclaration::size(&raw const (*sig).labels) {
        if i > 0 {
            print_str(os, c", ".as_ptr());
        }
        print_identifier(os, (*VectorLabelDeclaration::index_const(&raw const (*sig).labels, i)).name);
        if !VectorTypePtrAllocator::empty(
            &raw const (*VectorLabelDeclaration::index_const(&raw const (*sig).labels, i)).types,
        ) {
            print_str(
                rt::ok!(print_type_ptr(
                    print_str(os, c"(".as_ptr()),
                    &raw const (*VectorLabelDeclaration::index_const(&raw const (*sig).labels, i)).types
                )),
                c")".as_ptr(),
            );
        }
        i += 1;
    }
}

pub unsafe fn print_name_and_type(os: *mut basic_ostream, name_and_type: *const NameAndType) -> *mut basic_ostream {
    print_string(os, &raw const (*name_and_type).name);
    print_str(os, c": ".as_ptr());
    print_type(os, (*name_and_type).type_);
    os
}

pub unsafe fn print_field(os: *mut basic_ostream, field: *const Field) -> *mut basic_ostream {
    print_name_and_type(os, &raw const (*field).name_and_type);
    if (*field).custom_weak_marking {
        print_str(os, c" (custom weak)".as_ptr());
    }
    os
}

pub unsafe fn print_signature_2(os: *mut basic_ostream, sig: *const Signature) -> *mut basic_ostream {
    rt::ok!(print_signature(os, sig, true));
    os
}

pub unsafe fn print_type_ptr(os: *mut basic_ostream, types: *const VectorTypePtrAllocator) -> *mut basic_ostream {
    rt::ok!(print_comma_separated_list_type(os, types));
    os
}

pub unsafe fn print_parameter_types(os: *mut basic_ostream, p: *const ParameterTypes) -> *mut basic_ostream {
    rt::ok!(print_comma_separated_list_type(os, &raw const (*p).types));
    if (*p).var_args {
        if !VectorTypePtrAllocator::empty(&raw const (*p).types) {
            print_str(os, c", ".as_ptr());
        }
        print_str(os, c"...".as_ptr());
    }
    os
}

impl Signature {
    pub unsafe fn has_same_types_as(this: *const Self, other: *const Self, mode: ParameterMode) -> bool {
        rt::local!(compare_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(compare_types, Self::types(this));
        let _compare_types = rt::guard(compare_types);
        rt::local!(other_compare_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(other_compare_types, Self::types(other));
        let _other_compare_types = rt::guard(other_compare_types);
        if matches!(mode, ParameterMode::IgnoreImplicit) {
            {
                rt::temp!(t, VectorTypePtrAllocator);
                VectorTypePtrAllocator::assign_move_vector_move(compare_types, {
                    Self::get_explicit_types(t.p(), this);
                    t.live()
                });
            }
            {
                rt::temp!(t, VectorTypePtrAllocator);
                VectorTypePtrAllocator::assign_move_vector_move(other_compare_types, {
                    Self::get_explicit_types(t.p(), other);
                    t.live()
                });
            }
        }
        if !(eq(compare_types, other_compare_types)
            && (*this).parameter_types.var_args == (*other).parameter_types.var_args
            && (*this).return_type == (*other).return_type)
        {
            return false;
        }
        if VectorLabelDeclaration::size(&raw const (*this).labels)
            != VectorLabelDeclaration::size(&raw const (*other).labels)
        {
            return false;
        }
        let mut i: usize = 0;
        for l in rt::each(
            VectorLabelDeclaration::begin_const(&raw const (*this).labels).__i,
            VectorLabelDeclaration::end_const(&raw const (*this).labels).__i,
        ) {
            let is = !eq(
                &raw const (*l).types,
                &raw const (*VectorLabelDeclaration::index_const(&raw const (*other).labels, i)).types,
            );
            i = i.wrapping_add(1);
            if is {
                return false;
            }
        }
        true
    }
}

pub unsafe fn first_type_is_context(parameter_types: *const VectorTypePtrAllocator) -> bool {
    !VectorTypePtrAllocator::empty(parameter_types)
        && (*VectorTypePtrAllocator::index_const(parameter_types, 0) == rt::ok!(TypeOracle::get_context_type())
            || *VectorTypePtrAllocator::index_const(parameter_types, 0) == rt::ok!(TypeOracle::get_no_context_type()))
}

impl Signature {
    pub unsafe fn has_context_parameter(this: *const Self) -> bool { rt::ok!(first_type_is_context(Self::types(this))) }
}

impl BuiltinPointerType {
    pub unsafe fn has_context_parameter(this: *const Self) -> bool {
        rt::ok!(first_type_is_context(Self::parameter_types(this)))
    }
}

pub unsafe fn is_assignable_from(to: *const Type, from: *const Type) -> bool {
    if to == from {
        return true;
    }
    if ((**(from as *const *const TypeVtable)).is_subtype_of)(from, to) {
        return true;
    }
    rt::ok!(TypeOracle::implicitly_convertable_from(to, from)).base.base.base.base.base.has_value()
}

pub unsafe fn lt(a: *const Type, b: *const Type) -> bool { Type::id(a) < Type::id(b) }

pub unsafe fn project_struct_field(
    ret: *mut VisitResult,
    structure: *mut VisitResult,
    fieldname: *const basic_string<i8>,
) {
    let mut begin: BottomOffset = (*VisitResult::stack_range(structure)).begin();
    // Check constructor this super classes for fields.
    let type_ = *optional::<*const StructType>::deref_mut_3(&mut Type::struct_supertype(VisitResult::type_(structure)));
    let fields: *const VectorField = rt::ok!(AggregateType::fields(type_ as *const AggregateType));
    for field in rt::each(VectorField::begin_const(fields).__i, VectorField::end_const(fields).__i) {
        let end: BottomOffset = begin.add(rt::ok!(lowered_slot_count((*field).name_and_type.type_)));
        if string::eq(&raw const (*field).name_and_type.name, fieldname) {
            VisitResult::construct_with_stack_range(ret, (*field).name_and_type.type_, StackRange::new(begin, end));
            return;
        }
        begin = end;
    }
    {
        report_error_i8_2::<
            9,
            *const basic_string<i8>,
            28,
            *const basic_string<i8>,
            2,
            *const basic_string<i8>,
            *const basic_string<i8>,
        >(
            rt::literal(b"struct '\0"),
            AggregateType::name(type_ as *const AggregateType),
            rt::literal(b"' doesn't contain a field '\0"),
            fieldname,
            rt::literal(b"'\0"),
        );
        return rt::nothing();
    }
}

pub unsafe fn append_lowered_types(type_: *const Type, result: *mut VectorTypePtrAllocator) {
    if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
        return;
    }
    if Type::is_void_or_never(type_) {
        return;
    }
    let mut s: optional<*const StructType> = Type::struct_supertype(type_);
    if s.to_bool() {
        let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
            &raw mut s
        ) as *const AggregateType));
        for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            rt::ok!(append_lowered_types((*field).name_and_type.type_, result));
        }
    } else {
        VectorTypePtrAllocator::push_back_4(result, type_);
    }
}

pub unsafe fn lower_type(ret: *mut VectorTypePtrAllocator, type_: *const Type) {
    *ret = VectorTypePtrAllocator::new();
    let _result = rt::guard(ret);
    rt::ok!(append_lowered_types(type_, ret));
    core::mem::forget(_result);
}

pub unsafe fn lowered_slot_count(type_: *const Type) -> usize {
    rt::temp!(t, VectorTypePtrAllocator);
    VectorTypePtrAllocator::size({
        rt::ok!(lower_type(t.p(), type_));
        t.live()
    })
}

pub unsafe fn lower_parameter_types(ret: *mut VectorTypePtrAllocator, parameters: *const VectorTypePtrAllocator) {
    *ret = VectorTypePtrAllocator::new();
    let _result = rt::guard(ret);
    for t in rt::values(
        VectorTypePtrAllocator::begin_const(parameters).__i,
        VectorTypePtrAllocator::end_const(parameters).__i,
    ) {
        rt::ok!(append_lowered_types(t, ret));
    }
    core::mem::forget(_result);
}

pub unsafe fn lower_parameter_types_parameter_types(
    ret: *mut VectorTypePtrAllocator,
    parameter_types: *const ParameterTypes,
    arg_count: usize,
) {
    rt::ok!(lower_parameter_types(ret, &raw const (*parameter_types).types));
    let _result = rt::guard(ret);
    let mut i: usize = VectorTypePtrAllocator::size(&raw const (*parameter_types).types);
    while i < arg_count {
        rt::ok!(append_lowered_types(rt::ok!(TypeOracle::get_object_type()), ret));
        i += 1;
    }
    core::mem::forget(_result);
}

impl VisitResult {
    pub unsafe fn never_result(ret: *mut Self) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).type_ = rt::ok!(TypeOracle::get_never_type());
        core::mem::forget(_result);
    }

    pub unsafe fn top_type_result(ret: *mut Self, top_reason: *mut basic_string<i8>, from_type: *const Type) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            (*ret).type_ = TypeOracle::get_top_type(
                {
                    <basic_string<i8>>::construct_move(t.p(), top_reason);
                    t.live()
                },
                from_type,
            ) as *const Type;
        }
        core::mem::forget(_result);
    }
}

impl Field {
    /// TODO(danno): This likely should be refactored, the handling of the types
    /// using the universal grab-bag utility with std::tie, as well as the
    /// reliance of string types is quite clunky.
    pub unsafe fn get_field_size_information(ret: *mut TupleStringBasicStringUsize, this: *const Self) {
        rt::local!(optional, optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>);
        rt::ok!(size_of_(optional, (*this).name_and_type.type_));
        let _optional = rt::guard(optional);
        if OptionalStorageBaseUsizeTuple::has_value_2(&raw const (*optional).base.base.base.base.base) {
            TupleStringBasicStringUsize::construct_copy_tuple_2(
                ret,
                optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::deref_mut(optional),
            );
            return;
        }
        {
            rt::temp!(t, MessageBuilder);
            {
                MessageBuilder::throw(MessageBuilder::position(
                    {
                        rt::ok!(error_i8_7::<16, Type, 25>(
                            t.p(),
                            rt::literal(b"fields of type \0"),
                            (*this).name_and_type.type_,
                            rt::literal(b" are not (yet) supported\0")
                        ));
                        t.live()
                    },
                    (*this).pos,
                ));
                return rt::nothing();
            }
        }
    }
}

impl Type {
    pub unsafe fn alignment_log2(this: *const Self) -> usize {
        if !Self::parent(this).is_null() {
            let object = Self::parent(this);
            return rt::ok!(((**(object as *const *const TypeVtable)).alignment_log2)(object));
        }
        TargetArchitecture::tagged_size()
    }
}

impl AbstractType {
    pub unsafe fn alignment_log2(this: *const Self) -> usize {
        let mut alignment: usize = if this as *const Type == rt::ok!(TypeOracle::get_tagged_type()) {
            TargetArchitecture::tagged_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_raw_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_external_pointer_type()) {
            TargetArchitecture::external_pointer_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_cpp_heap_pointer_type()) {
            TargetArchitecture::cpp_heap_pointer_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_trusted_pointer_type()) {
            TargetArchitecture::trusted_pointer_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_protected_pointer_type()) {
            TargetArchitecture::protected_pointer_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_void_type()) {
            1
        } else if this as *const Type == rt::ok!(TypeOracle::get_int8_type()) {
            UINT8_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_uint8_type()) {
            UINT8_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_int16_type()) {
            UINT16_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_uint16_type()) {
            UINT16_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_int32_type()) {
            INT32_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_uint32_type()) {
            INT32_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_float64_type()) {
            DOUBLE_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_int64_type()) {
            INT64_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_uint64_type()) {
            UINT64_SIZE as usize
        } else if this as *const Type == rt::ok!(TypeOracle::get_int_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else if this as *const Type == rt::ok!(TypeOracle::get_uint_ptr_type()) {
            TargetArchitecture::raw_ptr_size()
        } else {
            return rt::ok!(Type::alignment_log2(this as *const Type));
        };
        alignment = alignment.min(TargetArchitecture::tagged_size());
        which_power_of_two(alignment) as usize
    }
}

impl StructType {
    pub unsafe fn alignment_log2(this: *const Self) -> usize {
        if this as *const Type == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
            let object = rt::ok!(TypeOracle::get_float64_type());
            return rt::ok!(((**(object as *const *const TypeVtable)).alignment_log2)(object));
        }
        let mut alignment_log_2: usize = 0;
        let range: *const VectorField = rt::ok!(AggregateType::fields(this as *const AggregateType));
        for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
            alignment_log_2 =
                alignment_log_2.max(rt::ok!(((**((*field).name_and_type.type_ as *const *const TypeVtable))
                    .alignment_log2)((*field).name_and_type.type_)));
        }
        alignment_log_2
    }
}

impl Field {
    pub unsafe fn validate_alignment(this: *const Self, mut at_offset: ResidueClass) {
        let type_ = (*this).name_and_type.type_;
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool()
            && ne_struct_type(&raw const struct_type, &rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()))
        {
            let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
                &raw mut struct_type
            ) as *const AggregateType));
            for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                rt::ok!(Self::validate_alignment(field, at_offset));
                let field_size: usize = {
                    rt::temp!(t, TupleStringBasicStringUsize);
                    *get_move::<usize, basic_string<i8>>({
                        rt::ok!(Self::get_field_size_information(t.p(), field));
                        t.live()
                    })
                };
                ResidueClass::add_assign(
                    &raw mut at_offset,
                    &ResidueClass::new(field_size, ResidueClass::MAX_MODULUS_LOG2),
                );
            }
        } else {
            let alignment_log_2: usize = rt::ok!(((**((*this).name_and_type.type_ as *const *const TypeVtable))
                .alignment_log2)((*this).name_and_type.type_));
            if ResidueClass::alignment_log2(&raw const at_offset) < alignment_log_2 {
                {
                    let mut t = rt::room!(usize);
                    rt::temp!(t_2, MessageBuilder);
                    MessageBuilder::position(
                        {
                            error_i8_2::<
                                7,
                                *const basic_string<i8>,
                                12,
                                ResidueClass,
                                9,
                                *mut usize,
                                15,
                                *mut ResidueClass,
                                usize,
                            >(
                                t_2.p(),
                                rt::literal(b"field \0"),
                                &raw const (*this).name_and_type.name,
                                rt::literal(b" at offset \0"),
                                &raw mut at_offset,
                                rt::literal(b" is not \0"),
                                {
                                    t = 1usize.wrapping_shl(alignment_log_2 as u32);
                                    &raw mut t
                                },
                                rt::literal(b"-byte aligned.\0"),
                            );
                            t_2.live()
                        },
                        (*this).pos,
                    );
                }
            }
        }
    }
}

pub unsafe fn size_of_(
    ret: *mut optional_2<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>,
    type_: *const Type,
) {
    rt::local!(size_string, basic_string<i8>);
    <basic_string<i8>>::construct(size_string);
    let _size_string = rt::guard(size_string);
    let size: usize;
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        size = TargetArchitecture::tagged_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kTaggedSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_raw_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kSystemPointerSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(
        type_,
        rt::ok!(TypeOracle::get_external_pointer_type()),
    ) {
        size = TargetArchitecture::external_pointer_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kExternalPointerSlotSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(
        type_,
        rt::ok!(TypeOracle::get_cpp_heap_pointer_type()),
    ) {
        size = TargetArchitecture::cpp_heap_pointer_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kCppHeapPointerSlotSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(
        type_,
        rt::ok!(TypeOracle::get_trusted_pointer_type()),
    ) {
        size = TargetArchitecture::trusted_pointer_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kTrustedPointerSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(
        type_,
        rt::ok!(TypeOracle::get_protected_pointer_type()),
    ) {
        size = TargetArchitecture::protected_pointer_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kTaggedSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_void_type())) {
        size = 0;
        <basic_string<i8>>::assign_str_2(size_string, c"0".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int8_type())) {
        size = UINT8_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kUInt8Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint8_type())) {
        size = UINT8_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kUInt8Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int16_type())) {
        size = UINT16_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kUInt16Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint16_type())) {
        size = UINT16_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kUInt16Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int32_type())) {
        size = INT32_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kInt32Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint32_type())) {
        size = INT32_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kInt32Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_float64_type())) {
        size = DOUBLE_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kDoubleSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int64_type())) {
        size = INT64_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kInt64Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint64_type())) {
        size = UINT64_SIZE as usize;
        <basic_string<i8>>::assign_str_2(size_string, c"kUInt64Size".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kIntptrSize".as_ptr());
    } else if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint_ptr_type())) {
        size = TargetArchitecture::raw_ptr_size();
        <basic_string<i8>>::assign_str_2(size_string, c"kIntptrSize".as_ptr());
    } else {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            if type_ == rt::ok!(TypeOracle::get_float64_or_undefined_or_hole_type()) {
                size = DOUBLE_SIZE as usize;
                <basic_string<i8>>::assign_str_2(size_string, c"kDoubleSize".as_ptr());
            } else {
                size =
                    rt::ok!(StructType::packed_size(*optional::<*const StructType>::deref_mut(&raw mut struct_type)));
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::assign_move(size_string, {
                        to_string_usize(t.p(), size);
                        t.live()
                    });
                }
            }
        } else {
            *ret = optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::new();
            return;
        }
    }
    {
        rt::temp!(t, TupleStringBasicStringUsize);
        optional_2::<TupleStringBasicStringUsize, OptionalMoveBaseUsizeTuple>::construct_from_v(ret, {
            make_tuple_3::<usize, basic_string<i8>, usize, *mut basic_string<i8>>(t.p(), size, size_string);
            t.live()
        });
    }
}

pub unsafe fn is_any_unsigned_integer(type_: *const Type) -> bool {
    type_ == rt::ok!(TypeOracle::get_uint32_type())
        || type_ == rt::ok!(TypeOracle::get_uint31_type())
        || type_ == rt::ok!(TypeOracle::get_uint16_type())
        || type_ == rt::ok!(TypeOracle::get_uint8_type())
        || type_ == rt::ok!(TypeOracle::get_uint_ptr_type())
}

pub unsafe fn is_allowed_as_bit_field(type_: *const Type) -> bool {
    if TypeBase::is_bit_field_struct_type(type_ as *const TypeBase) {
        // No nested bitfield structs for now. We could reconsider if there's a
        // compelling use case.
        return false;
    }
    // Any integer-ish type, including bools and enums which inherit from integer
    // types, are allowed. Note, however, that we always zero-extend during
    // decoding regardless of signedness.
    rt::ok!(is_pointer_size_integral_type(type_)) || rt::ok!(is32_bit_integral_type(type_))
}

pub unsafe fn is_pointer_size_integral_type(type_: *const Type) -> bool {
    ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint_ptr_type()))
        || ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int_ptr_type()))
}

pub unsafe fn is32_bit_integral_type(type_: *const Type) -> bool {
    ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_uint32_type()))
        || ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_int32_type()))
        || ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_bool_type()))
}

pub unsafe fn extract_simple_field_array_size(
    ret: *mut optional_2<NameAndType, OptionalMoveBaseNameAndType>,
    class_type: *const ClassType,
    array_size: *mut Expression,
) {
    let identifier: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(array_size as *mut AstNode);
    if identifier.is_null()
        || !VectorTypeExpression::empty(&raw const (*identifier).generic_arguments)
        || !VectorStringAllocator::empty(&raw const (*identifier).namespace_qualification)
    {
        *ret = optional_2::<NameAndType, OptionalMoveBaseNameAndType>::new();
        return;
    }
    if !AggregateType::has_field(class_type as *const AggregateType, &raw const (*(*identifier).name).value) {
        *ret = optional_2::<NameAndType, OptionalMoveBaseNameAndType>::new();
        return;
    }
    optional_2::<NameAndType, OptionalMoveBaseNameAndType>::construct_from_v_3(
        ret,
        &raw const (*AggregateType::lookup_field(
            class_type as *const AggregateType,
            &raw const (*(*identifier).name).value,
        ))
        .name_and_type,
    );
}

impl Type {
    pub unsafe fn get_runtime_type(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_smi_type())) {
            <basic_string<i8>>::construct_with_s(ret, c"Tagged<Smi>".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_tagged_type())) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str_move(t_2.p(), c"Tagged<".as_ptr(), {
                            rt::ok!(Self::get_generated_t_node_type_name(t.p(), this));
                            t.live()
                        });
                        t_2.live()
                    },
                    c">".as_ptr(),
                );
            }
            return;
        }
        let mut struct_type: optional<*const StructType> = Self::struct_supertype(this);
        if struct_type.to_bool() {
            rt::local!(result, basic_stringstream);
            basic_stringstream::construct(result);
            let _result = rt::guard(result);
            print_str(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"std::tuple<".as_ptr(),
            );
            let mut first = true;
            {
                rt::local!(range, VectorTypePtrAllocator);
                rt::ok!(lower_type(
                    range,
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Self
                ));
                let _range = rt::guard(range);
                for field_type in
                    rt::values(VectorTypePtrAllocator::begin(range).__i, VectorTypePtrAllocator::end(range).__i)
                {
                    if !first {
                        print_str(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c", ".as_ptr(),
                        );
                    }
                    first = false;
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_string(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            {
                                rt::ok!(((**(field_type as *const *const TypeVtable)).get_runtime_type)(
                                    t.p(),
                                    field_type
                                ));
                                t.live()
                            },
                        );
                    }
                }
            }
            print_str(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c">".as_ptr(),
            );
            basic_stringstream::str(ret, result);
            return;
        }
        rt::ok!(Self::get_generated_type_name(ret, ((**(this as *const *const TypeVtable)).constexpr_version)(this)));
    }

    pub unsafe fn get_debug_type(ret: *mut basic_string<i8>, this: *const Self) {
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_smi_type())) {
            <basic_string<i8>>::construct_with_s(ret, c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if ((**(this as *const *const TypeVtable)).is_subtype_of)(this, rt::ok!(TypeOracle::get_tagged_type())) {
            <basic_string<i8>>::construct_with_s(ret, c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        let mut struct_type: optional<*const StructType> = Self::struct_supertype(this);
        if struct_type.to_bool() {
            rt::local!(result, basic_stringstream);
            basic_stringstream::construct(result);
            let _result = rt::guard(result);
            print_str(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"std::tuple<".as_ptr(),
            );
            let mut first = true;
            {
                rt::local!(range, VectorTypePtrAllocator);
                rt::ok!(lower_type(
                    range,
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Self
                ));
                let _range = rt::guard(range);
                for field_type in
                    rt::values(VectorTypePtrAllocator::begin(range).__i, VectorTypePtrAllocator::end(range).__i)
                {
                    if !first {
                        print_str(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c", ".as_ptr(),
                        );
                    }
                    first = false;
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_string(
                            (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            {
                                rt::ok!(((**(field_type as *const *const TypeVtable)).get_debug_type)(
                                    t.p(),
                                    field_type
                                ));
                                t.live()
                            },
                        );
                    }
                }
            }
            print_str(
                (result as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c">".as_ptr(),
            );
            basic_stringstream::str(ret, result);
            return;
        }
        rt::ok!(Self::get_generated_type_name(ret, ((**(this as *const *const TypeVtable)).constexpr_version)(this)));
    }
}
