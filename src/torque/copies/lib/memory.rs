//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h, third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/allocator_traits.h, third_party/libc++/src/include/__memory/assume_aligned.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/temp_value.h, third_party/libc++/src/include/__memory/uninitialized_algorithms.h, third_party/libc++/src/include/__memory/unique_ptr.h, third_party/libc++/src/include/__memory/unique_temporary_buffer.h

use crate::imports::__get_deleter;
use crate::lib::algorithm::{__rewrap_iter, __unwrap_iter, __unwrap_iter_impl, __unwrap_range, __unwrap_range_2};
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeCallable, HashNodeIdentifier, HashNodeInstanceTypeTree, HashNodeLocalLabel,
    HashNodeLocalValue, HashNodeType, HashNodeUsizeCallable, HashNodeUsizeDeclarable, HashNodeUsizeField,
    HashNodeUsizeString, HashNodeUsizeValue, __hash_node, __hash_node_destructor,
};
use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::{JsonObject, MapSourcePosition};
use crate::lib::memory::{
    AllocationGuardBlock, AllocationGuardLocationReference, AllocatorDestroyRangeReverse,
    AllocatorDestroyRangeReverseGenericCallable, AllocatorDestroyRangeReverseStringPairJsonValue_2,
    AllocatorDestroyRangeReverseStringPairString, AllocatorTraitsDeclaration, AllocatorTraitsStringVector,
    AllocatorUsizePairItem, SHARED_WEAK_COUNT_TYPE_INFO, SharedPtrEmplaceVtable, UniquePtrArrayBlockHashNode,
    UniquePtrArrayBuiltinPointerType, UniquePtrArrayCallable, UniquePtrArrayClassTypeHashNode,
    UniquePtrArrayClassTypeHashValueType, UniquePtrArrayDeclarable, UniquePtrArrayExpression, UniquePtrArrayField,
    UniquePtrArrayField_2, UniquePtrArrayMacro, UniquePtrArrayStringHashNode, UniquePtrArrayStringHashValueType_11,
    UniquePtrArrayStringHashValueType_13, UniquePtrArrayStringHashValueType_2, UniquePtrArrayStringHashValueType_6,
    UniquePtrArrayStringHashValueType_7, UniquePtrArrayStringHashValueType_8, UniquePtrArrayTypeVector,
    UniquePtrArrayTypeVector_2, UniquePtrArrayUnionType, UniquePtrArrayUsizeHashValueType_9, UniquePtrArrayValue,
    UniquePtrBlockAllocator, UniquePtrBlockHashNode, UniquePtrBuiltinPointerType, UniquePtrClassType,
    UniquePtrCppInclude, UniquePtrI32ValueType, UniquePtrInstanceTypeTree, UniquePtrItem, UniquePtrLocalLabel,
    UniquePtrLocalValue, UniquePtrMacro, UniquePtrSourceIdTreeNode, UniquePtrSourceIdValueType,
    UniquePtrStringHashValueTypeDeclarable, UniquePtrStringValueTypeExternMacro, UniquePtrTypePtr, UniquePtrUnionType,
    __allocation_result, __allocator_destroy, __allocator_destroy_pair, __destruct_n, __shared_ptr_emplace,
    __shared_weak_count, __temp_value, __temporary_buffer_deleter, allocator, allocator_traits, default_delete,
    pointer_traits, shared_ptr, unique_ptr, unique_ptr_2,
};
use crate::lib::new::{__is_overaligned_for_new, align_val_t};
use crate::lib::optional::{OptionalMoveBaseTypePtr, OptionalStringBasicString, nullopt_t, optional, optional_2};
use crate::lib::set::SetItem;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{
    TreeDeleterTypeLess, TreeNodeAggregateType, TreeNodeAnnotationParameter, TreeNodeBitFieldStructDeclaration,
    TreeNodeClassType, TreeNodeJsonObject, TreeNodeJsonValue, TreeNodeLocalValue, TreeNodePerFileStreams,
    TreeNodePublishDiagnosticsNotification, TreeNodeSourceIdSet, TreeNodeSourceIdString, TreeNodeSourceIdTorqueMacro,
    TreeNodeSourcePosition, TreeNodeSourcePositionPair, TreeNodeStringBasicStringDefinitionLocation,
    TreeNodeStringBasicStringExternMacro, TreeNodeStringConst, TreeNodeStringMapSourcePosition, TreeNodeSymbolFn,
    TreeNodeSymbolString, TreeNodeVisitResult, __tree_node, __tree_node_destructor,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairGenericCallable, PairStringBasicStringDeclarable, PairStringBasicStringExternMacro, PairStringPairPtr_2,
    __exception_guard_exceptions, __make_exception_guard, pair, piecewise_construct_t,
};
use crate::lib::vector::{JsonArray, LabelAndTypesVector, TypeVector, vector};
use crate::opaque::{HashValueTypeDeclarable, ValueTypeExternMacro};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags};
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AnnotationParameter, AssertStatement, AssignmentExpression,
    AssumeTypeImpossibleExpression, AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration,
    BlockStatement, BreakStatement, CallExpression, CallMethodExpression, ClassBody, ClassDeclaration,
    ClassFieldExpression, ConditionalExpression, ConstDeclaration, ContinueStatement, CppIncludeDeclaration,
    DebugStatement, Declaration, DereferenceExpression, ElementAccessExpression, EnumDescriptionEntry, Expression,
    ExpressionStatement, ExternConstDeclaration, ExternalBuiltinDeclaration, ExternalMacroDeclaration,
    ExternalRuntimeDeclaration, FieldAccessExpression, FloatingPointLiteralExpression, ForLoopStatement,
    FunctionTypeExpression, GenericCallableDeclaration, GenericTypeDeclaration, GotoStatement, HandlerKind, Identifier,
    IdentifierExpression, IfStatement, IncrementDecrementExpression, InstanceTypeConstraints, IntegerLiteralExpression,
    IntrinsicCallExpression, IntrinsicDeclaration, LogicalAndExpression, LogicalOrExpression, NameAndExpression,
    NamespaceDeclaration, NewExpression, ParameterList, PrecomputedTypeExpression, ReturnStatement,
    SpecializationDeclaration, SpreadExpression, Statement, StatementExpression, StringLiteralExpression,
    StructDeclaration, StructExpression, TailCallStatement, TorqueBuiltinDeclaration, TorqueMacroDeclaration,
    TryHandler, TryLabelExpression, TypeAliasDeclaration, TypeExpression, UnionTypeExpression, VarDeclarationStatement,
    WhileStatement,
};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::AbstractTypeFlag;
use crate::src::torque::copies::lib::new::__libcpp_deallocate_unsized;
use crate::src::torque::cpp_builder::{File, FunctionParameter, IncludeGuardScope};
use crate::src::torque::declarable::{
    Builtin, Callable, Declarable, ExternConstant, ExternMacro, GenericCallable, GenericType, Intrinsic, Method,
    Namespace, NamespaceConstant, RuntimeFunction, TorqueMacro, TypeAlias,
};
use crate::src::torque::earley_parser::{ParseResultHolderBase, Rule, Symbol};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocalValue, LocationReference};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{Instruction, InstructionBase};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AggregateType, BitFieldStructType, ClassType, ObjectSlotKind, StructType, TopType, Type, VisitResult,
};
use crate::src::torque::utils::Stack;

#[inline]
pub unsafe fn __allocate_at_least(
    __alloc: *mut allocator<ObjectSlotKind>,
    __n: usize,
) -> __allocation_result<*mut ObjectSlotKind> {
    __allocation_result::<*mut ObjectSlotKind>::new(allocator::<ObjectSlotKind>::allocate_4(__alloc, __n), __n)
}

impl AllocationGuardBlock {
    #[inline]
    pub unsafe fn construct_block(this: *mut Self, __alloc: allocator<__list_node<Block>>, __n: usize) {
        (*this).__n = __n;
        (*this).__ptr = allocator_traits::<allocator<__list_node<Block>>>::allocate_allocator(
            &raw mut (*this).__alloc,
            (*this).__n,
        );
    }
}

impl AllocationGuardLocationReference {
    #[inline]
    pub unsafe fn construct_location_reference(this: *mut Self, __alloc: allocator<LocationReference>, __n: usize) {
        _ = allocator::<__shared_ptr_emplace<LocationReference>>::new::<LocationReference>(__alloc);
        (*this).__n = __n;
        (*this).__ptr = allocator_traits::<allocator<__shared_ptr_emplace<LocationReference>>>::allocate_allocator(
            &raw mut (*this).__alloc,
            (*this).__n,
        );
    }
}

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for AllocationGuardBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardBlock) { AllocationGuardBlock::destroy_2(this) }
}

impl rt::Destroy for AllocationGuardLocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationGuardLocationReference) { AllocationGuardLocationReference::destroy_2(this) }
}

impl allocator_traits<allocator<*const Type>> {
    #[inline]
    pub unsafe fn construct_type_ptr(p1: allocator<*const Type>, __p: *mut *const Type) {
        __construct_at_type_ptr(__p);
    }
}

impl allocator_traits<allocator<HashNodeInstanceTypeTree>> {
    #[inline]
    pub unsafe fn construct_class_type(
        p1: allocator<HashNodeInstanceTypeTree>,
        __p: *mut pair<*const ClassType, *mut InstanceTypeTree>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *const ClassType>,
        __args_3: tuple_0,
    ) {
        __construct_at_class_type(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<HashNodeIdentifier>> {
    #[inline]
    pub unsafe fn construct_expression(
        p1: allocator<HashNodeIdentifier>,
        __p: *mut pair<*const Expression, *const Identifier>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *const Expression>,
        __args_3: tuple_0,
    ) {
        __construct_at_expression(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<HashNodeType>> {
    #[inline]
    pub unsafe fn construct_type_vector(
        p1: allocator<HashNodeType>,
        __p: *mut pair<TypeVector, *const Type>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const TypeVector>,
        __args_3: tuple_0,
    ) {
        __construct_at_type_vector_tuple(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<HashNodeCallable>> {
    #[inline]
    pub unsafe fn construct_type_vector(
        p1: allocator<HashNodeCallable>,
        __p: *mut pair<TypeVector, *mut Callable>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const TypeVector>,
        __args_3: tuple_0,
    ) {
        __construct_at_type_vector_tuple_2(__p, __args, __args_2, __args_3);
    }
}

impl allocator_traits<allocator<TreeNodeStringMapSourcePosition>> {
    #[inline]
    pub unsafe fn construct_string_allocator_value_type(
        p1: allocator<TreeNodeStringMapSourcePosition>,
        __p: *mut pair<string, MapSourcePosition>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        __construct_at_string_tuple(__p, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<TreeNodeStringMapSourcePosition>,
        __p: *mut pair<string, MapSourcePosition>,
    ) {
        __destroy_at_string_pair(__p);
    }
}

impl allocator_traits<allocator<TreeNodeAnnotationParameter>> {
    #[inline]
    pub unsafe fn construct_string_value_type_annotation_parameter(
        p1: allocator<TreeNodeAnnotationParameter>,
        __p: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
        __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
    ) {
        __construct_at_string_pair_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_string_value_type(
        p1: allocator<TreeNodeAnnotationParameter>,
        __p: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
    ) {
        __destroy_at_string_pair_2(__p);
    }
}

impl allocator_traits<allocator<TreeNodeStringConst>> {
    #[inline]
    pub unsafe fn construct_string_value_type_string(
        p1: allocator<TreeNodeStringConst>,
        __p: *mut pair<string, string>,
        __args: *mut pair<string, string>,
    ) {
        __construct_at_string_pair_ptr_2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_string_tree_node(
        p1: allocator<TreeNodeStringConst>,
        __p: *mut pair<string, string>,
        __args: *mut string,
        __args_2: *const string,
    ) {
        __construct_at_string(__p, __args, __args_2);
    }
}

impl allocator_traits<allocator<TreeNodeLocalValue>> {
    #[inline]
    pub unsafe fn construct_string_value_type_local_value(
        p1: allocator<TreeNodeLocalValue>,
        __p: *mut pair<string, LocalValue>,
        __args: *mut pair<string, LocalValue>,
    ) {
        __construct_at_string_pair_ptr_3(__p, __args);
    }
}

impl allocator_traits<allocator<TreeNodeJsonValue>> {
    #[inline]
    pub unsafe fn construct_string_value_type_json_value(
        p1: allocator<TreeNodeJsonValue>,
        __p: *mut pair<string, JsonValue>,
        __args: *mut pair<string, JsonValue>,
    ) {
        __construct_at_string_pair_ptr_4(__p, __args);
    }
}

impl allocator_traits<allocator<optional<*const Type>>> {
    #[inline]
    pub unsafe fn construct_type_optional(p1: allocator<optional<*const Type>>, __p: *mut optional<*const Type>) {
        __construct_at_type_optional(__p);
    }
}

impl allocator_traits<allocator<pair<*mut GenericCallable, string>>> {
    #[inline]
    pub unsafe fn construct_generic_callable(
        p1: allocator<pair<*mut GenericCallable, string>>,
        __p: *mut pair<*mut GenericCallable, string>,
        __args: *const pair<*mut GenericCallable, string>,
    ) {
        __construct_at_generic_callable(__p, __args);
    }
}

impl allocator_traits<allocator<pair<SourcePosition, SourcePosition>>> {
    #[inline]
    pub unsafe fn construct_source_position(
        p1: allocator<pair<SourcePosition, SourcePosition>>,
        __p: *mut pair<SourcePosition, SourcePosition>,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) {
        __construct_at_source_position(__p, __args, __args_2);
    }
}

impl allocator_traits<allocator<string>> {
    #[inline]
    pub unsafe fn construct_i8(p1: allocator<string>, __p: *mut string, __args: string_view) {
        __construct_at_string_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<VisitResult>> {
    #[inline]
    pub unsafe fn construct_visit_result(p1: allocator<VisitResult>, __p: *mut VisitResult, __args: *mut VisitResult) {
        __construct_at_visit_result(__p, __args);
    }
}

impl allocator_traits<AllocatorUsizePairItem> {
    #[inline]
    pub unsafe fn destroy_usize(p1: AllocatorUsizePairItem, __p: *mut pair<pair<usize, *mut Symbol>, SetItem>) {
        __destroy_at_usize(__p);
    }
}

impl AllocatorTraitsStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(
        p1: allocator<vector<string, allocator<string>>>,
        __p: *mut vector<string, allocator<string>>,
    ) {
        __destroy_at_string_vector(__p);
    }
}

impl AllocatorTraitsDeclaration {
    #[inline]
    pub unsafe fn destroy_declaration(
        p1: allocator<vector<*mut Declaration, allocator<*mut Declaration>>>,
        __p: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    ) {
        __destroy_at_declaration(__p);
    }
}

// construct_at

#[inline]
pub unsafe fn construct_at_callable(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_type_ptr(__location: *mut *const Type) -> *mut *const Type {
    rt::new_at(__location, std::ptr::null::<Type>())
}

#[inline]
pub unsafe fn construct_at_string_hash_value_type(
    __location: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    __args: usize,
    __args_2: allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable> {
    __hash_node::<HashValueTypeDeclarable, PairStringBasicStringDeclarable>::construct_declarable(
        __location, __args, __args_2, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_block(
    __location: *mut __list_node<Block>,
    __args: *mut __list_node_base<Block>,
    __args_2: *mut __list_node_base<Block>,
) -> *mut __list_node<Block> {
    rt::new_at(__location, __list_node::<Block>::new(__args, __args_2))
}

#[inline]
pub unsafe fn construct_at_piecewise_construct_t(
    __location: *mut TreeNodeStringMapSourcePosition,
    __args: allocator<TreeNodeStringMapSourcePosition>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string>,
    __args_4: tuple_0,
) -> *mut TreeNodeStringMapSourcePosition {
    TreeNodeStringMapSourcePosition::construct_string_tuple_string(__location, __args, __args_2, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair(
    __location: *mut TreeNodeStringConst,
    __args: allocator<TreeNodeStringConst>,
    __args_2: *const pair<string, string>,
) -> *mut TreeNodeStringConst {
    TreeNodeStringConst::construct_string_value_type_string(__location, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair_move(
    __location: *mut TreeNodeLocalValue,
    __args: allocator<TreeNodeLocalValue>,
    __args_2: *mut pair<string, LocalValue>,
) -> *mut TreeNodeLocalValue {
    TreeNodeLocalValue::construct_string_value_type_local_value(__location, __args, __args_2);
    __location
}

#[inline]
pub unsafe fn construct_at_type_optional(__location: *mut optional<*const Type>) -> *mut optional<*const Type> {
    rt::new_at(__location, optional::<*const Type>::new_2())
}

#[inline]
pub unsafe fn construct_at_string_move(
    __location: *mut pair<string, bool>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut string>,
    __args_3: tuple_0,
) -> *mut pair<string, bool> {
    rt::new_at(__location, pair::<string, bool>::with_pc_bool(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_string_tuple(
    __location: *mut pair<string, MapSourcePosition>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, MapSourcePosition> {
    pair::<string, MapSourcePosition>::construct_with_pc_string_map(__location, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair_ptr(
    __location: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
    __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
) -> *mut pair<string, pair<AnnotationParameter, SourcePosition>> {
    rt::new_at(
        __location,
        pair::<string, pair<AnnotationParameter, SourcePosition>>::new_move_string_basic_string(__args),
    )
}

#[inline]
pub unsafe fn construct_at_string_pair_ptr_2(
    __location: *mut pair<string, string>,
    __args: *mut pair<string, string>,
) -> *mut pair<string, string> {
    rt::new_at(__location, pair::<string, string>::new_move_string_basic_string(__args))
}

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut pair<string, string>,
    __args: *mut string,
    __args_2: *const string,
) -> *mut pair<string, string> {
    rt::new_at(__location, pair::<string, string>::with_u1_string_ref_string(__args, __args_2))
}

#[inline]
pub unsafe fn construct_at_string_tuple_2(
    __location: *mut pair<string, usize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, usize> {
    rt::new_at(__location, pair::<string, usize>::with_pc_string(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_string_pair_ptr_3(
    __location: *mut pair<string, LocalValue>,
    __args: *mut pair<string, LocalValue>,
) -> *mut pair<string, LocalValue> {
    pair::<string, LocalValue>::construct_move_string_const(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_pair_ptr_4(
    __location: *mut pair<string, JsonValue>,
    __args: *mut pair<string, JsonValue>,
) -> *mut pair<string, JsonValue> {
    rt::new_at(__location, pair::<string, JsonValue>::from_pair_string(__args))
}

#[inline]
pub unsafe fn construct_at_type_vector_tuple(
    __location: *mut pair<TypeVector, *const Type>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const TypeVector>,
    __args_3: tuple_0,
) -> *mut pair<TypeVector, *const Type> {
    rt::new_at(__location, pair::<TypeVector, *const Type>::with_pc_type(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_type_vector_tuple_2(
    __location: *mut pair<TypeVector, *mut Callable>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const TypeVector>,
    __args_3: tuple_0,
) -> *mut pair<TypeVector, *mut Callable> {
    rt::new_at(__location, pair::<TypeVector, *mut Callable>::with_pc_callable(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_class_type(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *const ClassType>,
    __args_3: tuple_0,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    rt::new_at(__location, pair::<*const ClassType, *mut InstanceTypeTree>::with_pc_tuple(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_expression_move(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_2: tuple_1_2<*mut *const Expression>,
    __args_3: tuple_0,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(__location, pair::<*const Expression, *const Identifier>::with_pc_ptr_move(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_expression_tuple(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *const Expression>,
    __args_3: tuple_0,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(__location, pair::<*const Expression, *const Identifier>::with_pc_ptr_tuple(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn construct_at_generic_callable(
    __location: *mut pair<*mut GenericCallable, string>,
    __args: *const pair<*mut GenericCallable, string>,
) -> *mut pair<*mut GenericCallable, string> {
    rt::new_at(__location, pair::<*mut GenericCallable, string>::new_copy_pair(__args))
}

#[inline]
pub unsafe fn construct_at_source_position(
    __location: *mut pair<SourcePosition, SourcePosition>,
    __args: *mut SourcePosition,
    __args_2: *mut SourcePosition,
) -> *mut pair<SourcePosition, SourcePosition> {
    rt::new_at(__location, pair::<SourcePosition, SourcePosition>::with_u1_6(__args, __args_2))
}

#[inline]
pub unsafe fn construct_at_string_ptr(__location: *mut string, __args: string_view) -> *mut string {
    rt::new_at(__location, string::with_t(__args, rt::zeroed!(allocator<i8>)))
}

#[inline]
pub unsafe fn construct_at_type_vector_ptr(__location: *mut TypeVector, __args: *mut TypeVector) -> *mut TypeVector {
    rt::new_at(__location, TypeVector::new_copy_2(__args))
}

#[inline]
pub unsafe fn construct_at_str(
    __location: *mut Binding<LocalLabel>,
    __args: *mut BindingsManager<LocalLabel>,
    __args_2: *const i8,
    __args_3: *mut LocalLabel,
) -> *mut Binding<LocalLabel> {
    rt::temp!(t, string);
    Binding::<LocalLabel>::construct(
        __location,
        __args,
        {
            *t.p() = string::with_s(__args_2, rt::zeroed!(allocator<i8>));
            t.live()
        },
        __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_usize(
    __location: *mut Block,
    __args: *mut ControlFlowGraph,
    __args_2: usize,
    __args_3: *mut optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>,
    __args_4: *mut bool,
) -> *mut Block {
    rt::temp!(t, optional_2<Stack<*const Type>, OptionalMoveBaseTypePtr>);
    Block::construct(
        __location,
        __args,
        __args_2,
        {
            optional_2::<Stack<*const Type>, OptionalMoveBaseTypePtr>::construct_move_optional_move(t.p(), __args_3);
            t.live()
        },
        *__args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_string_ref(
    __location: *mut EnumDescriptionEntry,
    __args: *mut string,
    __args_2: *mut string,
) -> *mut EnumDescriptionEntry {
    rt::new_at(
        __location,
        EnumDescriptionEntry::new(
            &mut rt::scoped(string::new_move(__args)).0,
            &mut rt::scoped(string::new_copy(__args_2)).0,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_visit_result(__location: *mut VisitResult, __args: *mut VisitResult) -> *mut VisitResult {
    VisitResult::construct_copy(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_basic_string_function_parameter(
    __location: *mut FunctionParameter,
    __args: *mut string,
    __args_2: *mut string,
    __args_3: *mut string,
) -> *mut FunctionParameter {
    rt::new_at(
        __location,
        FunctionParameter::new(
            &mut rt::scoped(string::new_move(__args)).0,
            &mut rt::scoped(string::new_move(__args_2)).0,
            &mut rt::scoped(string::new_move(__args_3)).0,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_string_basic_string_include_guard_scope(
    __location: *mut IncludeGuardScope,
    __args: *mut File,
    __args_2: *mut string,
) -> *mut IncludeGuardScope {
    rt::temp!(t, string);
    IncludeGuardScope::construct(__location, __args, {
        *t.p() = string::new_move(__args_2);
        t.live()
    });
    __location
}

#[inline]
pub unsafe fn __construct_at_callable(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    construct_at_callable(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_type_ptr(__location: *mut *const Type) -> *mut *const Type {
    construct_at_type_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_string_hash_value_type(
    __location: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    __args: usize,
    __args_2: allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>,
    __args_3: piecewise_construct_t,
    __args_4: tuple_1<*const string>,
    __args_5: tuple_0,
) -> *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable> {
    construct_at_string_hash_value_type(__location, __args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_piecewise_construct_t(
    __location: *mut TreeNodeStringMapSourcePosition,
    __args: allocator<TreeNodeStringMapSourcePosition>,
    __args_2: piecewise_construct_t,
    __args_3: tuple_1<*const string>,
    __args_4: tuple_0,
) -> *mut TreeNodeStringMapSourcePosition {
    construct_at_piecewise_construct_t(__location, __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: *mut TreeNodeStringConst,
    __args: allocator<TreeNodeStringConst>,
    __args_2: *const pair<string, string>,
) -> *mut TreeNodeStringConst {
    construct_at_string_pair(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_string_pair_move(
    __location: *mut TreeNodeLocalValue,
    __args: allocator<TreeNodeLocalValue>,
    __args_2: *mut pair<string, LocalValue>,
) -> *mut TreeNodeLocalValue {
    construct_at_string_pair_move(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_type_optional(__location: *mut optional<*const Type>) -> *mut optional<*const Type> {
    construct_at_type_optional(__location)
}

#[inline]
pub unsafe fn __construct_at_string_tuple(
    __location: *mut pair<string, MapSourcePosition>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, MapSourcePosition> {
    construct_at_string_tuple(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_pair_ptr(
    __location: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
    __args: *mut pair<string, pair<AnnotationParameter, SourcePosition>>,
) -> *mut pair<string, pair<AnnotationParameter, SourcePosition>> {
    construct_at_string_pair_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_pair_ptr_2(
    __location: *mut pair<string, string>,
    __args: *mut pair<string, string>,
) -> *mut pair<string, string> {
    construct_at_string_pair_ptr_2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut pair<string, string>,
    __args: *mut string,
    __args_2: *const string,
) -> *mut pair<string, string> {
    construct_at_string(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_string_tuple_2(
    __location: *mut pair<string, usize>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const string>,
    __args_3: tuple_0,
) -> *mut pair<string, usize> {
    construct_at_string_tuple_2(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_pair_ptr_3(
    __location: *mut pair<string, LocalValue>,
    __args: *mut pair<string, LocalValue>,
) -> *mut pair<string, LocalValue> {
    construct_at_string_pair_ptr_3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_pair_ptr_4(
    __location: *mut pair<string, JsonValue>,
    __args: *mut pair<string, JsonValue>,
) -> *mut pair<string, JsonValue> {
    construct_at_string_pair_ptr_4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_type_vector_tuple(
    __location: *mut pair<TypeVector, *const Type>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const TypeVector>,
    __args_3: tuple_0,
) -> *mut pair<TypeVector, *const Type> {
    construct_at_type_vector_tuple(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_type_vector_tuple_2(
    __location: *mut pair<TypeVector, *mut Callable>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const TypeVector>,
    __args_3: tuple_0,
) -> *mut pair<TypeVector, *mut Callable> {
    construct_at_type_vector_tuple_2(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_class_type(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *const ClassType>,
    __args_3: tuple_0,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    construct_at_class_type(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_expression(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_2: tuple_1<*const *const Expression>,
    __args_3: tuple_0,
) -> *mut pair<*const Expression, *const Identifier> {
    construct_at_expression_tuple(__location, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __construct_at_generic_callable(
    __location: *mut pair<*mut GenericCallable, string>,
    __args: *const pair<*mut GenericCallable, string>,
) -> *mut pair<*mut GenericCallable, string> {
    construct_at_generic_callable(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_source_position(
    __location: *mut pair<SourcePosition, SourcePosition>,
    __args: *mut SourcePosition,
    __args_2: *mut SourcePosition,
) -> *mut pair<SourcePosition, SourcePosition> {
    construct_at_source_position(__location, __args, __args_2)
}

#[inline]
pub unsafe fn __construct_at_string_ptr(__location: *mut string, __args: string_view) -> *mut string {
    construct_at_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_type_vector_ptr(__location: *mut TypeVector, __args: *mut TypeVector) -> *mut TypeVector {
    construct_at_type_vector_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_visit_result(__location: *mut VisitResult, __args: *mut VisitResult) -> *mut VisitResult {
    construct_at_visit_result(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_usize(__loc: *mut pair<pair<usize, *mut Symbol>, SetItem>) {
    pair::<pair<usize, *mut Symbol>, SetItem>::destroy_item(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_pair(__loc: *mut pair<string, MapSourcePosition>) {
    pair::<string, MapSourcePosition>::destroy_string_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_pair_2(__loc: *mut pair<string, pair<AnnotationParameter, SourcePosition>>) {
    pair::<string, pair<AnnotationParameter, SourcePosition>>::destroy_annotation_parameter(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_vector(__loc: *mut vector<string, allocator<string>>) {
    vector::<string, allocator<string>>::destroy_4(__loc);
}

#[inline]
pub unsafe fn __destroy_at_declaration(__loc: *mut vector<*mut Declaration, allocator<*mut Declaration>>) {
    vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(__loc);
}

impl __shared_ptr_emplace<LocationReference> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: allocator<LocationReference>, __args: *const LocationReference) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);

        (*this).base.base.vptr = rt::table!(SHARED_PTR_EMPLACE_VTABLE);
        allocator_traits::<allocator<LocationReference>>::construct_allocator_9::<
            LocationReference,
            *const LocationReference,
        >(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak_location_reference(this: *mut Self) {
        let mut tmp: allocator<__shared_ptr_emplace<LocationReference>> = allocator::<
            __shared_ptr_emplace<LocationReference>,
        >::new::<LocationReference>(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData },
        );
        allocator_traits::<allocator<__shared_ptr_emplace<LocationReference>>>::deallocate_allocator(
            &raw mut tmp,
            pointer_traits::<*mut __shared_ptr_emplace<LocationReference>>::pointer_to(this),
            1,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut __shared_ptr_emplace<LocationReference>) {
    __shared_ptr_emplace::<LocationReference>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut __shared_ptr_emplace<LocationReference>) {
    __shared_ptr_emplace::<LocationReference>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut __shared_ptr_emplace<LocationReference>) {
    __shared_ptr_emplace::<LocationReference>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const __shared_ptr_emplace<LocationReference>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(p0: *mut __shared_ptr_emplace<LocationReference>) {
    __shared_ptr_emplace::<LocationReference>::__on_zero_shared_weak_location_reference(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable<LocationReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SHARED_PTR_EMPLACE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SharedPtrEmplaceVtable::<LocationReference> {
            destroy: shared_ptr_emplace_vtable_destroy,
            delete: shared_ptr_emplace_vtable_delete,
            __on_zero_shared: shared_ptr_emplace_vtable___on_zero_shared,
            __get_deleter: shared_ptr_emplace_vtable___get_deleter,
            __on_zero_shared_weak: shared_ptr_emplace_vtable___on_zero_shared_weak,
        },
    },));

pub static SHARED_PTR_EMPLACE_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"NSt4__Cr20__shared_ptr_emplaceB9sqe240000IN2v88internal6torque17LocationReferenceENS_9allocatorIS4_EEEE",
        SHARED_WEAK_COUNT_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

impl shared_ptr<LocationReference> {
    #[inline]
    pub unsafe fn __create_with_control_block_location_reference(
        __p: *mut LocationReference,
        __cntrl: *mut __shared_ptr_emplace<LocationReference>,
    ) -> Self {
        let mut r: Self = Self::new();
        let _r = rt::guard(&raw mut r);
        r.__ptr = __p;
        r.__cntrl = __cntrl as *mut __shared_weak_count;
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<LocationReference>,
    __args: *const LocationReference,
) -> shared_ptr<LocationReference> {
    rt::local!(guard, AllocationGuardLocationReference);
    AllocationGuardLocationReference::construct_location_reference(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    let p = AllocationGuardLocationReference::__get(guard);
    __shared_ptr_emplace::<LocationReference>::construct(p, __alloc, __args);
    let control_block: *mut __shared_ptr_emplace<LocationReference> =
        AllocationGuardLocationReference::__release_ptr(guard);
    <shared_ptr<LocationReference>>::__create_with_control_block_location_reference(
        __shared_ptr_emplace::<LocationReference>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared(
    __a: allocator<LocationReference>,
    __args: *const LocationReference,
) -> shared_ptr<LocationReference> {
    __allocate_shared_impl(__a, __args)
}

pub unsafe fn make_shared(__args: *const LocationReference) -> shared_ptr<LocationReference> {
    allocate_shared(rt::zeroed!(allocator<LocationReference>), __args)
}

impl __temp_value<string> {
    #[inline]
    pub unsafe fn construct_string(this: *mut Self, __alloc: *mut allocator<string>, __args: *mut string) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<string>>::construct_allocator_7::<string, *mut string>(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_pair(
    __alloc: *mut allocator<pair<string, string>>,
    mut __first1: *const pair<string, string>,
    __last1: *const pair<string, string>,
    mut __first2: *mut pair<string, string>,
) -> *mut pair<string, string> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairString>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairString>,
        AllocatorDestroyRangeReverseStringPairString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringPairString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<pair<string, string>>>::construct_string_pair_2(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_generic_callable(
    __alloc: *mut allocator<pair<*mut GenericCallable, string>>,
    mut __first1: *const pair<*mut GenericCallable, string>,
    __last1: *const pair<*mut GenericCallable, string>,
    mut __first2: *mut pair<*mut GenericCallable, string>,
) -> *mut pair<*mut GenericCallable, string> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable>,
        AllocatorDestroyRangeReverseGenericCallable,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseGenericCallable::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<pair<*mut GenericCallable, string>>>::construct_generic_callable(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverseGenericCallable>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_allocator(
    __alloc: *mut allocator<string>,
    mut __first1: reverse_iterator<__wrap_iter<*mut string>>,
    __last1: reverse_iterator<__wrap_iter<*mut string>>,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
        AllocatorDestroyRangeReverse<allocator<string>, *mut string>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<string>, *mut string>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while ne_wrap_iter::<*mut string>(__first1, __last1) {
        allocator_traits::<allocator<string>>::construct_allocator_10(*__alloc, __first2, __first1.deref());
        reverse_iterator::<__wrap_iter<*mut string>>::inc_2(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_visit_result(
    __alloc: *mut allocator<VisitResult>,
    mut __first1: *const VisitResult,
    __last1: *const VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>,
        AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<VisitResult>, *mut VisitResult>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<VisitResult>>::construct_allocator_9::<VisitResult, *const VisitResult>(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_visit_result_2(
    __alloc: *mut allocator<VisitResult>,
    mut __first1: *mut VisitResult,
    __last1: *mut VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>,
        AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverse::<allocator<VisitResult>, *mut VisitResult>::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<VisitResult>>::construct_visit_result(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_string(
    __alloc: *mut allocator<pair<string, string>>,
    __first1: *const pair<string, string>,
    __last1: *const pair<string, string>,
    __first2: *mut pair<string, string>,
) -> *mut pair<string, string> {
    let unwrapped_range: PairStringPairPtr_2 = __unwrap_range::<*const pair<string, string>>(__first1, __last1);
    let result: *mut pair<string, string> = __uninitialized_allocator_copy_impl_string_pair(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut pair<string, string>>(__first2),
    );
    __rewrap_iter::<*mut pair<string, string>, *mut pair<string, string>, __unwrap_iter_impl<*mut pair<string, string>>>(
        __first2, result,
    )
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_generic_callable(
    __alloc: *mut allocator<pair<*mut GenericCallable, string>>,
    __first1: *const pair<*mut GenericCallable, string>,
    __last1: *const pair<*mut GenericCallable, string>,
    __first2: *mut pair<*mut GenericCallable, string>,
) -> *mut pair<*mut GenericCallable, string> {
    let unwrapped_range: PairGenericCallable =
        __unwrap_range::<*const pair<*mut GenericCallable, string>>(__first1, __last1);
    let result: *mut pair<*mut GenericCallable, string> = __uninitialized_allocator_copy_impl_generic_callable(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut pair<*mut GenericCallable, string>>(__first2),
    );
    __rewrap_iter::<
        *mut pair<*mut GenericCallable, string>,
        *mut pair<*mut GenericCallable, string>,
        __unwrap_iter_impl<*mut pair<*mut GenericCallable, string>>,
    >(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_visit_result(
    __alloc: *mut allocator<VisitResult>,
    __first1: *const VisitResult,
    __last1: *const VisitResult,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range: pair<*const VisitResult, *const VisitResult> =
        __unwrap_range::<*const VisitResult>(__first1, __last1);
    let result: *mut VisitResult = __uninitialized_allocator_copy_impl_visit_result(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut VisitResult>(__first2),
    );
    __rewrap_iter::<*mut VisitResult, *mut VisitResult, __unwrap_iter_impl<*mut VisitResult>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_visit_result_wrap_iter(
    __alloc: *mut allocator<VisitResult>,
    __first1: __wrap_iter<*mut VisitResult>,
    __last1: __wrap_iter<*mut VisitResult>,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range: pair<*mut VisitResult, *mut VisitResult> = __unwrap_range_2::<
        __wrap_iter<*mut VisitResult>,
        *mut VisitResult,
        __unwrap_iter_impl<__wrap_iter<*mut VisitResult>>,
    >(__first1, __last1);
    let result: *mut VisitResult = __uninitialized_allocator_copy_impl_visit_result_2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut VisitResult>(__first2),
    );
    __rewrap_iter::<*mut VisitResult, *mut VisitResult, __unwrap_iter_impl<*mut VisitResult>>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_string(
    __alloc: *mut allocator<pair<string, JsonValue>>,
    __first: *mut pair<string, JsonValue>,
    __last: *mut pair<string, JsonValue>,
    mut __result: *mut pair<string, JsonValue>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2>);
        __make_exception_guard::<
            __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2>,
            AllocatorDestroyRangeReverseStringPairJsonValue_2,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseStringPairJsonValue_2::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair<string, JsonValue>>>::construct_string_move_string_pair(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairJsonValue_2>::__complete(&raw mut guard);
        __allocator_destroy_pair::<string, JsonValue>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_instruction(
    __alloc: *mut allocator<Instruction>,
    __first: *mut Instruction,
    __last: *mut Instruction,
    mut __result: *mut Instruction,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>
        );
        __make_exception_guard::<
            __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>,
            AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverse::<allocator<Instruction>, *mut Instruction>::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Instruction>>::construct_allocator_10(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>::__complete(&raw mut guard);
        __allocator_destroy::<Instruction, ()>(__alloc, __first, __last);
    }
}

impl default_delete<JsonObject> {
    #[inline]
    pub unsafe fn call_json_object(self, __ptr: *mut JsonObject) {
        if !__ptr.is_null() {
            JsonObject::destroy_6(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<JsonArray> {
    #[inline]
    pub unsafe fn call_json_array(self, __ptr: *mut JsonArray) {
        if !__ptr.is_null() {
            JsonArray::destroy_4(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl unique_ptr<AstNode, default_delete<AstNode>> {
    #[inline]
    pub unsafe fn from_unique_ptr_assume_type_impossible_expression(
        __u: *mut unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                AssumeTypeImpossibleExpression,
                default_delete<AssumeTypeImpossibleExpression>,
            >::release(__u))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<AssumeTypeImpossibleExpression>(*unique_ptr::<
            AssumeTypeImpossibleExpression,
            default_delete<AssumeTypeImpossibleExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_break_statement(
        __u: *mut unique_ptr<BreakStatement, default_delete<BreakStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<BreakStatement, default_delete<BreakStatement>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<BreakStatement>(*unique_ptr::<
            BreakStatement,
            default_delete<BreakStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_conditional_expression(
        __u: *mut unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ConditionalExpression, default_delete<ConditionalExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ConditionalExpression>(*unique_ptr::<
            ConditionalExpression,
            default_delete<ConditionalExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_const_declaration(
        __u: *mut unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ConstDeclaration, default_delete<ConstDeclaration>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ConstDeclaration>(*unique_ptr::<
            ConstDeclaration,
            default_delete<ConstDeclaration>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_continue_statement(
        __u: *mut unique_ptr<ContinueStatement, default_delete<ContinueStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ContinueStatement, default_delete<ContinueStatement>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ContinueStatement>(*unique_ptr::<
            ContinueStatement,
            default_delete<ContinueStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_debug_statement(
        __u: *mut unique_ptr<DebugStatement, default_delete<DebugStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<DebugStatement, default_delete<DebugStatement>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<DebugStatement>(*unique_ptr::<
            DebugStatement,
            default_delete<DebugStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_dereference_expression(
        __u: *mut unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<DereferenceExpression, default_delete<DereferenceExpression>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<DereferenceExpression>(*unique_ptr::<
            DereferenceExpression,
            default_delete<DereferenceExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_element_access_expression(
        __u: *mut unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ElementAccessExpression, default_delete<ElementAccessExpression>>::release(
                __u,
            ))
            .base
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ElementAccessExpression>(*unique_ptr::<
            ElementAccessExpression,
            default_delete<ElementAccessExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_expression_statement(
        __u: *mut unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ExpressionStatement, default_delete<ExpressionStatement>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ExpressionStatement>(*unique_ptr::<
            ExpressionStatement,
            default_delete<ExpressionStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_field_access_expression(
        __u: *mut unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<FieldAccessExpression, default_delete<FieldAccessExpression>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<FieldAccessExpression>(*unique_ptr::<
            FieldAccessExpression,
            default_delete<FieldAccessExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_floating_point_literal_expression(
        __u: *mut unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<
                FloatingPointLiteralExpression,
                default_delete<FloatingPointLiteralExpression>,
            >::release(__u))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<FloatingPointLiteralExpression>(*unique_ptr::<
            FloatingPointLiteralExpression,
            default_delete<FloatingPointLiteralExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_increment_decrement_expression(
        __u: *mut unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>,
    ) -> Self {
        let this =
            Self {
                __ptr: &raw mut (*unique_ptr::<
                    IncrementDecrementExpression,
                    default_delete<IncrementDecrementExpression>,
                >::release(__u))
                .base
                .base,
                _of: std::marker::PhantomData,
            };
        _ = default_delete::<AstNode>::new::<IncrementDecrementExpression>(*unique_ptr::<
            IncrementDecrementExpression,
            default_delete<IncrementDecrementExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_integer_literal_expression(
        __u: *mut unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<IntegerLiteralExpression>(*unique_ptr::<
            IntegerLiteralExpression,
            default_delete<IntegerLiteralExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_and_expression(
        __u: *mut unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<LogicalAndExpression, default_delete<LogicalAndExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<LogicalAndExpression>(*unique_ptr::<
            LogicalAndExpression,
            default_delete<LogicalAndExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_or_expression(
        __u: *mut unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<LogicalOrExpression, default_delete<LogicalOrExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<LogicalOrExpression>(*unique_ptr::<
            LogicalOrExpression,
            default_delete<LogicalOrExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_precomputed_type_expression(
        __u: *mut unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>,
    ) -> Self {
        let this = Self {
            __ptr:
                &raw mut (*unique_ptr::<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>::release(
                    __u,
                ))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<PrecomputedTypeExpression>(*unique_ptr::<
            PrecomputedTypeExpression,
            default_delete<PrecomputedTypeExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_return_statement(
        __u: *mut unique_ptr<ReturnStatement, default_delete<ReturnStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<ReturnStatement, default_delete<ReturnStatement>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ReturnStatement>(*unique_ptr::<
            ReturnStatement,
            default_delete<ReturnStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_spread_expression(
        __u: *mut unique_ptr<SpreadExpression, default_delete<SpreadExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<SpreadExpression, default_delete<SpreadExpression>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<SpreadExpression>(*unique_ptr::<
            SpreadExpression,
            default_delete<SpreadExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_statement_expression(
        __u: *mut unique_ptr<StatementExpression, default_delete<StatementExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<StatementExpression, default_delete<StatementExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<StatementExpression>(*unique_ptr::<
            StatementExpression,
            default_delete<StatementExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_string_literal_expression(
        __u: *mut unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<StringLiteralExpression, default_delete<StringLiteralExpression>>::release(
                __u,
            ))
            .base
            .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<StringLiteralExpression>(*unique_ptr::<
            StringLiteralExpression,
            default_delete<StringLiteralExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tail_call_statement(
        __u: *mut unique_ptr<TailCallStatement, default_delete<TailCallStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TailCallStatement, default_delete<TailCallStatement>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TailCallStatement>(*unique_ptr::<
            TailCallStatement,
            default_delete<TailCallStatement>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_try_label_expression(
        __u: *mut unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TryLabelExpression, default_delete<TryLabelExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TryLabelExpression>(*unique_ptr::<
            TryLabelExpression,
            default_delete<TryLabelExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_type_alias_declaration(
        __u: *mut unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>::release(__u))
                .base
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TypeAliasDeclaration>(*unique_ptr::<
            TypeAliasDeclaration,
            default_delete<TypeAliasDeclaration>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_union_type_expression(
        __u: *mut unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<UnionTypeExpression, default_delete<UnionTypeExpression>>::release(__u))
                .base
                .base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<UnionTypeExpression>(*unique_ptr::<
            UnionTypeExpression,
            default_delete<UnionTypeExpression>,
        >::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_while_statement(
        __u: *mut unique_ptr<WhileStatement, default_delete<WhileStatement>>,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*unique_ptr::<WhileStatement, default_delete<WhileStatement>>::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<WhileStatement>(*unique_ptr::<
            WhileStatement,
            default_delete<WhileStatement>,
        >::get_deleter(__u));
        this
    }
}

impl unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>> {
    #[inline]
    pub unsafe fn assign_move_extern_macro(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_extern_macro(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        (*this).__deleter = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn destroy_extern_macro(this: *mut Self) {
        Self::reset_extern_macro(this, std::ptr::null_mut::<*const ExternMacro>());
    }

    #[inline]
    pub unsafe fn reset_extern_macro(this: *mut Self, __p: *mut *const ExternMacro) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter::<*const ExternMacro>::call_extern_macro(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr<JsonObject, default_delete<JsonObject>> {
    #[inline]
    pub unsafe fn assign_move_json_object(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_json_object(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_json_object(this: *mut Self) {
        Self::reset_json_object(this, std::ptr::null_mut::<JsonObject>());
    }

    #[inline]
    pub unsafe fn reset_json_object(this: *mut Self, __p: *mut JsonObject) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JsonObject> { _empty: 0, _of: std::marker::PhantomData }.call_json_object(tmp);
        }
    }
}

impl unique_ptr<JsonArray, default_delete<JsonArray>> {
    #[inline]
    pub unsafe fn assign_move_json_array(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_json_array(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_json_array(this: *mut Self) {
        Self::reset_json_array(this, std::ptr::null_mut::<JsonArray>());
    }

    #[inline]
    pub unsafe fn reset_json_array(this: *mut Self, __p: *mut JsonArray) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<JsonArray> { _empty: 0, _of: std::marker::PhantomData }.call_json_array(tmp);
        }
    }
}

impl UniquePtrStringHashValueTypeDeclarable {
    #[inline]
    pub unsafe fn destroy_declarable(this: *mut Self) {
        Self::reset_string_hash_value_type(
            this,
            std::ptr::null_mut::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_hash_value_type(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node<HashValueTypeDeclarable, PairStringBasicStringDeclarable>>>::call_string_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess> {
    #[inline]
    pub unsafe fn destroy_type(this: *mut Self) {
        Self::reset_type(this, std::ptr::null_mut::<__tree_node<*const Type, *const Type>>());
    }

    #[inline]
    pub unsafe fn reset_type(this: *mut Self, __p: *mut __tree_node<*const Type, *const Type>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeDeleterTypeLess::call_tree_node(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<TreeNodeStringMapSourcePosition, __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>> {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeStringMapSourcePosition>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeStringMapSourcePosition) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeStringMapSourcePosition>>::call_string_2(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>> {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        Self::reset_string_value_type_value_type(this, std::ptr::null_mut::<TreeNodeAnnotationParameter>());
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(this: *mut Self, __p: *mut TreeNodeAnnotationParameter) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeAnnotationParameter>>::call_annotation_parameter(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrStringValueTypeExternMacro {
    #[inline]
    pub unsafe fn destroy_extern_macro(this: *mut Self) {
        Self::reset_string_value_type_value_type(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string_value_type_value_type(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>>>::call_extern_macro(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>> {
    #[inline]
    pub unsafe fn destroy_source_id(this: *mut Self) {
        Self::reset_source_id(this, std::ptr::null_mut::<TreeNodeSourceIdSet>());
    }

    #[inline]
    pub unsafe fn reset_source_id(this: *mut Self, __p: *mut TreeNodeSourceIdSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeSourceIdSet>>::call(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_2<*const ExternMacro, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*const ExternMacro, *mut __destruct_n>) {
        <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>) {
        <unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>>::destroy_extern_macro(this)
    }
}

impl rt::Destroy for UniquePtrClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassType) { UniquePtrClassType::destroy_4(this) }
}

impl rt::Destroy for UniquePtrMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMacro) { UniquePtrMacro::destroy_4(this) }
}

impl rt::Destroy
    for unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>,
    ) {
        <unique_ptr_2<HashNodeInstanceTypeTree, __hash_node_destructor<allocator<HashNodeInstanceTypeTree>>>>::destroy_4(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeDeclarable, __hash_node_destructor<allocator<HashNodeUsizeDeclarable>>>>::destroy_4(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>>,
    ) {
        <unique_ptr_2<HashNodeIdentifier, __hash_node_destructor<allocator<HashNodeIdentifier>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeField, __hash_node_destructor<allocator<HashNodeUsizeField>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeValue, __hash_node_destructor<allocator<HashNodeUsizeValue>>>>::destroy_4(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>,
    ) {
        <unique_ptr_2<HashNodeBoolString, __hash_node_destructor<allocator<HashNodeBoolString>>>>::destroy_8(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>>,
    ) {
        <unique_ptr_2<HashNodeLocalLabel, __hash_node_destructor<allocator<HashNodeLocalLabel>>>>::destroy_8(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>>,
    ) {
        <unique_ptr_2<HashNodeLocalValue, __hash_node_destructor<allocator<HashNodeLocalValue>>>>::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeDeclarable) {
        UniquePtrStringHashValueTypeDeclarable::destroy_declarable(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeString, __hash_node_destructor<allocator<HashNodeUsizeString>>>>::destroy_8(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>>) {
        <unique_ptr_2<HashNodeType, __hash_node_destructor<allocator<HashNodeType>>>>::destroy_8(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>>) {
        <unique_ptr_2<HashNodeCallable, __hash_node_destructor<allocator<HashNodeCallable>>>>::destroy_8(this)
    }
}

impl rt::Destroy for unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>,
    ) {
        <unique_ptr_2<HashNodeUsizeCallable, __hash_node_destructor<allocator<HashNodeUsizeCallable>>>>::destroy_4(this)
    }
}

impl rt::Destroy for UniquePtrBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockHashNode) { UniquePtrBlockHashNode::destroy_4(this) }
}

impl rt::Destroy for UniquePtrBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinPointerType) { UniquePtrBuiltinPointerType::destroy_9(this) }
}

impl rt::Destroy for UniquePtrUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnionType) { UniquePtrUnionType::destroy_9(this) }
}

impl rt::Destroy for UniquePtrItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrItem) { UniquePtrItem::destroy_8(this) }
}

impl rt::Destroy for unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess>) {
        <unique_ptr_2<__tree_node<*const Type, *const Type>, TreeDeleterTypeLess>>::destroy_type(this)
    }
}

impl rt::Destroy for UniquePtrTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtr) { UniquePtrTypePtr::destroy_8(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>>) {
        <unique_ptr_2<TreeNodeSymbolFn, __tree_node_destructor<allocator<TreeNodeSymbolFn>>>>::destroy_6(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringBasicStringExternMacro,
        __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringBasicStringExternMacro,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringBasicStringExternMacro,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringExternMacro>>,
        >>::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueType) { UniquePtrI32ValueType::destroy_12(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>>,
    ) {
        <unique_ptr_2<TreeNodeJsonObject, __tree_node_destructor<allocator<TreeNodeJsonObject>>>>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>>,
    ) {
        <unique_ptr_2<TreeNodeAggregateType, __tree_node_destructor<allocator<TreeNodeAggregateType>>>>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>>,
    ) {
        <unique_ptr_2<TreeNodeClassType, __tree_node_destructor<allocator<TreeNodeClassType>>>>::destroy_7(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringMapSourcePosition,
        __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringMapSourcePosition,
            __tree_node_destructor<allocator<TreeNodeStringMapSourcePosition>>,
        >>::destroy_string_map(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeAnnotationParameter,
            __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeAnnotationParameter, __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>>>::destroy_annotation_parameter(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeExternMacro) {
        UniquePtrStringValueTypeExternMacro::destroy_extern_macro(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeBitFieldStructDeclaration,
        __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeBitFieldStructDeclaration,
            __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeBitFieldStructDeclaration,
            __tree_node_destructor<allocator<TreeNodeBitFieldStructDeclaration>>,
        >>::destroy_7(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>,
    ) {
        <unique_ptr_2<TreeNodeLocalValue, __tree_node_destructor<allocator<TreeNodeLocalValue>>>>::destroy_10(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>>,
    ) {
        <unique_ptr_2<TreeNodeSourceIdString, __tree_node_destructor<allocator<TreeNodeSourceIdString>>>>::destroy_7(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>>,
    ) {
        <unique_ptr_2<TreeNodeSourcePosition, __tree_node_destructor<allocator<TreeNodeSourcePosition>>>>::destroy_7(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>>,
    ) {
        <unique_ptr_2<TreeNodeSymbolString, __tree_node_destructor<allocator<TreeNodeSymbolString>>>>::destroy_10(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>>,
    ) {
        <unique_ptr_2<TreeNodeVisitResult, __tree_node_destructor<allocator<TreeNodeVisitResult>>>>::destroy_10(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>,
    ) {
        <unique_ptr_2<TreeNodeJsonValue, __tree_node_destructor<allocator<TreeNodeJsonValue>>>>::destroy_10(this)
    }
}

impl rt::Destroy for UniquePtrInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstanceTypeTree) { UniquePtrInstanceTypeTree::destroy_12(this) }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodeStringBasicStringDefinitionLocation,
        __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeStringBasicStringDefinitionLocation,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodeStringBasicStringDefinitionLocation,
            __tree_node_destructor<allocator<TreeNodeStringBasicStringDefinitionLocation>>,
        >>::destroy_6(this)
    }
}

impl rt::Destroy for unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>>,
    ) {
        <unique_ptr_2<TreeNodeSourceIdSet, __tree_node_destructor<allocator<TreeNodeSourceIdSet>>>>::destroy_source_id(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeSourcePositionPair, __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourcePositionPair,
            __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeSourcePositionPair, __tree_node_destructor<allocator<TreeNodeSourcePositionPair>>>>::destroy_7(this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueType) { UniquePtrSourceIdValueType::destroy_7(this) }
}

impl rt::Destroy for unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>>,
    ) {
        <unique_ptr_2<TreeNodePerFileStreams, __tree_node_destructor<allocator<TreeNodePerFileStreams>>>>::destroy_6(
            this,
        )
    }
}

impl rt::Destroy
    for unique_ptr_2<
        TreeNodePublishDiagnosticsNotification,
        __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodePublishDiagnosticsNotification,
            __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
        >,
    ) {
        <unique_ptr_2<
            TreeNodePublishDiagnosticsNotification,
            __tree_node_destructor<allocator<TreeNodePublishDiagnosticsNotification>>,
        >>::destroy_6(this)
    }
}

impl rt::Destroy
    for unique_ptr_2<TreeNodeSourceIdTorqueMacro, __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr_2<
            TreeNodeSourceIdTorqueMacro,
            __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>,
        >,
    ) {
        <unique_ptr_2<TreeNodeSourceIdTorqueMacro, __tree_node_destructor<allocator<TreeNodeSourceIdTorqueMacro>>>>::destroy_8(this)
    }
}

impl rt::Destroy for UniquePtrCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppInclude) { UniquePtrCppInclude::destroy_6(this) }
}

impl rt::Destroy for UniquePtrSourceIdTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdTreeNode) { UniquePtrSourceIdTreeNode::destroy_8(this) }
}

impl rt::Destroy for unique_ptr<JsonObject, default_delete<JsonObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonObject, default_delete<JsonObject>>) {
        unique_ptr::<JsonObject, default_delete<JsonObject>>::destroy_json_object(this)
    }
}

impl rt::Destroy for unique_ptr<JsonArray, default_delete<JsonArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<JsonArray, default_delete<JsonArray>>) {
        unique_ptr::<JsonArray, default_delete<JsonArray>>::destroy_json_array(this)
    }
}

impl rt::Destroy for unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>) {
        unique_ptr::<InstanceTypeTree, default_delete<InstanceTypeTree>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<AbstractType, default_delete<AbstractType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AbstractType, default_delete<AbstractType>>) {
        unique_ptr::<AbstractType, default_delete<AbstractType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>>) {
        unique_ptr::<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AggregateType, default_delete<AggregateType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AggregateType, default_delete<AggregateType>>) {
        unique_ptr::<AggregateType, default_delete<AggregateType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AssertStatement, default_delete<AssertStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssertStatement, default_delete<AssertStatement>>) {
        unique_ptr::<AssertStatement, default_delete<AssertStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>>) {
        unique_ptr::<AssignmentExpression, default_delete<AssignmentExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>,
    ) {
        unique_ptr::<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<AstNode, default_delete<AstNode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<AstNode, default_delete<AstNode>>) {
        unique_ptr::<AstNode, default_delete<AstNode>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BasicTypeExpression, default_delete<BasicTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BasicTypeExpression, default_delete<BasicTypeExpression>>) {
        unique_ptr::<BasicTypeExpression, default_delete<BasicTypeExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocalLabel) {
        let _hidden = rt::hide_thrown();
        UniquePtrLocalLabel::destroy_2::<()>(this)
    }
}

impl rt::Destroy for UniquePtrLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLocalValue) {
        let _hidden = rt::hide_thrown();
        UniquePtrLocalValue::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>>) {
        unique_ptr::<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>) {
        unique_ptr::<BitFieldStructType, default_delete<BitFieldStructType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBlockAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockAllocator) { UniquePtrBlockAllocator::destroy_3(this) }
}

impl rt::Destroy for unique_ptr<BlockStatement, default_delete<BlockStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BlockStatement, default_delete<BlockStatement>>) {
        unique_ptr::<BlockStatement, default_delete<BlockStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<BreakStatement, default_delete<BreakStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<BreakStatement, default_delete<BreakStatement>>) {
        unique_ptr::<BreakStatement, default_delete<BreakStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Builtin, default_delete<Builtin>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Builtin, default_delete<Builtin>>) {
        unique_ptr::<Builtin, default_delete<Builtin>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CallExpression, default_delete<CallExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallExpression, default_delete<CallExpression>>) {
        unique_ptr::<CallExpression, default_delete<CallExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CallMethodExpression, default_delete<CallMethodExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CallMethodExpression, default_delete<CallMethodExpression>>) {
        unique_ptr::<CallMethodExpression, default_delete<CallMethodExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ClassBody, default_delete<ClassBody>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassBody, default_delete<ClassBody>>) {
        unique_ptr::<ClassBody, default_delete<ClassBody>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>>) {
        unique_ptr::<ClassDeclaration, default_delete<ClassDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ClassType, default_delete<ClassType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ClassType, default_delete<ClassType>>) {
        unique_ptr::<ClassType, default_delete<ClassType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>) {
        unique_ptr::<ConditionalExpression, default_delete<ConditionalExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>) {
        unique_ptr::<ConstDeclaration, default_delete<ConstDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ContinueStatement, default_delete<ContinueStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ContinueStatement, default_delete<ContinueStatement>>) {
        unique_ptr::<ContinueStatement, default_delete<ContinueStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>>) {
        unique_ptr::<CppIncludeDeclaration, default_delete<CppIncludeDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DebugStatement, default_delete<DebugStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DebugStatement, default_delete<DebugStatement>>) {
        unique_ptr::<DebugStatement, default_delete<DebugStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Declarable, default_delete<Declarable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Declarable, default_delete<Declarable>>) {
        unique_ptr::<Declarable, default_delete<Declarable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>) {
        unique_ptr::<DereferenceExpression, default_delete<DereferenceExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>) {
        unique_ptr::<ElementAccessExpression, default_delete<ElementAccessExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>) {
        unique_ptr::<ExpressionStatement, default_delete<ExpressionStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>>) {
        unique_ptr::<ExternConstDeclaration, default_delete<ExternConstDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternConstant, default_delete<ExternConstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternConstant, default_delete<ExternConstant>>) {
        unique_ptr::<ExternConstant, default_delete<ExternConstant>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternMacro, default_delete<ExternMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternMacro, default_delete<ExternMacro>>) {
        unique_ptr::<ExternMacro, default_delete<ExternMacro>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>>) {
        unique_ptr::<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>>) {
        unique_ptr::<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>>) {
        unique_ptr::<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>) {
        unique_ptr::<FieldAccessExpression, default_delete<FieldAccessExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>,
    ) {
        unique_ptr::<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>::destroy::<
            (),
            (),
            (),
        >(this)
    }
}

impl rt::Destroy for unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>>) {
        unique_ptr::<ForLoopStatement, default_delete<ForLoopStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<FunctionTypeExpression, default_delete<FunctionTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<FunctionTypeExpression, default_delete<FunctionTypeExpression>>) {
        unique_ptr::<FunctionTypeExpression, default_delete<FunctionTypeExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GenericCallable, default_delete<GenericCallable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericCallable, default_delete<GenericCallable>>) {
        unique_ptr::<GenericCallable, default_delete<GenericCallable>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>>) {
        unique_ptr::<GenericCallableDeclaration, default_delete<GenericCallableDeclaration>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<GenericType, default_delete<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericType, default_delete<GenericType>>) {
        unique_ptr::<GenericType, default_delete<GenericType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>>) {
        unique_ptr::<GenericTypeDeclaration, default_delete<GenericTypeDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<GlobalContext, default_delete<GlobalContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GlobalContext, default_delete<GlobalContext>>) {
        unique_ptr::<GlobalContext, default_delete<GlobalContext>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<GotoStatement, default_delete<GotoStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<GotoStatement, default_delete<GotoStatement>>) {
        unique_ptr::<GotoStatement, default_delete<GotoStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Identifier, default_delete<Identifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Identifier, default_delete<Identifier>>) {
        unique_ptr::<Identifier, default_delete<Identifier>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>>) {
        unique_ptr::<IdentifierExpression, default_delete<IdentifierExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IfStatement, default_delete<IfStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IfStatement, default_delete<IfStatement>>) {
        unique_ptr::<IfStatement, default_delete<IfStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>,
    ) {
        unique_ptr::<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>::destroy::<(), (), ()>(
            this,
        )
    }
}

impl rt::Destroy for unique_ptr<InstructionBase, default_delete<InstructionBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<InstructionBase, default_delete<InstructionBase>>) {
        unique_ptr::<InstructionBase, default_delete<InstructionBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>) {
        unique_ptr::<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Intrinsic, default_delete<Intrinsic>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Intrinsic, default_delete<Intrinsic>>) {
        unique_ptr::<Intrinsic, default_delete<Intrinsic>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>>) {
        unique_ptr::<IntrinsicCallExpression, default_delete<IntrinsicCallExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>>) {
        unique_ptr::<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>) {
        unique_ptr::<LogicalAndExpression, default_delete<LogicalAndExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>) {
        unique_ptr::<LogicalOrExpression, default_delete<LogicalOrExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Method, default_delete<Method>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Method, default_delete<Method>>) {
        unique_ptr::<Method, default_delete<Method>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Namespace, default_delete<Namespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Namespace, default_delete<Namespace>>) {
        unique_ptr::<Namespace, default_delete<Namespace>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamespaceConstant, default_delete<NamespaceConstant>>) {
        unique_ptr::<NamespaceConstant, default_delete<NamespaceConstant>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NamespaceDeclaration, default_delete<NamespaceDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NamespaceDeclaration, default_delete<NamespaceDeclaration>>) {
        unique_ptr::<NamespaceDeclaration, default_delete<NamespaceDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<NewExpression, default_delete<NewExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<NewExpression, default_delete<NewExpression>>) {
        unique_ptr::<NewExpression, default_delete<NewExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ParseResultHolderBase, default_delete<ParseResultHolderBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ParseResultHolderBase, default_delete<ParseResultHolderBase>>) {
        unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>) {
        unique_ptr::<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<ReturnStatement, default_delete<ReturnStatement>>) {
        unique_ptr::<ReturnStatement, default_delete<ReturnStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Rule, default_delete<Rule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Rule, default_delete<Rule>>) {
        unique_ptr::<Rule, default_delete<Rule>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<RuntimeFunction, default_delete<RuntimeFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<RuntimeFunction, default_delete<RuntimeFunction>>) {
        unique_ptr::<RuntimeFunction, default_delete<RuntimeFunction>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>>) {
        unique_ptr::<SpecializationDeclaration, default_delete<SpecializationDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<SpreadExpression, default_delete<SpreadExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<SpreadExpression, default_delete<SpreadExpression>>) {
        unique_ptr::<SpreadExpression, default_delete<SpreadExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StatementExpression, default_delete<StatementExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StatementExpression, default_delete<StatementExpression>>) {
        unique_ptr::<StatementExpression, default_delete<StatementExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>) {
        unique_ptr::<StringLiteralExpression, default_delete<StringLiteralExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StructDeclaration, default_delete<StructDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructDeclaration, default_delete<StructDeclaration>>) {
        unique_ptr::<StructDeclaration, default_delete<StructDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StructExpression, default_delete<StructExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructExpression, default_delete<StructExpression>>) {
        unique_ptr::<StructExpression, default_delete<StructExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<StructType, default_delete<StructType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<StructType, default_delete<StructType>>) {
        unique_ptr::<StructType, default_delete<StructType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Symbol, default_delete<Symbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Symbol, default_delete<Symbol>>) {
        unique_ptr::<Symbol, default_delete<Symbol>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<TailCallStatement, default_delete<TailCallStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TailCallStatement, default_delete<TailCallStatement>>) {
        unique_ptr::<TailCallStatement, default_delete<TailCallStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TopType, default_delete<TopType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TopType, default_delete<TopType>>) {
        unique_ptr::<TopType, default_delete<TopType>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>>) {
        unique_ptr::<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TorqueMacro, default_delete<TorqueMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueMacro, default_delete<TorqueMacro>>) {
        unique_ptr::<TorqueMacro, default_delete<TorqueMacro>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>) {
        unique_ptr::<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TryHandler, default_delete<TryHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TryHandler, default_delete<TryHandler>>) {
        unique_ptr::<TryHandler, default_delete<TryHandler>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>) {
        unique_ptr::<TryLabelExpression, default_delete<TryLabelExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<Type, default_delete<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<Type, default_delete<Type>>) {
        unique_ptr::<Type, default_delete<Type>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TypeAlias, default_delete<TypeAlias>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeAlias, default_delete<TypeAlias>>) {
        unique_ptr::<TypeAlias, default_delete<TypeAlias>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>) {
        unique_ptr::<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<TypeOracle, default_delete<TypeOracle>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<TypeOracle, default_delete<TypeOracle>>) {
        unique_ptr::<TypeOracle, default_delete<TypeOracle>>::destroy_2::<()>(this)
    }
}

impl rt::Destroy for unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>) {
        unique_ptr::<UnionTypeExpression, default_delete<UnionTypeExpression>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>>) {
        unique_ptr::<VarDeclarationStatement, default_delete<VarDeclarationStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for unique_ptr<WhileStatement, default_delete<WhileStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr<WhileStatement, default_delete<WhileStatement>>) {
        unique_ptr::<WhileStatement, default_delete<WhileStatement>>::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrArrayClassTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayClassTypeHashNode) { UniquePtrArrayClassTypeHashNode::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayMacro) { UniquePtrArrayMacro::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayClassTypeHashValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayClassTypeHashValueType) {
        UniquePtrArrayClassTypeHashValueType::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayDeclarable) { UniquePtrArrayDeclarable::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayExpression) { UniquePtrArrayExpression::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayField) { UniquePtrArrayField::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayField_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayField_2) { UniquePtrArrayField_2::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayValue) { UniquePtrArrayValue::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_2) {
        UniquePtrArrayStringHashValueType_2::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_6) {
        UniquePtrArrayStringHashValueType_6::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_7) {
        UniquePtrArrayStringHashValueType_7::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_8) {
        UniquePtrArrayStringHashValueType_8::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_11) {
        UniquePtrArrayStringHashValueType_11::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayStringHashValueType_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashValueType_13) {
        UniquePtrArrayStringHashValueType_13::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayTypeVector) { UniquePtrArrayTypeVector::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayTypeVector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayTypeVector_2) { UniquePtrArrayTypeVector_2::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayUsizeHashValueType_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayUsizeHashValueType_9) {
        UniquePtrArrayUsizeHashValueType_9::destroy(this)
    }
}

impl rt::Destroy for UniquePtrArrayCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayCallable) { UniquePtrArrayCallable::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayStringHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayStringHashNode) { UniquePtrArrayStringHashNode::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayBlockHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayBlockHashNode) { UniquePtrArrayBlockHashNode::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayBuiltinPointerType) { UniquePtrArrayBuiltinPointerType::destroy(this) }
}

impl rt::Destroy for UniquePtrArrayUnionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrArrayUnionType) { UniquePtrArrayUnionType::destroy(this) }
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_optional(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlags,
    __args_4: optional<*mut TypeExpression>,
    __args_5: *mut OptionalStringBasicString,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(p, *__args, __args_2, __args_3, __args_4, {
            OptionalStringBasicString::construct_move_optional_move(t.p(), __args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flags(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlags,
    __args_4: *mut TypeExpression,
    __args_5: *mut string,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            optional::<*mut TypeExpression>::from_v(__args_4),
            {
                *t.p() = OptionalStringBasicString::from_v(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t_optional(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: optional<*mut TypeExpression>,
    __args_5: nullopt_t,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            __args_4,
            {
                *t.p() = OptionalStringBasicString::from_nullopt_t(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flag(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: optional<*mut TypeExpression>,
    __args_5: *mut string,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            __args_4,
            {
                *t.p() = OptionalStringBasicString::from_v(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: *mut TypeExpression,
    __args_5: nullopt_t,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            optional::<*mut TypeExpression>::from_v(__args_4),
            {
                *t.p() = OptionalStringBasicString::from_nullopt_t(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flag_2(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: *mut TypeExpression,
    __args_5: *mut string,
) -> unique_ptr<AbstractTypeDeclaration, default_delete<AbstractTypeDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            AbstractTypeFlags::from_flag_abstract_type_flag(__args_3),
            optional::<*mut TypeExpression>::from_v(__args_4),
            {
                *t.p() = OptionalStringBasicString::from_v(__args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_assignment_expression_string(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut OptionalStringBasicString,
    __args_4: *mut *mut Expression,
) -> unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    rt::temp!(t, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;

        AssignmentExpression::construct_with_op(
            p,
            *__args,
            __args_2,
            {
                OptionalStringBasicString::construct_move_optional_move(t.p(), __args_3);
                t.live()
            },
            *__args_4,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_assignment_expression_identifier_expression(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut IdentifierExpression,
) -> unique_ptr<AssignmentExpression, default_delete<AssignmentExpression>> {
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;

        AssignmentExpression::construct(p, *__args, __args_2, __args_3 as *mut Expression);
        p
    })
}

#[inline]
pub unsafe fn make_unique_local_value(
    __args: *mut BindingsManager<LocalValue>,
    __args_2: *mut string,
    __args_3: *mut LocalValue,
) -> UniquePtrLocalValue {
    UniquePtrLocalValue::with_p({
        let p = rt::operator_new(size_of::<Binding<LocalValue>>()) as *mut Binding<LocalValue>;

        Binding::<LocalValue>::construct(p, __args, __args_2, __args_3);
        p
    })
}

#[inline]
pub unsafe fn make_unique_bit_field_struct_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
    __args_5: *mut OptionalStringBasicString,
) -> unique_ptr<BitFieldStructDeclaration, default_delete<BitFieldStructDeclaration>> {
    rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
    rt::temp!(t_2, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<BitFieldStructDeclaration>()) as *mut BitFieldStructDeclaration;

        BitFieldStructDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(__args_4);
                t.live()
            },
            {
                OptionalStringBasicString::construct_move_optional_move(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_block_statement(
    __args: *mut SourcePosition,
) -> unique_ptr<BlockStatement, default_delete<BlockStatement>> {
    rt::temp!(t, vector<*mut Statement, allocator<*mut Statement>>);
    rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, false, {
            *t_2.p() = vector::<*mut Statement, allocator<*mut Statement>>::new();
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_class_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: ClassFlags,
    __args_4: *mut TypeExpression,
    __args_5: *mut OptionalStringBasicString,
    __args_6: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    __args_7: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    __args_8: *mut InstanceTypeConstraints,
) -> unique_ptr<ClassDeclaration, default_delete<ClassDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, vector<*mut Declaration, allocator<*mut Declaration>>);
    rt::temp!(t_3, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<ClassDeclaration>()) as *mut ClassDeclaration;

        ClassDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                OptionalStringBasicString::construct_move_optional_move(t.p(), __args_5);
                t.live()
            },
            {
                *t_2.p() = vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(__args_6);
                t_2.live()
            },
            {
                *t_3.p() = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_const_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut IntrinsicCallExpression,
) -> unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()) as *mut ConstDeclaration,
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_extern_const_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut BasicTypeExpression,
    __args_4: *mut string,
) -> unique_ptr<ExternConstDeclaration, default_delete<ExternConstDeclaration>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<ExternConstDeclaration>()) as *mut ExternConstDeclaration,
        ExternConstDeclaration::new(*__args, __args_2, __args_3 as *mut TypeExpression, {
            *t_2.p() = string::new_move(__args_4);
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_external_builtin_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: bool,
    __args_4: *mut Identifier,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
) -> unique_ptr<ExternalBuiltinDeclaration, default_delete<ExternalBuiltinDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<ExternalBuiltinDeclaration>()) as *mut ExternalBuiltinDeclaration;

        ExternalBuiltinDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                *t.p() = ParameterList::new_move(__args_5);
                t.live()
            },
            *__args_6,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_external_macro_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut string,
    __args_4: *mut *mut Identifier,
    __args_5: *mut OptionalStringBasicString,
    __args_6: *mut ParameterList,
    __args_7: *mut *mut TypeExpression,
    __args_8: *mut LabelAndTypesVector,
) -> unique_ptr<ExternalMacroDeclaration, default_delete<ExternalMacroDeclaration>> {
    rt::temp!(t, string);
    rt::temp!(t_2, OptionalStringBasicString);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<ExternalMacroDeclaration>()) as *mut ExternalMacroDeclaration;

        ExternalMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            {
                *t.p() = string::new_move(__args_3);
                t.live()
            },
            *__args_4,
            {
                OptionalStringBasicString::construct_move_optional_move(t_2.p(), __args_5);
                t_2.live()
            },
            {
                *t_3.p() = ParameterList::new_move(__args_6);
                t_3.live()
            },
            *__args_7,
            {
                *t_4.p() = LabelAndTypesVector::new_move(__args_8);
                t_4.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_external_runtime_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut *mut TypeExpression,
) -> unique_ptr<ExternalRuntimeDeclaration, default_delete<ExternalRuntimeDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<ExternalRuntimeDeclaration>()) as *mut ExternalRuntimeDeclaration;

        ExternalRuntimeDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = ParameterList::new_move(__args_4);
                t.live()
            },
            *__args_5,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_for_loop_statement(
    __args: *mut SourcePosition,
    __args_2: optional<*mut Statement>,
    __args_3: optional<*mut Expression>,
    __args_4: optional<*mut Statement>,
    __args_5: *mut Statement,
) -> unique_ptr<ForLoopStatement, default_delete<ForLoopStatement>> {
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<ForLoopStatement>()) as *mut ForLoopStatement;

        ForLoopStatement::construct(p, *__args, __args_2, __args_3, __args_4, __args_5);
        p
    })
}

#[inline]
pub unsafe fn make_unique_goto_statement(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut vector<*mut Expression, allocator<*mut Expression>>,
) -> unique_ptr<GotoStatement, default_delete<GotoStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<GotoStatement>()) as *mut GotoStatement,
        GotoStatement::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier(
    __args: *mut SourcePosition,
    __args_2: *const i8,
) -> unique_ptr<Identifier, default_delete<Identifier>> {
    rt::temp!(t, string);
    rt::temp!(t_2, string);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<Identifier>()) as *mut Identifier,
        Identifier::new(*__args, {
            *t_2.p() = string::with_s(__args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier_expression_string(
    __args: *mut SourcePosition,
    __args_2: *mut vector<string, allocator<string>>,
    __args_3: *mut *mut Identifier,
) -> unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    rt::temp!(t, vector<string, allocator<string>>);
    rt::temp!(t_2, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    rt::temp!(t_3, vector<string, allocator<string>>);
    rt::temp!(t_4, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::with_namespace_qualification(
            *__args,
            {
                *t_3.p() = vector::<string, allocator<string>>::new_move(__args_2);
                t_3.live()
            },
            *__args_3,
            {
                *t_4.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new();
                t_4.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier_expression_identifier(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
) -> unique_ptr<IdentifierExpression, default_delete<IdentifierExpression>> {
    rt::temp!(t, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    rt::temp!(t_2, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new(*__args, __args_2, {
            *t_2.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new();
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_intrinsic_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut ParameterList,
    __args_4: *mut *mut TypeExpression,
) -> unique_ptr<IntrinsicDeclaration, default_delete<IntrinsicDeclaration>> {
    rt::temp!(t, ParameterList);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<IntrinsicDeclaration>()) as *mut IntrinsicDeclaration;

        IntrinsicDeclaration::construct(
            p,
            *__args,
            __args_2,
            {
                *t.p() = ParameterList::new_move(__args_3);
                t.live()
            },
            *__args_4,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_namespace(__args: *const i8) -> unique_ptr<Namespace, default_delete<Namespace>> {
    rt::temp!(t, string);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<Namespace>()) as *mut Namespace;

        Namespace::construct(p, {
            *t.p() = string::with_s(__args, rt::zeroed!(allocator<i8>));
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_new_expression(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut vector<NameAndExpression, allocator<NameAndExpression>>,
    __args_4: *mut bool,
) -> unique_ptr<NewExpression, default_delete<NewExpression>> {
    rt::temp!(t, vector<NameAndExpression, allocator<NameAndExpression>>);
    rt::temp!(t_2, vector<NameAndExpression, allocator<NameAndExpression>>);
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<NewExpression>()) as *mut NewExpression,
        NewExpression::new(
            *__args,
            __args_2,
            {
                *t_2.p() = vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(__args_3);
                t_2.live()
            },
            *__args_4,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_precomputed_type_expression(
    __args: *mut SourcePosition,
    __args_2: *mut ClassType,
) -> unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2 as *const Type),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_expression(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional::<*mut Expression>::from_v(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_intrinsic_call_expression(
    __args: *mut SourcePosition,
    __args_2: *mut IntrinsicCallExpression,
) -> unique_ptr<ReturnStatement, default_delete<ReturnStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional::<*mut Expression>::from_v_ptr::<IntrinsicCallExpression>(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_specialization_declaration_return_statement(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut *mut ReturnStatement,
) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    rt::temp!(t, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(__args_4);
                t.live()
            },
            {
                *t_2.p() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8 as *mut Statement,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_specialization_declaration_statement(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut *mut Statement,
) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>> {
    rt::temp!(t, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(__args_4);
                t.live()
            },
            {
                *t_2.p() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_builtin_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: bool,
    __args_4: *mut Identifier,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut bool,
    __args_8: *mut bool,
    __args_9: *mut OptionalStringBasicString,
    __args_10: *mut optional<*mut Statement>,
) -> unique_ptr<TorqueBuiltinDeclaration, default_delete<TorqueBuiltinDeclaration>> {
    rt::temp!(t, ParameterList);
    rt::temp!(t_2, OptionalStringBasicString);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<TorqueBuiltinDeclaration>()) as *mut TorqueBuiltinDeclaration;

        TorqueBuiltinDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                *t.p() = ParameterList::new_move(__args_5);
                t.live()
            },
            *__args_6,
            *__args_7,
            *__args_8,
            {
                OptionalStringBasicString::construct_move_optional_move(t_2.p(), __args_9);
                t_2.live()
            },
            *__args_10,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_macro_declaration_optional(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut OptionalStringBasicString,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut optional<*mut Statement>,
) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                OptionalStringBasicString::construct_move_optional_move(t.p(), __args_4);
                t.live()
            },
            {
                *t_2.p() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
            *__args_9,
            *__args_10,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_macro_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut OptionalStringBasicString,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut *mut Statement,
) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>> {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, LabelAndTypesVector);
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                OptionalStringBasicString::construct_move_optional_move(t.p(), __args_4);
                t.live()
            },
            {
                *t_2.p() = ParameterList::new_move(__args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = LabelAndTypesVector::new_move(__args_7);
                t_3.live()
            },
            *__args_8,
            *__args_9,
            optional::<*mut Statement>::from_v(*__args_10),
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_handler_block_statement(
    __args: *mut SourcePosition,
    __args_2: HandlerKind,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut BlockStatement,
) -> unique_ptr<TryHandler, default_delete<TryHandler>> {
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<TryHandler>()) as *mut TryHandler;

        TryHandler::construct(p, *__args, __args_2, __args_3, __args_4, __args_5 as *mut Statement);
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_handler_statement(
    __args: *mut SourcePosition,
    __args_2: HandlerKind,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut Statement,
) -> unique_ptr<TryHandler, default_delete<TryHandler>> {
    unique_ptr::with_p({
        let p = rt::operator_new(size_of::<TryHandler>()) as *mut TryHandler;

        TryHandler::construct(p, *__args, __args_2, __args_3, __args_4, __args_5);
        p
    })
}

#[inline]
pub unsafe fn make_unique_try_label_expression(
    __args: *mut SourcePosition,
    __args_2: *mut StatementExpression,
    __args_3: *mut TryHandler,
) -> unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<TryLabelExpression>()) as *mut TryLabelExpression,
        TryLabelExpression::new(*__args, __args_2 as *mut Expression, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_union_type_expression(
    __args: *mut SourcePosition,
    __args_2: *mut BasicTypeExpression,
    __args_3: *mut BasicTypeExpression,
) -> unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<UnionTypeExpression>()) as *mut UnionTypeExpression,
        UnionTypeExpression::new(*__args, __args_2 as *mut TypeExpression, __args_3 as *mut TypeExpression),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_nullopt_t(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: nullopt_t,
    __args_5: *mut Expression,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional::<*mut TypeExpression>::from_nullopt_t_nullopt_t(__args_4),
            optional::<*mut Expression>::from_v(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_type_expression_optional(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: optional<*mut TypeExpression>,
    __args_5: *mut Expression,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            optional::<*mut Expression>::from_v(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_type_expression(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut TypeExpression,
    __args_5: *mut Expression,
) -> unique_ptr<VarDeclarationStatement, default_delete<VarDeclarationStatement>> {
    unique_ptr::with_p(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional::<*mut TypeExpression>::from_v(__args_4),
            optional::<*mut Expression>::from_v(__args_5),
        ),
    ))
}

impl __temporary_buffer_deleter<*const ExternMacro> {
    #[inline]
    pub unsafe fn call_extern_macro(this: *mut Self, __ptr: *mut *const ExternMacro) {
        __libcpp_deallocate_unsized(__ptr, align_of::<*const ExternMacro>());
    }
}

#[inline]
pub unsafe fn __allocate_unique_temporary_buffer(
    mut __count: isize,
) -> unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>> {
    let mut ptr: *mut *const ExternMacro = std::ptr::null_mut::<*const ExternMacro>();
    let max_count =
        ((!0isize ^ (1 << (size_of::<isize>() * 8 - 1))) as usize / size_of::<*const ExternMacro>()) as isize;
    if __count > max_count {
        __count = max_count;
    }
    while __count > 0 {
        if __is_overaligned_for_new(align_of::<*const ExternMacro>()) {
            let al: align_val_t = align_of::<*const ExternMacro>();
            ptr = rt::operator_new_aligned_nothrow((__count as usize).wrapping_mul(size_of::<*const ExternMacro>()), al)
                as *mut *const ExternMacro;
        } else {
            ptr = rt::operator_new_nothrow((__count as usize).wrapping_mul(size_of::<*const ExternMacro>()))
                as *mut *const ExternMacro;
        }
        if !ptr.is_null() {
            break;
        }
        __count /= 2;
    }
    <unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>>::with_p_move(
        ptr,
        __temporary_buffer_deleter::<*const ExternMacro>::with_count(__count),
    )
}
