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
use crate::lib::hash_table::{HashNodeIdentifier, HashNodeInstanceTypeTree, __hash_node, __hash_node_destructor};
use crate::lib::iterator::{ReverseIteratorString_2, __wrap_iter, ne_ptr___wrap_iter};
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::map::MapJsonValue;
use crate::lib::memory::{
    AllocationGuardBlock, AllocationGuardLocationReference, AllocatorDestroyRangeReverseInstruction,
    AllocatorDestroyRangeReverseStringBasicString, AllocatorDestroyRangeReverseStringPairJsonValue_2,
    AllocatorDestroyRangeReverseStringPairString, AllocatorStringHashValueTypeHashNodeDeclarable,
    AllocatorStringHashValueTypeHashNodeString, AllocatorStringValueTypeTreeNodeAnnotationParameter,
    AllocatorStringValueTypeTreeNodeExternMacro, AllocatorStringValueTypeTreeNodeStringBasicStringConst,
    AllocatorStringValueTypeTreeNodeStringMapSourcePosition, AllocatorTraitsBlockListNode,
    AllocatorTraitsLocationReference, AllocatorTraitsStringBasicString, SHARED_WEAK_COUNT_TYPE_INFO,
    SharedPtrEmplaceVtable, SharedPtrEmplaceVtable_2, UniquePtrAbstractType, UniquePtrAbstractTypeDeclaration,
    UniquePtrAggregateType, UniquePtrAssertStatement, UniquePtrAssignmentExpression,
    UniquePtrAssumeTypeImpossibleExpression, UniquePtrAstNode, UniquePtrBasicString_11, UniquePtrBasicString_13,
    UniquePtrBasicString_2, UniquePtrBasicString_6, UniquePtrBasicString_7, UniquePtrBasicString_8,
    UniquePtrBasicTypeExpression, UniquePtrBitFieldStructDeclaration, UniquePtrBitFieldStructType,
    UniquePtrBlockPtrHashNode, UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray, UniquePtrBlockPtrPtr,
    UniquePtrBlockStatement, UniquePtrBreakStatement, UniquePtrBuiltin, UniquePtrBuiltinPointerTypeHashNode,
    UniquePtrBuiltinPointerTypeHashNodePtrHashNodeBasePtrArray, UniquePtrCallExpression, UniquePtrCallMethodExpression,
    UniquePtrCallable, UniquePtrClassBody, UniquePtrClassDeclaration, UniquePtrClassType,
    UniquePtrClassTypePtrHashNode, UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray,
    UniquePtrClassTypePtrHashValueTypeHashNode, UniquePtrConditionalExpression, UniquePtrConstDeclaration,
    UniquePtrContinueStatement, UniquePtrCppInclude, UniquePtrCppIncludeDeclaration, UniquePtrDebugStatement,
    UniquePtrDeclarable, UniquePtrDeclarablePtrHashValueTypeHashNode, UniquePtrDefinitionLocation,
    UniquePtrDereferenceExpression, UniquePtrElementAccessExpression, UniquePtrExpression,
    UniquePtrExpressionStatement, UniquePtrExternConstDeclaration, UniquePtrExternConstant, UniquePtrExternMacro,
    UniquePtrExternMacroPtr, UniquePtrExternMacroPtrValueTypeTreeNode, UniquePtrExternalBuiltinDeclaration,
    UniquePtrExternalMacroDeclaration, UniquePtrExternalRuntimeDeclaration, UniquePtrField,
    UniquePtrFieldAccessExpression, UniquePtrFloatingPointLiteralExpression, UniquePtrFnValueTypeTreeNode,
    UniquePtrForLoopStatement, UniquePtrFunctionTypeExpression, UniquePtrGenericCallable,
    UniquePtrGenericCallableDeclaration, UniquePtrGenericType, UniquePtrGenericTypeDeclaration, UniquePtrGlobalContext,
    UniquePtrGotoStatement, UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayClassType,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayDeclarable,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField_2,
    UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayValue, UniquePtrI32ValueTypeTreeNodeInstanceTypeTree,
    UniquePtrIdentifier, UniquePtrIdentifierExpression, UniquePtrIfStatement, UniquePtrIncrementDecrementExpression,
    UniquePtrInstanceTypeTree, UniquePtrInstanceTypeTreePtrValueTypeTreeNode, UniquePtrInstructionBase,
    UniquePtrIntegerLiteralExpression, UniquePtrIntrinsic, UniquePtrIntrinsicCallExpression,
    UniquePtrIntrinsicDeclaration, UniquePtrItem, UniquePtrJsonArray, UniquePtrJsonObject, UniquePtrLocalLabel,
    UniquePtrLocalValue, UniquePtrLogicalAndExpression, UniquePtrLogicalOrExpression, UniquePtrMacroPtrHashNode,
    UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray, UniquePtrMethod, UniquePtrNamespace, UniquePtrNamespaceConstant,
    UniquePtrNamespaceDeclaration, UniquePtrNewExpression, UniquePtrParseResultHolderBase,
    UniquePtrPrecomputedTypeExpression, UniquePtrReturnStatement, UniquePtrRule, UniquePtrRuntimeFunction,
    UniquePtrSourceIdTreeNode, UniquePtrSourceIdValueTypeTreeNodeDeclarable,
    UniquePtrSourceIdValueTypeTreeNodePerFileStreams, UniquePtrSourceIdValueTypeTreeNodePublishDiagnosticsNotification,
    UniquePtrSourceIdValueTypeTreeNodeSourceId, UniquePtrSourceIdValueTypeTreeNodeSourcePosition,
    UniquePtrSpecializationDeclaration, UniquePtrSpreadExpression, UniquePtrStatementExpression,
    UniquePtrStringHashNodePtrHashNodeBasePtrArray, UniquePtrStringHashValueTypeHashNodeBool,
    UniquePtrStringHashValueTypeHashNodeDeclarable, UniquePtrStringHashValueTypeHashNodeLocalLabel,
    UniquePtrStringHashValueTypeHashNodeLocalValue, UniquePtrStringHashValueTypeHashNodeUsize,
    UniquePtrStringLiteralExpression, UniquePtrStringValueTypeTreeNodeAggregateType,
    UniquePtrStringValueTypeTreeNodeAnnotationParameter, UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration,
    UniquePtrStringValueTypeTreeNodeClassType, UniquePtrStringValueTypeTreeNodeExternMacro,
    UniquePtrStringValueTypeTreeNodeJsonObject, UniquePtrStringValueTypeTreeNodeJsonValue,
    UniquePtrStringValueTypeTreeNodeLocalValue, UniquePtrStringValueTypeTreeNodeSourceId,
    UniquePtrStringValueTypeTreeNodeSourcePosition, UniquePtrStringValueTypeTreeNodeStringMapSourcePosition,
    UniquePtrStringValueTypeTreeNodeSymbol, UniquePtrStringValueTypeTreeNodeVisitResult, UniquePtrStructDeclaration,
    UniquePtrStructExpression, UniquePtrStructType, UniquePtrSymbol, UniquePtrTailCallStatement, UniquePtrTopType,
    UniquePtrTorqueBuiltinDeclaration, UniquePtrTorqueMacro, UniquePtrTorqueMacroDeclaration,
    UniquePtrTorqueMacroPtrPairTreeNode, UniquePtrTryHandler, UniquePtrTryLabelExpression, UniquePtrType,
    UniquePtrTypeAlias, UniquePtrTypeAliasDeclaration, UniquePtrTypeOracle, UniquePtrTypePtrTreeNodeTreeDeleter,
    UniquePtrTypePtrTreeNodeType, UniquePtrTypePtrVectorHashValueTypeHashNodeCallable,
    UniquePtrTypePtrVectorHashValueTypeHashNodeType, UniquePtrUnionTypeExpression, UniquePtrUnionTypeHashNode,
    UniquePtrUnionTypeHashNodePtrHashNodeBasePtrArray, UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9,
    UniquePtrValuePtrHashValueTypeHashNode, UniquePtrVarDeclarationStatement,
    UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray,
    UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray_2, UniquePtrWhileStatement, __allocation_result,
    __allocator_destroy, __allocator_destroy_pair_ptr, __destruct_n, __shared_weak_count, __temp_value,
    __temporary_buffer_deleter, allocator, allocator_traits, default_delete, pointer_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::new::{__is_overaligned_for_new, align_val_t};
use crate::lib::optional::{OptionalStringBasicString, OptionalTypePtrStack, nullopt_t, optional};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeNodeSourceIdSet, TreeTreeDeleterTypeLess, __tree_node, __tree_node_destructor};
use crate::lib::tuple::{tuple, tuple_5};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{
    PairStringBasicStringConstAnnotationParameter, PairStringBasicStringConstBool,
    PairStringBasicStringConstDeclarable, PairStringBasicStringConstExternMacro, PairStringBasicStringConstJsonValue,
    PairStringBasicStringConstStringBasicStringConst, PairStringBasicStringConstStringMapSourcePosition,
    PairStringBasicStringConstUsize, PairUsizePairConstItem, __exception_guard_exceptions, __make_exception_guard,
    pair, piecewise_construct_t,
};
use crate::lib::vector::{
    VectorBitFieldDeclaration, VectorClassFieldExpression, VectorDeclarationPtrAllocator,
    VectorExpressionPtrAllocator_2, VectorJsonValue_2, VectorLabelAndTypes, VectorNameAndExpression,
    VectorStatementPtrAllocator_2, VectorStringAllocator, VectorTypeExpression, VectorTypePtrAllocator,
};
use crate::opaque::{
    HashValueTypeDeclarable, HashValueTypeStringString, ValueTypeAnnotationParameter, ValueTypeExternMacro,
    ValueTypeStringBasicStringConst, ValueTypeStringMapSourcePosition,
};
use crate::src::base::flags::Flags;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AbstractTypeDeclarationVtable, AssertStatement, AssertStatementVtable,
    AssignmentExpression, AssignmentExpressionVtable, AssumeTypeImpossibleExpression,
    AssumeTypeImpossibleExpressionVtable, AstNode, AstNodeVtable, BasicTypeExpression, BasicTypeExpressionVtable,
    BitFieldStructDeclaration, BitFieldStructDeclarationVtable, BlockStatement, BlockStatementVtable, BreakStatement,
    BreakStatementVtable, CallExpression, CallExpressionVtable, CallMethodExpression, CallMethodExpressionVtable,
    ClassBody, ClassBodyVtable, ClassDeclaration, ClassDeclarationVtable, ConditionalExpression,
    ConditionalExpressionVtable, ConstDeclaration, ConstDeclarationVtable, ContinueStatement, ContinueStatementVtable,
    CppIncludeDeclaration, CppIncludeDeclarationVtable, DebugStatement, DebugStatementVtable, DereferenceExpression,
    DereferenceExpressionVtable, ElementAccessExpression, ElementAccessExpressionVtable, EnumDescriptionEntry,
    Expression, ExpressionStatement, ExpressionStatementVtable, ExternConstDeclaration, ExternConstDeclarationVtable,
    ExternalBuiltinDeclaration, ExternalBuiltinDeclarationVtable, ExternalMacroDeclaration,
    ExternalMacroDeclarationVtable, ExternalRuntimeDeclaration, ExternalRuntimeDeclarationVtable,
    FieldAccessExpression, FieldAccessExpressionVtable, FloatingPointLiteralExpression,
    FloatingPointLiteralExpressionVtable, ForLoopStatement, ForLoopStatementVtable, FunctionTypeExpression,
    FunctionTypeExpressionVtable, GenericCallableDeclaration, GenericCallableDeclarationVtable, GenericTypeDeclaration,
    GenericTypeDeclarationVtable, GotoStatement, GotoStatementVtable, HandlerKind, Identifier, IdentifierExpression,
    IdentifierExpressionVtable, IdentifierVtable, IfStatement, IfStatementVtable, IncludeSelector,
    IncrementDecrementExpression, IncrementDecrementExpressionVtable, InstanceTypeConstraints,
    IntegerLiteralExpression, IntegerLiteralExpressionVtable, IntrinsicCallExpression, IntrinsicCallExpressionVtable,
    IntrinsicDeclaration, IntrinsicDeclarationVtable, LogicalAndExpression, LogicalAndExpressionVtable,
    LogicalOrExpression, LogicalOrExpressionVtable, NamespaceDeclaration, NamespaceDeclarationVtable, NewExpression,
    NewExpressionVtable, ParameterList, PrecomputedTypeExpression, PrecomputedTypeExpressionVtable, ReturnStatement,
    ReturnStatementVtable, SpecializationDeclaration, SpecializationDeclarationVtable, SpreadExpression,
    SpreadExpressionVtable, Statement, StatementExpression, StatementExpressionVtable, StringLiteralExpression,
    StringLiteralExpressionVtable, StructDeclaration, StructDeclarationVtable, StructExpression,
    StructExpressionVtable, TailCallStatement, TailCallStatementVtable, TorqueBuiltinDeclaration,
    TorqueBuiltinDeclarationVtable, TorqueMacroDeclaration, TorqueMacroDeclarationVtable, TryHandler, TryHandlerVtable,
    TryLabelExpression, TryLabelExpressionVtable, TypeAliasDeclaration, TypeAliasDeclarationVtable, TypeExpression,
    UnionTypeExpression, UnionTypeExpressionVtable, VarDeclarationStatement, VarDeclarationStatementVtable,
    WhileStatement, WhileStatementVtable,
};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag};
use crate::src::torque::copies::lib::new::__libcpp_deallocate_unsized;
use crate::src::torque::cpp_builder::{File, FunctionParameter, IncludeGuardScope};
use crate::src::torque::declarable::{
    Builtin, BuiltinVtable, Callable, Declarable, DeclarableVtable, ExternConstant, ExternConstantVtable, ExternMacro,
    ExternMacroVtable, GenericCallable, GenericCallableVtable, GenericType, GenericTypeVtable, Intrinsic,
    IntrinsicVtable, Method, MethodVtable, Namespace, NamespaceConstant, NamespaceConstantVtable, NamespaceVtable,
    RuntimeFunction, RuntimeFunctionVtable, TorqueMacro, TorqueMacroVtable, TypeAlias, TypeAliasVtable,
};
use crate::src::torque::earley_parser::{ParseResultHolderBase, ParseResultHolderBaseVtable};
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocalValue, LocationReference};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{Instruction, InstructionBase, InstructionBaseVtable};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{
    AbstractType, AbstractTypeVtable, AggregateType, AggregateTypeVtable, BitFieldStructType, BitFieldStructTypeVtable,
    ClassType, ClassTypeVtable, ObjectSlotKind, StructType, StructTypeVtable, TopType, TopTypeVtable, Type, TypeVtable,
};

#[inline]
pub unsafe fn __allocate_at_least(
    __alloc: *mut allocator<ObjectSlotKind>,
    __n: usize,
) -> __allocation_result<*mut ObjectSlotKind> {
    __allocation_result::<*mut ObjectSlotKind>::new(allocator::<ObjectSlotKind>::allocate_3(__alloc, __n), __n)
}

impl AllocationGuardBlock {
    #[inline]
    pub unsafe fn construct_block(this: *mut Self, __alloc: allocator<__list_node<Block>>, __n: usize) {
        (*this).__n = __n;
        (*this).__ptr = AllocatorTraitsBlockListNode::allocate_allocator_ref_2(&raw mut (*this).__alloc, (*this).__n);
    }
}

impl AllocationGuardLocationReference {
    #[inline]
    pub unsafe fn construct_location_reference(this: *mut Self, __alloc: allocator<LocationReference>, __n: usize) {
        _ = allocator::<SharedPtrEmplaceVtable<LocationReference>>::new::<LocationReference>(__alloc);
        (*this).__n = __n;
        (*this).__ptr =
            AllocatorTraitsLocationReference::allocate_allocator_ref_2(&raw mut (*this).__alloc, (*this).__n);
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
    pub unsafe fn construct_type(p1: allocator<*const Type>, __p: *mut *const Type) { __construct_at_type(__p); }
}

impl allocator_traits<allocator<HashNodeInstanceTypeTree>> {
    #[inline]
    pub unsafe fn construct_class_type(
        p1: allocator<HashNodeInstanceTypeTree>,
        __p: *mut pair<*const ClassType, *mut InstanceTypeTree>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const *const ClassType>,
        __args_5: tuple_5,
    ) {
        __construct_at_class_type(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<HashNodeIdentifier>> {
    #[inline]
    pub unsafe fn construct_expression_expression_ptr_move_tuple(
        p1: allocator<HashNodeIdentifier>,
        __p: *mut pair<*const Expression, *const Identifier>,
        __args: piecewise_construct_t,
        __args_4: tuple<*mut *const Expression>,
        __args_5: tuple_5,
    ) {
        __construct_at_expression_ptr_move_tuple(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_expression_expression_ptr_tuple(
        p1: allocator<HashNodeIdentifier>,
        __p: *mut pair<*const Expression, *const Identifier>,
        __args: piecewise_construct_t,
        __args_4: tuple<*const *const Expression>,
        __args_5: tuple_5,
    ) {
        __construct_at_expression_ptr_tuple(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeStringBasicStringConst> {
    #[inline]
    pub unsafe fn construct_string(
        p1: AllocatorStringValueTypeTreeNodeStringBasicStringConst,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
        __args: *mut basic_string<i8>,
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_string(__p, __args, __args_4);
    }
}

impl AllocatorTraitsStringBasicString {
    #[inline]
    pub unsafe fn construct_i8(p1: allocator<basic_string<i8>>, __p: *mut basic_string<i8>) {
        __construct_at_string_ptr_string(__p);
    }

    #[inline]
    pub unsafe fn construct_string_basic_string_string_view(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: basic_string_view<i8, CharTraitsI8>,
    ) {
        __construct_at_string_ptr_string_view(__p, __args);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeStringMapSourcePosition> {
    #[inline]
    pub unsafe fn destroy_string_pair_string(
        p1: AllocatorStringValueTypeTreeNodeStringMapSourcePosition,
        __p: *mut PairStringBasicStringConstStringMapSourcePosition,
    ) {
        __destroy_at_string_pair(__p);
    }
}

impl allocator_traits<AllocatorStringValueTypeTreeNodeAnnotationParameter> {
    #[inline]
    pub unsafe fn destroy_string_pair_annotation_parameter(
        p1: AllocatorStringValueTypeTreeNodeAnnotationParameter,
        __p: *mut PairStringBasicStringConstAnnotationParameter,
    ) {
        __destroy_at_string_pair_2(__p);
    }
}

impl allocator_traits<allocator<PairUsizePairConstItem>> {
    #[inline]
    pub unsafe fn destroy_usize(p1: allocator<PairUsizePairConstItem>, __p: *mut PairUsizePairConstItem) {
        __destroy_at_usize(__p);
    }
}

impl allocator_traits<allocator<VectorStringAllocator>> {
    #[inline]
    pub unsafe fn destroy_string_vector(p1: allocator<VectorStringAllocator>, __p: *mut VectorStringAllocator) {
        __destroy_at_string_vector(__p);
    }
}

impl allocator_traits<allocator<VectorDeclarationPtrAllocator>> {
    #[inline]
    pub unsafe fn destroy_declaration(
        p1: allocator<VectorDeclarationPtrAllocator>,
        __p: *mut VectorDeclarationPtrAllocator,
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
pub unsafe fn construct_at_type_ptr_ptr(__location: *mut *const Type) -> *mut *const Type {
    rt::new_at(__location, std::ptr::null::<Type>())
}

#[inline]
pub unsafe fn construct_at_string___hash_value_type___hash_node_allocator_ref(
    __location: *mut __hash_node<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst>,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeString,
    __args_4: *const PairStringBasicStringConstStringBasicStringConst,
) -> *mut __hash_node<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst> {
    __hash_node::<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst>::construct_i8(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_block(
    __location: *mut __list_node<Block>,
    __args: *mut __list_node_base<Block>,
    __args_3: *mut __list_node_base<Block>,
) -> *mut __list_node<Block> {
    rt::new_at(__location, __list_node::<Block>::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_string_pair(
    __location: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    __args: AllocatorStringValueTypeTreeNodeStringBasicStringConst,
    __args_3: *const PairStringBasicStringConstStringBasicStringConst,
) -> *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
    __tree_node::<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>::construct_string___value_type(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_move_tuple(
    __location: *mut PairStringBasicStringConstBool,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstBool {
    PairStringBasicStringConstBool::construct_with_pc_bool(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *mut basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_string_string(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_string_tuple(
    __location: *mut PairStringBasicStringConstUsize,
    __args: piecewise_construct_t,
    __args_3: tuple<*const basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstUsize {
    PairStringBasicStringConstUsize::construct_with_pc_string_3(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_type_ptr_vector_tuple(
    __location: *mut pair<VectorTypePtrAllocator, *mut Callable>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const VectorTypePtrAllocator>,
    __args_4: tuple_5,
) -> *mut pair<VectorTypePtrAllocator, *mut Callable> {
    pair::<VectorTypePtrAllocator, *mut Callable>::construct_with_pc_tuple_9::<*const VectorTypePtrAllocator>(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_class_type(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const *const ClassType>,
    __args_4: tuple_5,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    rt::new_at(__location, pair::<*const ClassType, *mut InstanceTypeTree>::with_pc(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_expression_ptr_move_tuple(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut *const Expression>,
    __args_4: tuple_5,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(__location, pair::<*const Expression, *const Identifier>::with_pc_ptr_move(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_expression_ptr_tuple(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const *const Expression>,
    __args_4: tuple_5,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(__location, pair::<*const Expression, *const Identifier>::with_pc_ptr(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_source_position(
    __location: *mut pair<SourcePosition, SourcePosition>,
    __args: *mut SourcePosition,
    __args_3: *mut SourcePosition,
) -> *mut pair<SourcePosition, SourcePosition> {
    rt::new_at(__location, pair::<SourcePosition, SourcePosition>::with_u1_8(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_string_ptr_string(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    <basic_string<i8>>::construct(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_string_ptr_string_view(
    __location: *mut basic_string<i8>,
    __args: basic_string_view<i8, CharTraitsI8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::construct_with_t(__location, __args, rt::zeroed!(allocator<i8>));
    __location
}

#[inline]
pub unsafe fn construct_at_str(
    __location: *mut Binding<LocalLabel>,
    __args: *mut BindingsManager<LocalLabel>,
    __args_3: *const i8,
    __args_4: *mut LocalLabel,
) -> *mut Binding<LocalLabel> {
    rt::temp!(t, basic_string<i8>);
    Binding::<LocalLabel>::construct(
        __location,
        __args,
        {
            <basic_string<i8>>::construct_with_s(t.p(), __args_3, rt::zeroed!(allocator<i8>));
            t.live()
        },
        __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_usize(
    __location: *mut Block,
    __args: *mut ControlFlowGraph,
    __args_3: usize,
    __args_4: *mut OptionalTypePtrStack,
    __args_5: *mut bool,
) -> *mut Block {
    rt::temp!(t, OptionalTypePtrStack);
    Block::construct(
        __location,
        __args,
        __args_3,
        {
            OptionalTypePtrStack::construct_move_optional_move_3(t.p(), __args_4);
            t.live()
        },
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_string_ref(
    __location: *mut EnumDescriptionEntry,
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> *mut EnumDescriptionEntry {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    EnumDescriptionEntry::construct(
        __location,
        {
            <basic_string<i8>>::construct_move(t.p(), __args);
            t.live()
        },
        {
            <basic_string<i8>>::construct_copy(t_2.p(), __args_3);
            t_2.live()
        },
    );
    __location
}

#[inline]
pub unsafe fn construct_at_string_basic_string_function_parameter(
    __location: *mut FunctionParameter,
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut basic_string<i8>,
) -> *mut FunctionParameter {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    FunctionParameter::construct(
        __location,
        {
            <basic_string<i8>>::construct_move(t.p(), __args);
            t.live()
        },
        {
            <basic_string<i8>>::construct_move(t_2.p(), __args_3);
            t_2.live()
        },
        {
            <basic_string<i8>>::construct_move(t_3.p(), __args_4);
            t_3.live()
        },
    );
    __location
}

#[inline]
pub unsafe fn construct_at_string_basic_string_include_guard_scope(
    __location: *mut IncludeGuardScope,
    __args: *mut File,
    __args_3: *mut basic_string<i8>,
) -> *mut IncludeGuardScope {
    rt::temp!(t, basic_string<i8>);
    IncludeGuardScope::construct(__location, __args, {
        <basic_string<i8>>::construct_move(t.p(), __args_3);
        t.live()
    });
    __location
}

#[inline]
pub unsafe fn __construct_at_callable(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    construct_at_callable(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_type(__location: *mut *const Type) -> *mut *const Type {
    construct_at_type_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_string___hash_value_type___hash_node_allocator_ref(
    __location: *mut __hash_node<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst>,
    __args: usize,
    __args_3: AllocatorStringHashValueTypeHashNodeString,
    __args_4: *const PairStringBasicStringConstStringBasicStringConst,
) -> *mut __hash_node<HashValueTypeStringString, PairStringBasicStringConstStringBasicStringConst> {
    construct_at_string___hash_value_type___hash_node_allocator_ref(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_pair(
    __location: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
    __args: AllocatorStringValueTypeTreeNodeStringBasicStringConst,
    __args_3: *const PairStringBasicStringConstStringBasicStringConst,
) -> *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
    construct_at_string_pair(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string(
    __location: *mut PairStringBasicStringConstStringBasicStringConst,
    __args: *mut basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    construct_at_string(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_string_tuple(
    __location: *mut PairStringBasicStringConstUsize,
    __args: piecewise_construct_t,
    __args_3: tuple<*const basic_string<i8>>,
    __args_4: tuple_5,
) -> *mut PairStringBasicStringConstUsize {
    construct_at_string_tuple(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_class_type(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const *const ClassType>,
    __args_4: tuple_5,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    construct_at_class_type(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_expression_ptr_move_tuple(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: tuple<*mut *const Expression>,
    __args_4: tuple_5,
) -> *mut pair<*const Expression, *const Identifier> {
    construct_at_expression_ptr_move_tuple(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_expression_ptr_tuple(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: tuple<*const *const Expression>,
    __args_4: tuple_5,
) -> *mut pair<*const Expression, *const Identifier> {
    construct_at_expression_ptr_tuple(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_string(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    construct_at_string_ptr_string(__location)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_string_view(
    __location: *mut basic_string<i8>,
    __args: basic_string_view<i8, CharTraitsI8>,
) -> *mut basic_string<i8> {
    construct_at_string_ptr_string_view(__location, __args)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_usize(__loc: *mut PairUsizePairConstItem) { PairUsizePairConstItem::destroy_item(__loc); }

#[inline]
pub unsafe fn __destroy_at_string_pair(__loc: *mut PairStringBasicStringConstStringMapSourcePosition) {
    PairStringBasicStringConstStringMapSourcePosition::destroy_string_map(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_pair_2(__loc: *mut PairStringBasicStringConstAnnotationParameter) {
    PairStringBasicStringConstAnnotationParameter::destroy_annotation_parameter(__loc);
}

#[inline]
pub unsafe fn __destroy_at_string_vector(__loc: *mut VectorStringAllocator) { VectorStringAllocator::destroy_8(__loc); }

#[inline]
pub unsafe fn __destroy_at_declaration(__loc: *mut VectorDeclarationPtrAllocator) {
    VectorDeclarationPtrAllocator::destroy_3(__loc);
}

impl SharedPtrEmplaceVtable<LocationReference> {
    #[inline]
    pub unsafe fn construct_location_reference(
        this: *mut Self,
        __a: allocator<LocationReference>,
        __args: *const LocationReference,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);

        (*this).base.base.vptr = &raw const SHARED_PTR_EMPLACE_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<LocationReference>>::construct_allocator_ref_10::<
            LocationReference,
            *const LocationReference,
        >(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak_location_reference(this: *mut Self) {
        let mut tmp: allocator<SharedPtrEmplaceVtable<LocationReference>> = allocator::<
            SharedPtrEmplaceVtable<LocationReference>,
        >::new::<LocationReference>(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData },
        );
        AllocatorTraitsLocationReference::deallocate_allocator_ref(
            &raw mut tmp,
            pointer_traits::<*mut SharedPtrEmplaceVtable<LocationReference>>::pointer_to(this),
            1,
        );
    }
}

unsafe extern "C" fn shared_ptr_emplace_vtable_destroy(p0: *mut SharedPtrEmplaceVtable<LocationReference>) {
    SharedPtrEmplaceVtable::<LocationReference>::destroy(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable_delete(p0: *mut SharedPtrEmplaceVtable<LocationReference>) {
    SharedPtrEmplaceVtable::<LocationReference>::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared(p0: *mut SharedPtrEmplaceVtable<LocationReference>) {
    SharedPtrEmplaceVtable::<LocationReference>::__on_zero_shared(p0)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___get_deleter(
    p0: *const SharedPtrEmplaceVtable<LocationReference>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn shared_ptr_emplace_vtable___on_zero_shared_weak(
    p0: *mut SharedPtrEmplaceVtable<LocationReference>,
) {
    SharedPtrEmplaceVtable::<LocationReference>::__on_zero_shared_weak_location_reference(p0)
}
pub static SHARED_PTR_EMPLACE_VTABLE: rt::Const<(rt::VTable<SharedPtrEmplaceVtable_2<LocationReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SHARED_PTR_EMPLACE_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SharedPtrEmplaceVtable_2::<LocationReference> {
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
        __cntrl: *mut SharedPtrEmplaceVtable<LocationReference>,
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
//

pub unsafe fn __allocate_shared_impl(
    __alloc: allocator<LocationReference>,
    __args: *const LocationReference,
) -> shared_ptr<LocationReference> {
    rt::local!(guard, AllocationGuardLocationReference);
    AllocationGuardLocationReference::construct_location_reference(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    let p = AllocationGuardLocationReference::__get(guard);
    SharedPtrEmplaceVtable::<LocationReference>::construct_location_reference(p, __alloc, __args);
    let control_block: *mut SharedPtrEmplaceVtable<LocationReference> =
        AllocationGuardLocationReference::__release_ptr(guard);
    <shared_ptr<LocationReference>>::__create_with_control_block_location_reference(
        SharedPtrEmplaceVtable::<LocationReference>::__get_elem(control_block),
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

impl __temp_value<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        __alloc: *mut allocator<basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) {
        (*this).__a = __alloc;
        AllocatorTraitsStringBasicString::construct_allocator_ref_10::<basic_string<i8>, *mut basic_string<i8>>(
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
pub unsafe fn __uninitialized_allocator_copy_impl_string_pair_allocator(
    __alloc: *mut allocator<PairStringBasicStringConstStringBasicStringConst>,
    mut __first1: *const PairStringBasicStringConstStringBasicStringConst,
    __last1: *const PairStringBasicStringConstStringBasicStringConst,
    mut __first2: *mut PairStringBasicStringConstStringBasicStringConst,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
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
        allocator_traits::<allocator<PairStringBasicStringConstStringBasicStringConst>>::construct_string_pair_string_pair(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_string_allocator(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: ReverseIteratorString_2,
    __last1: ReverseIteratorString_2,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseStringBasicString>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverseStringBasicString>,
        AllocatorDestroyRangeReverseStringBasicString,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseStringBasicString::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while ne_ptr___wrap_iter::<*mut basic_string<i8>>(__first1, __last1) {
        AllocatorTraitsStringBasicString::construct_ref_7(*__alloc, __first2, __first1.deref_4());
        ReverseIteratorString_2::inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringBasicString>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_instruction(
    __alloc: *mut allocator<Instruction>,
    mut __first1: *mut Instruction,
    __last1: *mut Instruction,
    mut __first2: *mut Instruction,
) -> *mut Instruction {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction>);
    __make_exception_guard::<
        __exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction>,
        AllocatorDestroyRangeReverseInstruction,
    >(
        &raw mut guard,
        AllocatorDestroyRangeReverseInstruction::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<Instruction>>::construct_instruction(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<AllocatorDestroyRangeReverseInstruction>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_string(
    __alloc: *mut allocator<PairStringBasicStringConstStringBasicStringConst>,
    __first1: *const PairStringBasicStringConstStringBasicStringConst,
    __last1: *const PairStringBasicStringConstStringBasicStringConst,
    __first2: *mut PairStringBasicStringConstStringBasicStringConst,
) -> *mut PairStringBasicStringConstStringBasicStringConst {
    let unwrapped_range: pair<
        *const PairStringBasicStringConstStringBasicStringConst,
        *const PairStringBasicStringConstStringBasicStringConst,
    > = __unwrap_range::<
        *const PairStringBasicStringConstStringBasicStringConst,
        pair<
            *const PairStringBasicStringConstStringBasicStringConst,
            *const PairStringBasicStringConstStringBasicStringConst,
        >,
    >(__first1, __last1);
    let result: *mut PairStringBasicStringConstStringBasicStringConst =
        __uninitialized_allocator_copy_impl_string_pair_allocator(
            __alloc,
            unwrapped_range.first,
            unwrapped_range.second,
            __unwrap_iter::<*mut PairStringBasicStringConstStringBasicStringConst>(__first2),
        );
    __rewrap_iter::<
        *mut PairStringBasicStringConstStringBasicStringConst,
        *mut PairStringBasicStringConstStringBasicStringConst,
        __unwrap_iter_impl<*mut PairStringBasicStringConstStringBasicStringConst>,
    >(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_instruction(
    __alloc: *mut allocator<Instruction>,
    __first1: __wrap_iter<*mut Instruction>,
    __last1: __wrap_iter<*mut Instruction>,
    __first2: *mut Instruction,
) -> *mut Instruction {
    let unwrapped_range: pair<*mut Instruction, *mut Instruction> = __unwrap_range_2::<
        __wrap_iter<*mut Instruction>,
        *mut Instruction,
        __unwrap_iter_impl<__wrap_iter<*mut Instruction>>,
    >(__first1, __last1);
    let result: *mut Instruction = __uninitialized_allocator_copy_impl_instruction(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter::<*mut Instruction>(__first2),
    );
    __rewrap_iter::<*mut Instruction, *mut Instruction, __unwrap_iter_impl<*mut Instruction>>(__first2, result)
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
    __alloc: *mut allocator<PairStringBasicStringConstJsonValue>,
    __first: *mut PairStringBasicStringConstJsonValue,
    __last: *mut PairStringBasicStringConstJsonValue,
    mut __result: *mut PairStringBasicStringConstJsonValue,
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
            allocator_traits::<allocator<PairStringBasicStringConstJsonValue>>::construct_allocator_ref_10::<
                PairStringBasicStringConstJsonValue,
                *mut PairStringBasicStringConstJsonValue,
            >(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairJsonValue_2>::__complete(&raw mut guard);
        __allocator_destroy_pair_ptr::<basic_string<i8>, JsonValue>(__alloc, __first, __last);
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
        let mut guard = rt::room!(__exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction>);
        __make_exception_guard::<
            __exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction>,
            AllocatorDestroyRangeReverseInstruction,
        >(
            &raw mut guard,
            AllocatorDestroyRangeReverseInstruction::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Instruction>>::construct_instruction(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseInstruction>::__complete(&raw mut guard);
        __allocator_destroy::<Instruction, ()>(__alloc, __first, __last);
    }
}

impl default_delete<MapJsonValue> {
    #[inline]
    pub unsafe fn call_json_object(self, __ptr: *mut MapJsonValue) {
        if !__ptr.is_null() {
            MapJsonValue::destroy_10(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<VectorJsonValue_2> {
    #[inline]
    pub unsafe fn call_json_array(self, __ptr: *mut VectorJsonValue_2) {
        if !__ptr.is_null() {
            VectorJsonValue_2::destroy_8(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete<AbstractType> {
    #[inline]
    pub unsafe fn call_abstract_type(self, __ptr: *mut AbstractType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AbstractTypeDeclaration> {
    #[inline]
    pub unsafe fn call_abstract_type_declaration(self, __ptr: *mut AbstractTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractTypeDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AggregateType> {
    #[inline]
    pub unsafe fn call_aggregate_type(self, __ptr: *mut AggregateType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AggregateTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AssertStatement> {
    #[inline]
    pub unsafe fn call_assert_statement(self, __ptr: *mut AssertStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssertStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AssignmentExpression> {
    #[inline]
    pub unsafe fn call_assignment_expression(self, __ptr: *mut AssignmentExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssignmentExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AssumeTypeImpossibleExpression> {
    #[inline]
    pub unsafe fn call_assume_type_impossible_expression(self, __ptr: *mut AssumeTypeImpossibleExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssumeTypeImpossibleExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<AstNode> {
    #[inline]
    pub unsafe fn call_ast_node(self, __ptr: *mut AstNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AstNodeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BasicTypeExpression> {
    #[inline]
    pub unsafe fn call_basic_type_expression(self, __ptr: *mut BasicTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BasicTypeExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BitFieldStructDeclaration> {
    #[inline]
    pub unsafe fn call_bit_field_struct_declaration(self, __ptr: *mut BitFieldStructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BitFieldStructType> {
    #[inline]
    pub unsafe fn call_bit_field_struct_type(self, __ptr: *mut BitFieldStructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BlockStatement> {
    #[inline]
    pub unsafe fn call_block_statement(self, __ptr: *mut BlockStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BlockStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<BreakStatement> {
    #[inline]
    pub unsafe fn call_break_statement(self, __ptr: *mut BreakStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Builtin> {
    #[inline]
    pub unsafe fn call_builtin(self, __ptr: *mut Builtin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BuiltinVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallExpression> {
    #[inline]
    pub unsafe fn call_call_expression(self, __ptr: *mut CallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CallMethodExpression> {
    #[inline]
    pub unsafe fn call_call_method_expression(self, __ptr: *mut CallMethodExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMethodExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ClassBody> {
    #[inline]
    pub unsafe fn call_class_body(self, __ptr: *mut ClassBody) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassBodyVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ClassDeclaration> {
    #[inline]
    pub unsafe fn call_class_declaration(self, __ptr: *mut ClassDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ClassType> {
    #[inline]
    pub unsafe fn call_class_type(self, __ptr: *mut ClassType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConditionalExpression> {
    #[inline]
    pub unsafe fn call_conditional_expression(self, __ptr: *mut ConditionalExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConditionalExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ConstDeclaration> {
    #[inline]
    pub unsafe fn call_const_declaration(self, __ptr: *mut ConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConstDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ContinueStatement> {
    #[inline]
    pub unsafe fn call_continue_statement(self, __ptr: *mut ContinueStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ContinueStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<CppIncludeDeclaration> {
    #[inline]
    pub unsafe fn call_cpp_include_declaration(self, __ptr: *mut CppIncludeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppIncludeDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DebugStatement> {
    #[inline]
    pub unsafe fn call_debug_statement(self, __ptr: *mut DebugStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Declarable> {
    #[inline]
    pub unsafe fn call_declarable(self, __ptr: *mut Declarable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DeclarableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<DereferenceExpression> {
    #[inline]
    pub unsafe fn call_dereference_expression(self, __ptr: *mut DereferenceExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DereferenceExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ElementAccessExpression> {
    #[inline]
    pub unsafe fn call_element_access_expression(self, __ptr: *mut ElementAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ElementAccessExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExpressionStatement> {
    #[inline]
    pub unsafe fn call_expression_statement(self, __ptr: *mut ExpressionStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternConstDeclaration> {
    #[inline]
    pub unsafe fn call_extern_const_declaration(self, __ptr: *mut ExternConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternConstant> {
    #[inline]
    pub unsafe fn call_extern_constant(self, __ptr: *mut ExternConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstantVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternMacro> {
    #[inline]
    pub unsafe fn call_extern_macro(self, __ptr: *mut ExternMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternMacroVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call_external_builtin_declaration(self, __ptr: *mut ExternalBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalBuiltinDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalMacroDeclaration> {
    #[inline]
    pub unsafe fn call_external_macro_declaration(self, __ptr: *mut ExternalMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalMacroDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ExternalRuntimeDeclaration> {
    #[inline]
    pub unsafe fn call_external_runtime_declaration(self, __ptr: *mut ExternalRuntimeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalRuntimeDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FieldAccessExpression> {
    #[inline]
    pub unsafe fn call_field_access_expression(self, __ptr: *mut FieldAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FieldAccessExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FloatingPointLiteralExpression> {
    #[inline]
    pub unsafe fn call_floating_point_literal_expression(self, __ptr: *mut FloatingPointLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FloatingPointLiteralExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ForLoopStatement> {
    #[inline]
    pub unsafe fn call_for_loop_statement(self, __ptr: *mut ForLoopStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ForLoopStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<FunctionTypeExpression> {
    #[inline]
    pub unsafe fn call_function_type_expression(self, __ptr: *mut FunctionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionTypeExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GenericCallable> {
    #[inline]
    pub unsafe fn call_generic_callable(self, __ptr: *mut GenericCallable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallableVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GenericCallableDeclaration> {
    #[inline]
    pub unsafe fn call_generic_callable_declaration(self, __ptr: *mut GenericCallableDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallableDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GenericType> {
    #[inline]
    pub unsafe fn call_generic_type(self, __ptr: *mut GenericType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GenericTypeDeclaration> {
    #[inline]
    pub unsafe fn call_generic_type_declaration(self, __ptr: *mut GenericTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericTypeDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<GotoStatement> {
    #[inline]
    pub unsafe fn call_goto_statement(self, __ptr: *mut GotoStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GotoStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Identifier> {
    #[inline]
    pub unsafe fn call_identifier(self, __ptr: *mut Identifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdentifierVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IdentifierExpression> {
    #[inline]
    pub unsafe fn call_identifier_expression(self, __ptr: *mut IdentifierExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdentifierExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IfStatement> {
    #[inline]
    pub unsafe fn call_if_statement(self, __ptr: *mut IfStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IfStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IncrementDecrementExpression> {
    #[inline]
    pub unsafe fn call_increment_decrement_expression(self, __ptr: *mut IncrementDecrementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementDecrementExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<InstructionBase> {
    #[inline]
    pub unsafe fn call_instruction_base(self, __ptr: *mut InstructionBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstructionBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IntegerLiteralExpression> {
    #[inline]
    pub unsafe fn call_integer_literal_expression(self, __ptr: *mut IntegerLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntegerLiteralExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Intrinsic> {
    #[inline]
    pub unsafe fn call_intrinsic(self, __ptr: *mut Intrinsic) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IntrinsicCallExpression> {
    #[inline]
    pub unsafe fn call_intrinsic_call_expression(self, __ptr: *mut IntrinsicCallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicCallExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<IntrinsicDeclaration> {
    #[inline]
    pub unsafe fn call_intrinsic_declaration(self, __ptr: *mut IntrinsicDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LogicalAndExpression> {
    #[inline]
    pub unsafe fn call_logical_and_expression(self, __ptr: *mut LogicalAndExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalAndExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<LogicalOrExpression> {
    #[inline]
    pub unsafe fn call_logical_or_expression(self, __ptr: *mut LogicalOrExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalOrExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Method> {
    #[inline]
    pub unsafe fn call_method(self, __ptr: *mut Method) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const MethodVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Namespace> {
    #[inline]
    pub unsafe fn call_namespace(self, __ptr: *mut Namespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NamespaceConstant> {
    #[inline]
    pub unsafe fn call_namespace_constant(self, __ptr: *mut NamespaceConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceConstantVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NamespaceDeclaration> {
    #[inline]
    pub unsafe fn call_namespace_declaration(self, __ptr: *mut NamespaceDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<NewExpression> {
    #[inline]
    pub unsafe fn call_new_expression(self, __ptr: *mut NewExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NewExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ParseResultHolderBase> {
    #[inline]
    pub unsafe fn call_parse_result_holder_base(self, __ptr: *mut ParseResultHolderBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParseResultHolderBaseVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<PrecomputedTypeExpression> {
    #[inline]
    pub unsafe fn call_precomputed_type_expression(self, __ptr: *mut PrecomputedTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrecomputedTypeExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<ReturnStatement> {
    #[inline]
    pub unsafe fn call_return_statement(self, __ptr: *mut ReturnStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReturnStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<RuntimeFunction> {
    #[inline]
    pub unsafe fn call_runtime_function(self, __ptr: *mut RuntimeFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RuntimeFunctionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SpecializationDeclaration> {
    #[inline]
    pub unsafe fn call_specialization_declaration(self, __ptr: *mut SpecializationDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpecializationDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<SpreadExpression> {
    #[inline]
    pub unsafe fn call_spread_expression(self, __ptr: *mut SpreadExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpreadExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StatementExpression> {
    #[inline]
    pub unsafe fn call_statement_expression(self, __ptr: *mut StatementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StringLiteralExpression> {
    #[inline]
    pub unsafe fn call_string_literal_expression(self, __ptr: *mut StringLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringLiteralExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StructDeclaration> {
    #[inline]
    pub unsafe fn call_struct_declaration(self, __ptr: *mut StructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StructExpression> {
    #[inline]
    pub unsafe fn call_struct_expression(self, __ptr: *mut StructExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<StructType> {
    #[inline]
    pub unsafe fn call_struct_type(self, __ptr: *mut StructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TailCallStatement> {
    #[inline]
    pub unsafe fn call_tail_call_statement(self, __ptr: *mut TailCallStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TailCallStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TopType> {
    #[inline]
    pub unsafe fn call_top_type(self, __ptr: *mut TopType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TopTypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TorqueBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call_torque_builtin_declaration(self, __ptr: *mut TorqueBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueBuiltinDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TorqueMacro> {
    #[inline]
    pub unsafe fn call_torque_macro(self, __ptr: *mut TorqueMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacroVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TorqueMacroDeclaration> {
    #[inline]
    pub unsafe fn call_torque_macro_declaration(self, __ptr: *mut TorqueMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacroDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TryHandler> {
    #[inline]
    pub unsafe fn call_try_handler(self, __ptr: *mut TryHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryHandlerVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TryLabelExpression> {
    #[inline]
    pub unsafe fn call_try_label_expression(self, __ptr: *mut TryLabelExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryLabelExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<Type> {
    #[inline]
    pub unsafe fn call_type(self, __ptr: *mut Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TypeAlias> {
    #[inline]
    pub unsafe fn call_type_alias(self, __ptr: *mut TypeAlias) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAliasVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<TypeAliasDeclaration> {
    #[inline]
    pub unsafe fn call_type_alias_declaration(self, __ptr: *mut TypeAliasDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAliasDeclarationVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<UnionTypeExpression> {
    #[inline]
    pub unsafe fn call_union_type_expression(self, __ptr: *mut UnionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnionTypeExpressionVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<VarDeclarationStatement> {
    #[inline]
    pub unsafe fn call_var_declaration_statement(self, __ptr: *mut VarDeclarationStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VarDeclarationStatementVtable)).delete)(__ptr);
        }
    }
}

impl default_delete<WhileStatement> {
    #[inline]
    pub unsafe fn call_while_statement(self, __ptr: *mut WhileStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WhileStatementVtable)).delete)(__ptr);
        }
    }
}

impl UniquePtrAstNode {
    #[inline]
    pub unsafe fn from_unique_ptr_assume_type_impossible_expression(
        __u: *mut UniquePtrAssumeTypeImpossibleExpression,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrAssumeTypeImpossibleExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<AssumeTypeImpossibleExpression>(
            *UniquePtrAssumeTypeImpossibleExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_break_statement(__u: *mut UniquePtrBreakStatement) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrBreakStatement::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<AstNode>::new::<BreakStatement>(*UniquePtrBreakStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_conditional_expression(__u: *mut UniquePtrConditionalExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrConditionalExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ConditionalExpression>(*UniquePtrConditionalExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_const_declaration(__u: *mut UniquePtrConstDeclaration) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrConstDeclaration::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ConstDeclaration>(*UniquePtrConstDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_continue_statement(__u: *mut UniquePtrContinueStatement) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrContinueStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ContinueStatement>(*UniquePtrContinueStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_debug_statement(__u: *mut UniquePtrDebugStatement) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrDebugStatement::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<AstNode>::new::<DebugStatement>(*UniquePtrDebugStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_dereference_expression(__u: *mut UniquePtrDereferenceExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrDereferenceExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<DereferenceExpression>(*UniquePtrDereferenceExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_element_access_expression(__u: *mut UniquePtrElementAccessExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrElementAccessExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ElementAccessExpression>(*UniquePtrElementAccessExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_expression_statement(__u: *mut UniquePtrExpressionStatement) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrExpressionStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<ExpressionStatement>(*UniquePtrExpressionStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_field_access_expression(__u: *mut UniquePtrFieldAccessExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrFieldAccessExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<FieldAccessExpression>(*UniquePtrFieldAccessExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_floating_point_literal_expression(
        __u: *mut UniquePtrFloatingPointLiteralExpression,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrFloatingPointLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<FloatingPointLiteralExpression>(
            *UniquePtrFloatingPointLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_increment_decrement_expression(
        __u: *mut UniquePtrIncrementDecrementExpression,
    ) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrIncrementDecrementExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<IncrementDecrementExpression>(
            *UniquePtrIncrementDecrementExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_integer_literal_expression(__u: *mut UniquePtrIntegerLiteralExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrIntegerLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<IntegerLiteralExpression>(
            *UniquePtrIntegerLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_and_expression(__u: *mut UniquePtrLogicalAndExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrLogicalAndExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<LogicalAndExpression>(*UniquePtrLogicalAndExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_logical_or_expression(__u: *mut UniquePtrLogicalOrExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrLogicalOrExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<LogicalOrExpression>(*UniquePtrLogicalOrExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_precomputed_type_expression(__u: *mut UniquePtrPrecomputedTypeExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrPrecomputedTypeExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<PrecomputedTypeExpression>(
            *UniquePtrPrecomputedTypeExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_return_statement(__u: *mut UniquePtrReturnStatement) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrReturnStatement::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<AstNode>::new::<ReturnStatement>(*UniquePtrReturnStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_spread_expression(__u: *mut UniquePtrSpreadExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrSpreadExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<SpreadExpression>(*UniquePtrSpreadExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_statement_expression(__u: *mut UniquePtrStatementExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrStatementExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<StatementExpression>(*UniquePtrStatementExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_string_literal_expression(__u: *mut UniquePtrStringLiteralExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrStringLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<StringLiteralExpression>(*UniquePtrStringLiteralExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_tail_call_statement(__u: *mut UniquePtrTailCallStatement) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTailCallStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TailCallStatement>(*UniquePtrTailCallStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_try_label_expression(__u: *mut UniquePtrTryLabelExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTryLabelExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TryLabelExpression>(*UniquePtrTryLabelExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_type_alias_declaration(__u: *mut UniquePtrTypeAliasDeclaration) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrTypeAliasDeclaration::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<TypeAliasDeclaration>(*UniquePtrTypeAliasDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_union_type_expression(__u: *mut UniquePtrUnionTypeExpression) -> Self {
        let this = Self {
            __ptr: &raw mut (*UniquePtrUnionTypeExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = default_delete::<AstNode>::new::<UnionTypeExpression>(*UniquePtrUnionTypeExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn from_unique_ptr_while_statement(__u: *mut UniquePtrWhileStatement) -> Self {
        let this =
            Self { __ptr: &raw mut (*UniquePtrWhileStatement::release(__u)).base.base, _of: std::marker::PhantomData };
        _ = default_delete::<AstNode>::new::<WhileStatement>(*UniquePtrWhileStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn reset_ast_node(this: *mut Self, __p: *mut AstNode) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AstNode> { _empty: 0, _of: std::marker::PhantomData }.call_ast_node(tmp);
        }
    }
}

impl UniquePtrExternMacroPtr {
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

impl UniquePtrJsonObject {
    #[inline]
    pub unsafe fn assign_move_json_object(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_json_object(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_json_value(this: *mut Self) {
        Self::reset_json_object(this, std::ptr::null_mut::<MapJsonValue>());
    }

    #[inline]
    pub unsafe fn reset_json_object(this: *mut Self, __p: *mut MapJsonValue) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<MapJsonValue> { _empty: 0, _of: std::marker::PhantomData }.call_json_object(tmp);
        }
    }
}

impl UniquePtrJsonArray {
    #[inline]
    pub unsafe fn assign_move_json_array(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_json_array(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn destroy_json_value_allocator(this: *mut Self) {
        Self::reset_json_array(this, std::ptr::null_mut::<VectorJsonValue_2>());
    }

    #[inline]
    pub unsafe fn reset_json_array(this: *mut Self, __p: *mut VectorJsonValue_2) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VectorJsonValue_2> { _empty: 0, _of: std::marker::PhantomData }.call_json_array(tmp);
        }
    }
}

impl UniquePtrStringHashValueTypeHashNodeDeclarable {
    #[inline]
    pub unsafe fn destroy_declarable(this: *mut Self) {
        Self::reset_string___hash_value_type___hash_node(
            this,
            std::ptr::null_mut::<__hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___hash_value_type___hash_node(
        this: *mut Self,
        __p: *mut __hash_node<HashValueTypeDeclarable, PairStringBasicStringConstDeclarable>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<AllocatorStringHashValueTypeHashNodeDeclarable>::call_string___hash_value_type___hash_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrTypePtrTreeNodeTreeDeleter {
    #[inline]
    pub unsafe fn destroy_type(this: *mut Self) {
        Self::reset_type_ptr_tree_node(this, std::ptr::null_mut::<__tree_node<*const Type, *const Type>>());
    }

    #[inline]
    pub unsafe fn reset_type_ptr_tree_node(this: *mut Self, __p: *mut __tree_node<*const Type, *const Type>) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            TreeTreeDeleterTypeLess::call_tree_node_ptr_3(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<
                __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeStringMapSourcePosition, PairStringBasicStringConstStringMapSourcePosition>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeStringMapSourcePosition>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeAnnotationParameter {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<
                __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
            >(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeAnnotationParameter>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrStringValueTypeTreeNodeExternMacro {
    #[inline]
    pub unsafe fn destroy_extern_macro(this: *mut Self) {
        Self::reset_string___value_type___tree_node(
            this,
            std::ptr::null_mut::<__tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>>(),
        );
    }

    #[inline]
    pub unsafe fn reset_string___value_type___tree_node(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
    ) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeExternMacro>::call_string___value_type___tree_node_allocator(&raw mut (*this).__deleter, tmp);
        }
    }
}

impl UniquePtrSourceIdValueTypeTreeNodeSourceId {
    #[inline]
    pub unsafe fn destroy_source_id(this: *mut Self) {
        Self::reset_source_id_value_type_tree_node(this, std::ptr::null_mut::<TreeNodeSourceIdSet>());
    }

    #[inline]
    pub unsafe fn reset_source_id_value_type_tree_node(this: *mut Self, __p: *mut TreeNodeSourceIdSet) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<TreeNodeSourceIdSet>>::call_source_id_value_type_tree_node_allocator(
                &raw mut (*this).__deleter,
                tmp,
            );
        }
    }
}

impl UniquePtrAbstractType {
    #[inline]
    pub unsafe fn reset_abstract_type(this: *mut Self, __p: *mut AbstractType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AbstractType> { _empty: 0, _of: std::marker::PhantomData }.call_abstract_type(tmp);
        }
    }
}

impl UniquePtrAbstractTypeDeclaration {
    #[inline]
    pub unsafe fn reset_abstract_type_declaration(this: *mut Self, __p: *mut AbstractTypeDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AbstractTypeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_abstract_type_declaration(tmp);
        }
    }
}

impl UniquePtrAggregateType {
    #[inline]
    pub unsafe fn reset_aggregate_type(this: *mut Self, __p: *mut AggregateType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AggregateType> { _empty: 0, _of: std::marker::PhantomData }.call_aggregate_type(tmp);
        }
    }
}

impl UniquePtrAssertStatement {
    #[inline]
    pub unsafe fn reset_assert_statement(this: *mut Self, __p: *mut AssertStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AssertStatement> { _empty: 0, _of: std::marker::PhantomData }.call_assert_statement(tmp);
        }
    }
}

impl UniquePtrAssignmentExpression {
    #[inline]
    pub unsafe fn reset_assignment_expression(this: *mut Self, __p: *mut AssignmentExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AssignmentExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_assignment_expression(tmp);
        }
    }
}

impl UniquePtrAssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn reset_assume_type_impossible_expression(this: *mut Self, __p: *mut AssumeTypeImpossibleExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<AssumeTypeImpossibleExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_assume_type_impossible_expression(tmp);
        }
    }
}

impl UniquePtrBasicTypeExpression {
    #[inline]
    pub unsafe fn reset_basic_type_expression(this: *mut Self, __p: *mut BasicTypeExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BasicTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_basic_type_expression(tmp);
        }
    }
}

impl UniquePtrBitFieldStructDeclaration {
    #[inline]
    pub unsafe fn reset_bit_field_struct_declaration(this: *mut Self, __p: *mut BitFieldStructDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BitFieldStructDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_bit_field_struct_declaration(tmp);
        }
    }
}

impl UniquePtrBitFieldStructType {
    #[inline]
    pub unsafe fn reset_bit_field_struct_type(this: *mut Self, __p: *mut BitFieldStructType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BitFieldStructType> { _empty: 0, _of: std::marker::PhantomData }
                .call_bit_field_struct_type(tmp);
        }
    }
}

impl UniquePtrBlockStatement {
    #[inline]
    pub unsafe fn reset_block_statement(this: *mut Self, __p: *mut BlockStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BlockStatement> { _empty: 0, _of: std::marker::PhantomData }.call_block_statement(tmp);
        }
    }
}

impl UniquePtrBreakStatement {
    #[inline]
    pub unsafe fn reset_break_statement(this: *mut Self, __p: *mut BreakStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<BreakStatement> { _empty: 0, _of: std::marker::PhantomData }.call_break_statement(tmp);
        }
    }
}

impl UniquePtrBuiltin {
    #[inline]
    pub unsafe fn reset_builtin(this: *mut Self, __p: *mut Builtin) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Builtin> { _empty: 0, _of: std::marker::PhantomData }.call_builtin(tmp);
        }
    }
}

impl UniquePtrCallExpression {
    #[inline]
    pub unsafe fn reset_call_expression(this: *mut Self, __p: *mut CallExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallExpression> { _empty: 0, _of: std::marker::PhantomData }.call_call_expression(tmp);
        }
    }
}

impl UniquePtrCallMethodExpression {
    #[inline]
    pub unsafe fn reset_call_method_expression(this: *mut Self, __p: *mut CallMethodExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CallMethodExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_call_method_expression(tmp);
        }
    }
}

impl UniquePtrClassBody {
    #[inline]
    pub unsafe fn reset_class_body(this: *mut Self, __p: *mut ClassBody) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ClassBody> { _empty: 0, _of: std::marker::PhantomData }.call_class_body(tmp);
        }
    }
}

impl UniquePtrClassDeclaration {
    #[inline]
    pub unsafe fn reset_class_declaration(this: *mut Self, __p: *mut ClassDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ClassDeclaration> { _empty: 0, _of: std::marker::PhantomData }.call_class_declaration(tmp);
        }
    }
}

impl UniquePtrClassType {
    #[inline]
    pub unsafe fn reset_class_type(this: *mut Self, __p: *mut ClassType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ClassType> { _empty: 0, _of: std::marker::PhantomData }.call_class_type(tmp);
        }
    }
}

impl UniquePtrConditionalExpression {
    #[inline]
    pub unsafe fn reset_conditional_expression(this: *mut Self, __p: *mut ConditionalExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConditionalExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_conditional_expression(tmp);
        }
    }
}

impl UniquePtrConstDeclaration {
    #[inline]
    pub unsafe fn reset_const_declaration(this: *mut Self, __p: *mut ConstDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ConstDeclaration> { _empty: 0, _of: std::marker::PhantomData }.call_const_declaration(tmp);
        }
    }
}

impl UniquePtrContinueStatement {
    #[inline]
    pub unsafe fn reset_continue_statement(this: *mut Self, __p: *mut ContinueStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ContinueStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_continue_statement(tmp);
        }
    }
}

impl UniquePtrCppIncludeDeclaration {
    #[inline]
    pub unsafe fn reset_cpp_include_declaration(this: *mut Self, __p: *mut CppIncludeDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<CppIncludeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_cpp_include_declaration(tmp);
        }
    }
}

impl UniquePtrDebugStatement {
    #[inline]
    pub unsafe fn reset_debug_statement(this: *mut Self, __p: *mut DebugStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DebugStatement> { _empty: 0, _of: std::marker::PhantomData }.call_debug_statement(tmp);
        }
    }
}

impl UniquePtrDeclarable {
    #[inline]
    pub unsafe fn reset_declarable(this: *mut Self, __p: *mut Declarable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Declarable> { _empty: 0, _of: std::marker::PhantomData }.call_declarable(tmp);
        }
    }
}

impl UniquePtrDereferenceExpression {
    #[inline]
    pub unsafe fn reset_dereference_expression(this: *mut Self, __p: *mut DereferenceExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<DereferenceExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_dereference_expression(tmp);
        }
    }
}

impl UniquePtrElementAccessExpression {
    #[inline]
    pub unsafe fn reset_element_access_expression(this: *mut Self, __p: *mut ElementAccessExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ElementAccessExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_element_access_expression(tmp);
        }
    }
}

impl UniquePtrExpressionStatement {
    #[inline]
    pub unsafe fn reset_expression_statement(this: *mut Self, __p: *mut ExpressionStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExpressionStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_expression_statement(tmp);
        }
    }
}

impl UniquePtrExternConstDeclaration {
    #[inline]
    pub unsafe fn reset_extern_const_declaration(this: *mut Self, __p: *mut ExternConstDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternConstDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_extern_const_declaration(tmp);
        }
    }
}

impl UniquePtrExternConstant {
    #[inline]
    pub unsafe fn reset_extern_constant(this: *mut Self, __p: *mut ExternConstant) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternConstant> { _empty: 0, _of: std::marker::PhantomData }.call_extern_constant(tmp);
        }
    }
}

impl UniquePtrExternMacro {
    #[inline]
    pub unsafe fn reset_extern_macro(this: *mut Self, __p: *mut ExternMacro) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternMacro> { _empty: 0, _of: std::marker::PhantomData }.call_extern_macro(tmp);
        }
    }
}

impl UniquePtrExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn reset_external_builtin_declaration(this: *mut Self, __p: *mut ExternalBuiltinDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalBuiltinDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_builtin_declaration(tmp);
        }
    }
}

impl UniquePtrExternalMacroDeclaration {
    #[inline]
    pub unsafe fn reset_external_macro_declaration(this: *mut Self, __p: *mut ExternalMacroDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalMacroDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_macro_declaration(tmp);
        }
    }
}

impl UniquePtrExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn reset_external_runtime_declaration(this: *mut Self, __p: *mut ExternalRuntimeDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ExternalRuntimeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_external_runtime_declaration(tmp);
        }
    }
}

impl UniquePtrFieldAccessExpression {
    #[inline]
    pub unsafe fn reset_field_access_expression(this: *mut Self, __p: *mut FieldAccessExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FieldAccessExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_field_access_expression(tmp);
        }
    }
}

impl UniquePtrFloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn reset_floating_point_literal_expression(this: *mut Self, __p: *mut FloatingPointLiteralExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FloatingPointLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_floating_point_literal_expression(tmp);
        }
    }
}

impl UniquePtrForLoopStatement {
    #[inline]
    pub unsafe fn reset_for_loop_statement(this: *mut Self, __p: *mut ForLoopStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ForLoopStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_for_loop_statement(tmp);
        }
    }
}

impl UniquePtrFunctionTypeExpression {
    #[inline]
    pub unsafe fn reset_function_type_expression(this: *mut Self, __p: *mut FunctionTypeExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<FunctionTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_function_type_expression(tmp);
        }
    }
}

impl UniquePtrGenericCallable {
    #[inline]
    pub unsafe fn reset_generic_callable(this: *mut Self, __p: *mut GenericCallable) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GenericCallable> { _empty: 0, _of: std::marker::PhantomData }.call_generic_callable(tmp);
        }
    }
}

impl UniquePtrGenericCallableDeclaration {
    #[inline]
    pub unsafe fn reset_generic_callable_declaration(this: *mut Self, __p: *mut GenericCallableDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GenericCallableDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_generic_callable_declaration(tmp);
        }
    }
}

impl UniquePtrGenericType {
    #[inline]
    pub unsafe fn reset_generic_type(this: *mut Self, __p: *mut GenericType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GenericType> { _empty: 0, _of: std::marker::PhantomData }.call_generic_type(tmp);
        }
    }
}

impl UniquePtrGenericTypeDeclaration {
    #[inline]
    pub unsafe fn reset_generic_type_declaration(this: *mut Self, __p: *mut GenericTypeDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GenericTypeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_generic_type_declaration(tmp);
        }
    }
}

impl UniquePtrGotoStatement {
    #[inline]
    pub unsafe fn reset_goto_statement(this: *mut Self, __p: *mut GotoStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<GotoStatement> { _empty: 0, _of: std::marker::PhantomData }.call_goto_statement(tmp);
        }
    }
}

impl UniquePtrIdentifier {
    #[inline]
    pub unsafe fn reset_identifier(this: *mut Self, __p: *mut Identifier) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Identifier> { _empty: 0, _of: std::marker::PhantomData }.call_identifier(tmp);
        }
    }
}

impl UniquePtrIdentifierExpression {
    #[inline]
    pub unsafe fn reset_identifier_expression(this: *mut Self, __p: *mut IdentifierExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IdentifierExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_identifier_expression(tmp);
        }
    }
}

impl UniquePtrIfStatement {
    #[inline]
    pub unsafe fn reset_if_statement(this: *mut Self, __p: *mut IfStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IfStatement> { _empty: 0, _of: std::marker::PhantomData }.call_if_statement(tmp);
        }
    }
}

impl UniquePtrIncrementDecrementExpression {
    #[inline]
    pub unsafe fn reset_increment_decrement_expression(this: *mut Self, __p: *mut IncrementDecrementExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IncrementDecrementExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_increment_decrement_expression(tmp);
        }
    }
}

impl UniquePtrInstructionBase {
    #[inline]
    pub unsafe fn reset_instruction_base(this: *mut Self, __p: *mut InstructionBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<InstructionBase> { _empty: 0, _of: std::marker::PhantomData }.call_instruction_base(tmp);
        }
    }
}

impl UniquePtrIntegerLiteralExpression {
    #[inline]
    pub unsafe fn reset_integer_literal_expression(this: *mut Self, __p: *mut IntegerLiteralExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IntegerLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_integer_literal_expression(tmp);
        }
    }
}

impl UniquePtrIntrinsic {
    #[inline]
    pub unsafe fn reset_intrinsic(this: *mut Self, __p: *mut Intrinsic) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Intrinsic> { _empty: 0, _of: std::marker::PhantomData }.call_intrinsic(tmp);
        }
    }
}

impl UniquePtrIntrinsicCallExpression {
    #[inline]
    pub unsafe fn reset_intrinsic_call_expression(this: *mut Self, __p: *mut IntrinsicCallExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IntrinsicCallExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_intrinsic_call_expression(tmp);
        }
    }
}

impl UniquePtrIntrinsicDeclaration {
    #[inline]
    pub unsafe fn reset_intrinsic_declaration(this: *mut Self, __p: *mut IntrinsicDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<IntrinsicDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_intrinsic_declaration(tmp);
        }
    }
}

impl UniquePtrLogicalAndExpression {
    #[inline]
    pub unsafe fn reset_logical_and_expression(this: *mut Self, __p: *mut LogicalAndExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LogicalAndExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_logical_and_expression(tmp);
        }
    }
}

impl UniquePtrLogicalOrExpression {
    #[inline]
    pub unsafe fn reset_logical_or_expression(this: *mut Self, __p: *mut LogicalOrExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<LogicalOrExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_logical_or_expression(tmp);
        }
    }
}

impl UniquePtrMethod {
    #[inline]
    pub unsafe fn reset_method(this: *mut Self, __p: *mut Method) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Method> { _empty: 0, _of: std::marker::PhantomData }.call_method(tmp);
        }
    }
}

impl UniquePtrNamespace {
    #[inline]
    pub unsafe fn reset_namespace(this: *mut Self, __p: *mut Namespace) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Namespace> { _empty: 0, _of: std::marker::PhantomData }.call_namespace(tmp);
        }
    }
}

impl UniquePtrNamespaceConstant {
    #[inline]
    pub unsafe fn reset_namespace_constant(this: *mut Self, __p: *mut NamespaceConstant) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NamespaceConstant> { _empty: 0, _of: std::marker::PhantomData }
                .call_namespace_constant(tmp);
        }
    }
}

impl UniquePtrNamespaceDeclaration {
    #[inline]
    pub unsafe fn reset_namespace_declaration(this: *mut Self, __p: *mut NamespaceDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NamespaceDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_namespace_declaration(tmp);
        }
    }
}

impl UniquePtrNewExpression {
    #[inline]
    pub unsafe fn reset_new_expression(this: *mut Self, __p: *mut NewExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<NewExpression> { _empty: 0, _of: std::marker::PhantomData }.call_new_expression(tmp);
        }
    }
}

impl UniquePtrParseResultHolderBase {
    #[inline]
    pub unsafe fn reset_parse_result_holder_base(this: *mut Self, __p: *mut ParseResultHolderBase) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ParseResultHolderBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_parse_result_holder_base(tmp);
        }
    }
}

impl UniquePtrPrecomputedTypeExpression {
    #[inline]
    pub unsafe fn reset_precomputed_type_expression(this: *mut Self, __p: *mut PrecomputedTypeExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<PrecomputedTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_precomputed_type_expression(tmp);
        }
    }
}

impl UniquePtrReturnStatement {
    #[inline]
    pub unsafe fn reset_return_statement(this: *mut Self, __p: *mut ReturnStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<ReturnStatement> { _empty: 0, _of: std::marker::PhantomData }.call_return_statement(tmp);
        }
    }
}

impl UniquePtrRuntimeFunction {
    #[inline]
    pub unsafe fn reset_runtime_function(this: *mut Self, __p: *mut RuntimeFunction) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<RuntimeFunction> { _empty: 0, _of: std::marker::PhantomData }.call_runtime_function(tmp);
        }
    }
}

impl UniquePtrSpecializationDeclaration {
    #[inline]
    pub unsafe fn reset_specialization_declaration(this: *mut Self, __p: *mut SpecializationDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SpecializationDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_specialization_declaration(tmp);
        }
    }
}

impl UniquePtrSpreadExpression {
    #[inline]
    pub unsafe fn reset_spread_expression(this: *mut Self, __p: *mut SpreadExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<SpreadExpression> { _empty: 0, _of: std::marker::PhantomData }.call_spread_expression(tmp);
        }
    }
}

impl UniquePtrStatementExpression {
    #[inline]
    pub unsafe fn reset_statement_expression(this: *mut Self, __p: *mut StatementExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StatementExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_statement_expression(tmp);
        }
    }
}

impl UniquePtrStringLiteralExpression {
    #[inline]
    pub unsafe fn reset_string_literal_expression(this: *mut Self, __p: *mut StringLiteralExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StringLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_string_literal_expression(tmp);
        }
    }
}

impl UniquePtrStructDeclaration {
    #[inline]
    pub unsafe fn reset_struct_declaration(this: *mut Self, __p: *mut StructDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StructDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_struct_declaration(tmp);
        }
    }
}

impl UniquePtrStructExpression {
    #[inline]
    pub unsafe fn reset_struct_expression(this: *mut Self, __p: *mut StructExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StructExpression> { _empty: 0, _of: std::marker::PhantomData }.call_struct_expression(tmp);
        }
    }
}

impl UniquePtrStructType {
    #[inline]
    pub unsafe fn reset_struct_type(this: *mut Self, __p: *mut StructType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<StructType> { _empty: 0, _of: std::marker::PhantomData }.call_struct_type(tmp);
        }
    }
}

impl UniquePtrTailCallStatement {
    #[inline]
    pub unsafe fn reset_tail_call_statement(this: *mut Self, __p: *mut TailCallStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TailCallStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_tail_call_statement(tmp);
        }
    }
}

impl UniquePtrTopType {
    #[inline]
    pub unsafe fn reset_top_type(this: *mut Self, __p: *mut TopType) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TopType> { _empty: 0, _of: std::marker::PhantomData }.call_top_type(tmp);
        }
    }
}

impl UniquePtrTorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn reset_torque_builtin_declaration(this: *mut Self, __p: *mut TorqueBuiltinDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TorqueBuiltinDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_torque_builtin_declaration(tmp);
        }
    }
}

impl UniquePtrTorqueMacro {
    #[inline]
    pub unsafe fn reset_torque_macro(this: *mut Self, __p: *mut TorqueMacro) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TorqueMacro> { _empty: 0, _of: std::marker::PhantomData }.call_torque_macro(tmp);
        }
    }
}

impl UniquePtrTorqueMacroDeclaration {
    #[inline]
    pub unsafe fn reset_torque_macro_declaration(this: *mut Self, __p: *mut TorqueMacroDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TorqueMacroDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_torque_macro_declaration(tmp);
        }
    }
}

impl UniquePtrTryHandler {
    #[inline]
    pub unsafe fn reset_try_handler(this: *mut Self, __p: *mut TryHandler) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TryHandler> { _empty: 0, _of: std::marker::PhantomData }.call_try_handler(tmp);
        }
    }
}

impl UniquePtrTryLabelExpression {
    #[inline]
    pub unsafe fn reset_try_label_expression(this: *mut Self, __p: *mut TryLabelExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TryLabelExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_try_label_expression(tmp);
        }
    }
}

impl UniquePtrType {
    #[inline]
    pub unsafe fn reset_type(this: *mut Self, __p: *mut Type) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<Type> { _empty: 0, _of: std::marker::PhantomData }.call_type(tmp);
        }
    }
}

impl UniquePtrTypeAlias {
    #[inline]
    pub unsafe fn reset_type_alias(this: *mut Self, __p: *mut TypeAlias) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TypeAlias> { _empty: 0, _of: std::marker::PhantomData }.call_type_alias(tmp);
        }
    }
}

impl UniquePtrTypeAliasDeclaration {
    #[inline]
    pub unsafe fn reset_type_alias_declaration(this: *mut Self, __p: *mut TypeAliasDeclaration) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<TypeAliasDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_type_alias_declaration(tmp);
        }
    }
}

impl UniquePtrUnionTypeExpression {
    #[inline]
    pub unsafe fn reset_union_type_expression(this: *mut Self, __p: *mut UnionTypeExpression) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<UnionTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_union_type_expression(tmp);
        }
    }
}

impl UniquePtrVarDeclarationStatement {
    #[inline]
    pub unsafe fn reset_var_declaration_statement(this: *mut Self, __p: *mut VarDeclarationStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<VarDeclarationStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_var_declaration_statement(tmp);
        }
    }
}

impl UniquePtrWhileStatement {
    #[inline]
    pub unsafe fn reset_while_statement(this: *mut Self, __p: *mut WhileStatement) {
        let tmp = (*this).__ptr;
        (*this).__ptr = __p;
        if !tmp.is_null() {
            default_delete::<WhileStatement> { _empty: 0, _of: std::marker::PhantomData }.call_while_statement(tmp);
        }
    }
}

impl rt::Destroy for unique_ptr_2<*const ExternMacro, *mut __destruct_n> {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2<*const ExternMacro, *mut __destruct_n>) {
        <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::destroy_2(this)
    }
}

impl rt::Destroy for UniquePtrExternMacroPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternMacroPtr) { UniquePtrExternMacroPtr::destroy_extern_macro(this) }
}

impl rt::Destroy for UniquePtrClassTypePtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassTypePtrHashNode) { UniquePtrClassTypePtrHashNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrMacroPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMacroPtrHashNode) { UniquePtrMacroPtrHashNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrClassTypePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassTypePtrHashValueTypeHashNode) {
        UniquePtrClassTypePtrHashValueTypeHashNode::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrDeclarablePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeclarablePtrHashValueTypeHashNode) {
        UniquePtrDeclarablePtrHashValueTypeHashNode::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpression) { UniquePtrExpression::destroy_3(this) }
}

impl rt::Destroy for UniquePtrField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrField) { UniquePtrField::destroy_3(this) }
}

impl rt::Destroy for UniquePtrValuePtrHashValueTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrValuePtrHashValueTypeHashNode) {
        UniquePtrValuePtrHashValueTypeHashNode::destroy_3(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeBool) {
        UniquePtrStringHashValueTypeHashNodeBool::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeLocalLabel) {
        UniquePtrStringHashValueTypeHashNodeLocalLabel::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeLocalValue) {
        UniquePtrStringHashValueTypeHashNodeLocalValue::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeDeclarable) {
        UniquePtrStringHashValueTypeHashNodeDeclarable::destroy_declarable(this)
    }
}

impl rt::Destroy for UniquePtrStringHashValueTypeHashNodeUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashValueTypeHashNodeUsize) {
        UniquePtrStringHashValueTypeHashNodeUsize::destroy_6(this)
    }
}

impl rt::Destroy for UniquePtrTypePtrVectorHashValueTypeHashNodeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtrVectorHashValueTypeHashNodeType) {
        UniquePtrTypePtrVectorHashValueTypeHashNodeType::destroy_10(this)
    }
}

impl rt::Destroy for UniquePtrTypePtrVectorHashValueTypeHashNodeCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtrVectorHashValueTypeHashNodeCallable) {
        UniquePtrTypePtrVectorHashValueTypeHashNodeCallable::destroy_10(this)
    }
}

impl rt::Destroy for UniquePtrCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallable) { UniquePtrCallable::destroy_3(this) }
}

impl rt::Destroy for UniquePtrBlockPtrHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrHashNode) { UniquePtrBlockPtrHashNode::destroy_3(this) }
}

impl rt::Destroy for UniquePtrBuiltinPointerTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinPointerTypeHashNode) {
        UniquePtrBuiltinPointerTypeHashNode::destroy_11(this)
    }
}

impl rt::Destroy for UniquePtrUnionTypeHashNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnionTypeHashNode) { UniquePtrUnionTypeHashNode::destroy_11(this) }
}

impl rt::Destroy for UniquePtrItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrItem) { UniquePtrItem::destroy_13(this) }
}

impl rt::Destroy for UniquePtrTypePtrTreeNodeTreeDeleter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtrTreeNodeTreeDeleter) {
        UniquePtrTypePtrTreeNodeTreeDeleter::destroy_type(this)
    }
}

impl rt::Destroy for UniquePtrTypePtrTreeNodeType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypePtrTreeNodeType) { UniquePtrTypePtrTreeNodeType::destroy_13(this) }
}

impl rt::Destroy for UniquePtrFnValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFnValueTypeTreeNode) { UniquePtrFnValueTypeTreeNode::destroy_14(this) }
}

impl rt::Destroy for UniquePtrExternMacroPtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternMacroPtrValueTypeTreeNode) {
        UniquePtrExternMacroPtrValueTypeTreeNode::destroy_14(this)
    }
}

impl rt::Destroy for UniquePtrI32ValueTypeTreeNodeInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrI32ValueTypeTreeNodeInstanceTypeTree) {
        UniquePtrI32ValueTypeTreeNodeInstanceTypeTree::destroy_17(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeJsonObject) {
        UniquePtrStringValueTypeTreeNodeJsonObject::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeAggregateType) {
        UniquePtrStringValueTypeTreeNodeAggregateType::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeClassType) {
        UniquePtrStringValueTypeTreeNodeClassType::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeStringMapSourcePosition) {
        UniquePtrStringValueTypeTreeNodeStringMapSourcePosition::destroy_string_map(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeAnnotationParameter) {
        UniquePtrStringValueTypeTreeNodeAnnotationParameter::destroy_annotation_parameter(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeExternMacro) {
        UniquePtrStringValueTypeTreeNodeExternMacro::destroy_extern_macro(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration) {
        UniquePtrStringValueTypeTreeNodeBitFieldStructDeclaration::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeLocalValue) {
        UniquePtrStringValueTypeTreeNodeLocalValue::destroy_24(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSourceId) {
        UniquePtrStringValueTypeTreeNodeSourceId::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSourcePosition) {
        UniquePtrStringValueTypeTreeNodeSourcePosition::destroy_22(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeSymbol) {
        UniquePtrStringValueTypeTreeNodeSymbol::destroy_24(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeVisitResult) {
        UniquePtrStringValueTypeTreeNodeVisitResult::destroy_24(this)
    }
}

impl rt::Destroy for UniquePtrStringValueTypeTreeNodeJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringValueTypeTreeNodeJsonValue) {
        UniquePtrStringValueTypeTreeNodeJsonValue::destroy_24(this)
    }
}

impl rt::Destroy for UniquePtrInstanceTypeTreePtrValueTypeTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstanceTypeTreePtrValueTypeTreeNode) {
        UniquePtrInstanceTypeTreePtrValueTypeTreeNode::destroy_17(this)
    }
}

impl rt::Destroy for UniquePtrDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDefinitionLocation) { UniquePtrDefinitionLocation::destroy_14(this) }
}

impl rt::Destroy for UniquePtrSourceIdValueTypeTreeNodeSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueTypeTreeNodeSourceId) {
        UniquePtrSourceIdValueTypeTreeNodeSourceId::destroy_source_id(this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueTypeTreeNodeSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueTypeTreeNodeSourcePosition) {
        UniquePtrSourceIdValueTypeTreeNodeSourcePosition::destroy_25(this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueTypeTreeNodeDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueTypeTreeNodeDeclarable) {
        UniquePtrSourceIdValueTypeTreeNodeDeclarable::destroy_25(this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueTypeTreeNodePerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueTypeTreeNodePerFileStreams) {
        UniquePtrSourceIdValueTypeTreeNodePerFileStreams::destroy_14(this)
    }
}

impl rt::Destroy for UniquePtrSourceIdValueTypeTreeNodePublishDiagnosticsNotification {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdValueTypeTreeNodePublishDiagnosticsNotification) {
        UniquePtrSourceIdValueTypeTreeNodePublishDiagnosticsNotification::destroy_14(this)
    }
}

impl rt::Destroy for UniquePtrTorqueMacroPtrPairTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTorqueMacroPtrPairTreeNode) {
        UniquePtrTorqueMacroPtrPairTreeNode::destroy_13(this)
    }
}

impl rt::Destroy for UniquePtrCppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppInclude) { UniquePtrCppInclude::destroy_14(this) }
}

impl rt::Destroy for UniquePtrSourceIdTreeNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSourceIdTreeNode) { UniquePtrSourceIdTreeNode::destroy_13(this) }
}

impl rt::Destroy for UniquePtrJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJsonObject) { UniquePtrJsonObject::destroy_json_value(this) }
}

impl rt::Destroy for UniquePtrJsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrJsonArray) { UniquePtrJsonArray::destroy_json_value_allocator(this) }
}

impl rt::Destroy for UniquePtrInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstanceTypeTree) { UniquePtrInstanceTypeTree::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrAbstractType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAbstractType) { UniquePtrAbstractType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAbstractTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAbstractTypeDeclaration) {
        UniquePtrAbstractTypeDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAggregateType) { UniquePtrAggregateType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAssertStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAssertStatement) { UniquePtrAssertStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrAssignmentExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAssignmentExpression) {
        UniquePtrAssignmentExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAssumeTypeImpossibleExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAssumeTypeImpossibleExpression) {
        UniquePtrAssumeTypeImpossibleExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrAstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrAstNode) { UniquePtrAstNode::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicTypeExpression) {
        UniquePtrBasicTypeExpression::destroy::<(), (), ()>(this)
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

impl rt::Destroy for UniquePtrBitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBitFieldStructDeclaration) {
        UniquePtrBitFieldStructDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBitFieldStructType) {
        UniquePtrBitFieldStructType::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrBlockPtrPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrPtr) { UniquePtrBlockPtrPtr::destroy_26(this) }
}

impl rt::Destroy for UniquePtrBlockStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockStatement) { UniquePtrBlockStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBreakStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBreakStatement) { UniquePtrBreakStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltin) { UniquePtrBuiltin::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallExpression) { UniquePtrCallExpression::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCallMethodExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCallMethodExpression) {
        UniquePtrCallMethodExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrClassBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassBody) { UniquePtrClassBody::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrClassDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassDeclaration) { UniquePtrClassDeclaration::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassType) { UniquePtrClassType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrConditionalExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConditionalExpression) {
        UniquePtrConditionalExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrConstDeclaration) { UniquePtrConstDeclaration::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrContinueStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrContinueStatement) { UniquePtrContinueStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrCppIncludeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrCppIncludeDeclaration) {
        UniquePtrCppIncludeDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrDebugStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDebugStatement) { UniquePtrDebugStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDeclarable) { UniquePtrDeclarable::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrDereferenceExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrDereferenceExpression) {
        UniquePtrDereferenceExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrElementAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrElementAccessExpression) {
        UniquePtrElementAccessExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExpressionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExpressionStatement) {
        UniquePtrExpressionStatement::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternConstDeclaration) {
        UniquePtrExternConstDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternConstant) { UniquePtrExternConstant::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternMacro) { UniquePtrExternMacro::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrExternalBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalBuiltinDeclaration) {
        UniquePtrExternalBuiltinDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternalMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalMacroDeclaration) {
        UniquePtrExternalMacroDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrExternalRuntimeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrExternalRuntimeDeclaration) {
        UniquePtrExternalRuntimeDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFieldAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFieldAccessExpression) {
        UniquePtrFieldAccessExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrFloatingPointLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFloatingPointLiteralExpression) {
        UniquePtrFloatingPointLiteralExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrForLoopStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrForLoopStatement) { UniquePtrForLoopStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrFunctionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrFunctionTypeExpression) {
        UniquePtrFunctionTypeExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGenericCallable) { UniquePtrGenericCallable::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrGenericCallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGenericCallableDeclaration) {
        UniquePtrGenericCallableDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGenericType) { UniquePtrGenericType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrGenericTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGenericTypeDeclaration) {
        UniquePtrGenericTypeDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrGlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGlobalContext) { UniquePtrGlobalContext::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrGotoStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrGotoStatement) { UniquePtrGotoStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdentifier) { UniquePtrIdentifier::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIdentifierExpression) {
        UniquePtrIdentifierExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIfStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIfStatement) { UniquePtrIfStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIncrementDecrementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIncrementDecrementExpression) {
        UniquePtrIncrementDecrementExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrInstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrInstructionBase) { UniquePtrInstructionBase::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIntegerLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIntegerLiteralExpression) {
        UniquePtrIntegerLiteralExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIntrinsic {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIntrinsic) { UniquePtrIntrinsic::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrIntrinsicCallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIntrinsicCallExpression) {
        UniquePtrIntrinsicCallExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrIntrinsicDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrIntrinsicDeclaration) {
        UniquePtrIntrinsicDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLogicalAndExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLogicalAndExpression) {
        UniquePtrLogicalAndExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrLogicalOrExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrLogicalOrExpression) {
        UniquePtrLogicalOrExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrMethod {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMethod) { UniquePtrMethod::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNamespace) { UniquePtrNamespace::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNamespaceConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNamespaceConstant) { UniquePtrNamespaceConstant::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrNamespaceDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNamespaceDeclaration) {
        UniquePtrNamespaceDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrNewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrNewExpression) { UniquePtrNewExpression::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrParseResultHolderBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrParseResultHolderBase) {
        UniquePtrParseResultHolderBase::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrPrecomputedTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrPrecomputedTypeExpression) {
        UniquePtrPrecomputedTypeExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrReturnStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrReturnStatement) { UniquePtrReturnStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRule) { UniquePtrRule::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrRuntimeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrRuntimeFunction) { UniquePtrRuntimeFunction::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSpecializationDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSpecializationDeclaration) {
        UniquePtrSpecializationDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrSpreadExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSpreadExpression) { UniquePtrSpreadExpression::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStatementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStatementExpression) {
        UniquePtrStatementExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStringLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringLiteralExpression) {
        UniquePtrStringLiteralExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStructDeclaration) { UniquePtrStructDeclaration::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStructExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStructExpression) { UniquePtrStructExpression::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStructType) { UniquePtrStructType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrSymbol) { UniquePtrSymbol::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrTailCallStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTailCallStatement) { UniquePtrTailCallStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTopType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTopType) { UniquePtrTopType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTorqueBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTorqueBuiltinDeclaration) {
        UniquePtrTorqueBuiltinDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTorqueMacro) { UniquePtrTorqueMacro::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTorqueMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTorqueMacroDeclaration) {
        UniquePtrTorqueMacroDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTryHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTryHandler) { UniquePtrTryHandler::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTryLabelExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTryLabelExpression) {
        UniquePtrTryLabelExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrType) { UniquePtrType::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTypeAlias {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeAlias) { UniquePtrTypeAlias::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrTypeAliasDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeAliasDeclaration) {
        UniquePtrTypeAliasDeclaration::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrTypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrTypeOracle) { UniquePtrTypeOracle::destroy_2::<()>(this) }
}

impl rt::Destroy for UniquePtrUnionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnionTypeExpression) {
        UniquePtrUnionTypeExpression::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrVarDeclarationStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVarDeclarationStatement) {
        UniquePtrVarDeclarationStatement::destroy::<(), (), ()>(this)
    }
}

impl rt::Destroy for UniquePtrWhileStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrWhileStatement) { UniquePtrWhileStatement::destroy::<(), (), ()>(this) }
}

impl rt::Destroy for UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray) {
        UniquePtrClassTypePtrHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray) {
        UniquePtrMacroPtrHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayClassType) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayClassType::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayDeclarable) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayDeclarable::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayExpression::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField_2) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayField_2::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayValue) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayValue::destroy(this)
    }
}

impl rt::Destroy for UniquePtrBasicString_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_2) { UniquePtrBasicString_2::destroy(this) }
}

impl rt::Destroy for UniquePtrBasicString_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_6) { UniquePtrBasicString_6::destroy(this) }
}

impl rt::Destroy for UniquePtrBasicString_7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_7) { UniquePtrBasicString_7::destroy(this) }
}

impl rt::Destroy for UniquePtrBasicString_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_8) { UniquePtrBasicString_8::destroy(this) }
}

impl rt::Destroy for UniquePtrBasicString_11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_11) { UniquePtrBasicString_11::destroy(this) }
}

impl rt::Destroy for UniquePtrBasicString_13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBasicString_13) { UniquePtrBasicString_13::destroy(this) }
}

impl rt::Destroy for UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray) {
        UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray_2) {
        UniquePtrVectorHashValueTypeHashNodePtrHashNodeBasePtrArray_2::destroy(this)
    }
}

impl rt::Destroy for UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9) {
        UniquePtrUsizeHashValueTypeHashNodePtrHashNodeBasePtrArray_9::destroy(this)
    }
}

impl rt::Destroy for UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable) {
        UniquePtrHashValueTypeHashNodePtrHashNodeBasePtrArrayCallable::destroy(this)
    }
}

impl rt::Destroy for UniquePtrStringHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrStringHashNodePtrHashNodeBasePtrArray) {
        UniquePtrStringHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray) {
        UniquePtrBlockPtrHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrBuiltinPointerTypeHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrBuiltinPointerTypeHashNodePtrHashNodeBasePtrArray) {
        UniquePtrBuiltinPointerTypeHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

impl rt::Destroy for UniquePtrUnionTypeHashNodePtrHashNodeBasePtrArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut UniquePtrUnionTypeHashNodePtrHashNodeBasePtrArray) {
        UniquePtrUnionTypeHashNodePtrHashNodeBasePtrArray::destroy(this)
    }
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_optional(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<AbstractTypeFlag, i32>,
    __args_4: optional<*mut TypeExpression>,
    __args_5: *mut OptionalStringBasicString,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(p, *__args, __args_2, __args_3, __args_4, {
            OptionalStringBasicString::construct_move(t.p(), __args_5);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_string_basic_string_abstract_type_flags(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<AbstractTypeFlag, i32>,
    __args_4: *mut TypeExpression,
    __args_5: *mut basic_string<i8>,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            optional::<*mut TypeExpression>::from_v(__args_4),
            {
                OptionalStringBasicString::construct_from_v(t.p(), __args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t_type_expression_ptr_optional(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: optional<*mut TypeExpression>,
    __args_5: nullopt_t,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(__args_3),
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
    __args_5: *mut basic_string<i8>,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(__args_3),
            __args_4,
            {
                OptionalStringBasicString::construct_from_v(t.p(), __args_5);
                t.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_abstract_type_declaration_nullopt_t_type_expression_ptr(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: *mut TypeExpression,
    __args_5: nullopt_t,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(__args_3),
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
    __args_5: *mut basic_string<i8>,
) -> UniquePtrAbstractTypeDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAbstractTypeDeclaration::with_p({
        let p = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::construct(
            p,
            *__args,
            __args_2,
            <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(__args_3),
            optional::<*mut TypeExpression>::from_v(__args_4),
            {
                OptionalStringBasicString::construct_from_v(t.p(), __args_5);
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
) -> UniquePtrAssignmentExpression {
    rt::temp!(t, OptionalStringBasicString);
    UniquePtrAssignmentExpression::with_p({
        let p = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;

        AssignmentExpression::construct_with_op(
            p,
            *__args,
            __args_2,
            {
                OptionalStringBasicString::construct_move(t.p(), __args_3);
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
) -> UniquePtrAssignmentExpression {
    UniquePtrAssignmentExpression::with_p({
        let p = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;

        AssignmentExpression::construct(p, *__args, __args_2, __args_3 as *mut Expression);
        p
    })
}

#[inline]
pub unsafe fn make_unique_local_value(
    __args: *mut BindingsManager<LocalValue>,
    __args_2: *mut basic_string<i8>,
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
    __args_4: *mut VectorBitFieldDeclaration,
    __args_5: *mut OptionalStringBasicString,
) -> UniquePtrBitFieldStructDeclaration {
    rt::temp!(t, VectorBitFieldDeclaration);
    rt::temp!(t_2, OptionalStringBasicString);
    UniquePtrBitFieldStructDeclaration::with_p({
        let p = rt::operator_new(size_of::<BitFieldStructDeclaration>()) as *mut BitFieldStructDeclaration;

        BitFieldStructDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = VectorBitFieldDeclaration::new_move(__args_4);
                t.live()
            },
            {
                OptionalStringBasicString::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_block_statement(__args: *mut SourcePosition) -> UniquePtrBlockStatement {
    rt::temp!(t, VectorStatementPtrAllocator_2);
    rt::temp!(t_2, VectorStatementPtrAllocator_2);
    UniquePtrBlockStatement::with_p(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, false, {
            *t_2.p() = VectorStatementPtrAllocator_2::new();
            t_2.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_class_body(
    __args: *mut SourcePosition,
    __args_2: *mut VectorDeclarationPtrAllocator,
    __args_3: *mut VectorClassFieldExpression,
) -> UniquePtrClassBody {
    rt::temp!(t, VectorDeclarationPtrAllocator);
    rt::temp!(t_2, VectorClassFieldExpression);
    rt::temp!(t_3, VectorDeclarationPtrAllocator);
    rt::temp!(t_4, VectorClassFieldExpression);
    UniquePtrClassBody::with_p(rt::new_at(
        rt::operator_new(size_of::<ClassBody>()) as *mut ClassBody,
        ClassBody::new(
            *__args,
            {
                *t_3.p() = VectorDeclarationPtrAllocator::new_move(__args_2);
                t_3.live()
            },
            {
                *t_4.p() = VectorClassFieldExpression::new_move(__args_3);
                t_4.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_class_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<ClassFlag, i32>,
    __args_4: *mut TypeExpression,
    __args_5: *mut OptionalStringBasicString,
    __args_6: *mut VectorDeclarationPtrAllocator,
    __args_7: *mut VectorClassFieldExpression,
    __args_8: *mut InstanceTypeConstraints,
) -> UniquePtrClassDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, VectorDeclarationPtrAllocator);
    rt::temp!(t_3, VectorClassFieldExpression);
    UniquePtrClassDeclaration::with_p({
        let p = rt::operator_new(size_of::<ClassDeclaration>()) as *mut ClassDeclaration;

        ClassDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                OptionalStringBasicString::construct_move(t.p(), __args_5);
                t.live()
            },
            {
                *t_2.p() = VectorDeclarationPtrAllocator::new_move(__args_6);
                t_2.live()
            },
            {
                *t_3.p() = VectorClassFieldExpression::new_move(__args_7);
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
) -> UniquePtrConstDeclaration {
    UniquePtrConstDeclaration::with_p(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()) as *mut ConstDeclaration,
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_cpp_include_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut IncludeSelector,
) -> UniquePtrCppIncludeDeclaration {
    rt::temp!(t, basic_string<i8>);
    UniquePtrCppIncludeDeclaration::with_p({
        let p = rt::operator_new(size_of::<CppIncludeDeclaration>()) as *mut CppIncludeDeclaration;

        CppIncludeDeclaration::construct(
            p,
            *__args,
            {
                <basic_string<i8>>::construct_move(t.p(), __args_2);
                t.live()
            },
            *__args_3,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_extern_const_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut BasicTypeExpression,
    __args_4: *mut basic_string<i8>,
) -> UniquePtrExternConstDeclaration {
    rt::temp!(t, basic_string<i8>);
    UniquePtrExternConstDeclaration::with_p({
        let p = rt::operator_new(size_of::<ExternConstDeclaration>()) as *mut ExternConstDeclaration;

        ExternConstDeclaration::construct(p, *__args, __args_2, __args_3 as *mut TypeExpression, {
            <basic_string<i8>>::construct_move(t.p(), __args_4);
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_external_builtin_declaration(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: bool,
    __args_4: *mut Identifier,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
) -> UniquePtrExternalBuiltinDeclaration {
    rt::temp!(t, ParameterList);
    UniquePtrExternalBuiltinDeclaration::with_p({
        let p = rt::operator_new(size_of::<ExternalBuiltinDeclaration>()) as *mut ExternalBuiltinDeclaration;

        ExternalBuiltinDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                ParameterList::construct_move(t.p(), __args_5);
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
    __args_3: *mut basic_string<i8>,
    __args_4: *mut *mut Identifier,
    __args_5: *mut OptionalStringBasicString,
    __args_6: *mut ParameterList,
    __args_7: *mut *mut TypeExpression,
    __args_8: *mut VectorLabelAndTypes,
) -> UniquePtrExternalMacroDeclaration {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, OptionalStringBasicString);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, VectorLabelAndTypes);
    UniquePtrExternalMacroDeclaration::with_p({
        let p = rt::operator_new(size_of::<ExternalMacroDeclaration>()) as *mut ExternalMacroDeclaration;

        ExternalMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            {
                <basic_string<i8>>::construct_move(t.p(), __args_3);
                t.live()
            },
            *__args_4,
            {
                OptionalStringBasicString::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
            {
                ParameterList::construct_move(t_3.p(), __args_6);
                t_3.live()
            },
            *__args_7,
            {
                *t_4.p() = VectorLabelAndTypes::new_move(__args_8);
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
) -> UniquePtrExternalRuntimeDeclaration {
    rt::temp!(t, ParameterList);
    UniquePtrExternalRuntimeDeclaration::with_p({
        let p = rt::operator_new(size_of::<ExternalRuntimeDeclaration>()) as *mut ExternalRuntimeDeclaration;

        ExternalRuntimeDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                ParameterList::construct_move(t.p(), __args_4);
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
) -> UniquePtrForLoopStatement {
    UniquePtrForLoopStatement::with_p({
        let p = rt::operator_new(size_of::<ForLoopStatement>()) as *mut ForLoopStatement;

        ForLoopStatement::construct(p, *__args, __args_2, __args_3, __args_4, __args_5);
        p
    })
}

#[inline]
pub unsafe fn make_unique_goto_statement(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut VectorExpressionPtrAllocator_2,
) -> UniquePtrGotoStatement {
    UniquePtrGotoStatement::with_p({
        let p = rt::operator_new(size_of::<GotoStatement>()) as *mut GotoStatement;

        GotoStatement::construct(p, *__args, __args_2, __args_3);
        p
    })
}

#[inline]
pub unsafe fn make_unique_identifier(__args: *mut SourcePosition, __args_2: *const i8) -> UniquePtrIdentifier {
    rt::temp!(t, basic_string<i8>);
    UniquePtrIdentifier::with_p({
        let p = rt::operator_new(size_of::<Identifier>()) as *mut Identifier;

        Identifier::construct(p, *__args, {
            <basic_string<i8>>::construct_with_s(t.p(), __args_2, rt::zeroed!(allocator<i8>));
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_identifier_expression_string(
    __args: *mut SourcePosition,
    __args_2: *mut VectorStringAllocator,
    __args_3: *mut *mut Identifier,
) -> UniquePtrIdentifierExpression {
    rt::temp!(t, VectorStringAllocator);
    rt::temp!(t_2, VectorTypeExpression);
    rt::temp!(t_3, VectorStringAllocator);
    rt::temp!(t_4, VectorTypeExpression);
    UniquePtrIdentifierExpression::with_p(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::with_namespace_qualification(
            *__args,
            {
                *t_3.p() = VectorStringAllocator::new_move(__args_2);
                t_3.live()
            },
            *__args_3,
            {
                *t_4.p() = VectorTypeExpression::new();
                t_4.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_identifier_expression_identifier(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
) -> UniquePtrIdentifierExpression {
    rt::temp!(t, VectorTypeExpression);
    rt::temp!(t_2, VectorTypeExpression);
    UniquePtrIdentifierExpression::with_p(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new(*__args, __args_2, {
            *t_2.p() = VectorTypeExpression::new();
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
) -> UniquePtrIntrinsicDeclaration {
    rt::temp!(t, ParameterList);
    UniquePtrIntrinsicDeclaration::with_p({
        let p = rt::operator_new(size_of::<IntrinsicDeclaration>()) as *mut IntrinsicDeclaration;

        IntrinsicDeclaration::construct(
            p,
            *__args,
            __args_2,
            {
                ParameterList::construct_move(t.p(), __args_3);
                t.live()
            },
            *__args_4,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_namespace(__args: *const i8) -> UniquePtrNamespace {
    rt::temp!(t, basic_string<i8>);
    UniquePtrNamespace::with_p({
        let p = rt::operator_new(size_of::<Namespace>()) as *mut Namespace;

        Namespace::construct(p, {
            <basic_string<i8>>::construct_with_s(t.p(), __args, rt::zeroed!(allocator<i8>));
            t.live()
        });
        p
    })
}

#[inline]
pub unsafe fn make_unique_namespace_declaration(
    __args: *mut SourcePosition,
    __args_2: *mut basic_string<i8>,
    __args_3: *mut VectorDeclarationPtrAllocator,
) -> UniquePtrNamespaceDeclaration {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, VectorDeclarationPtrAllocator);
    UniquePtrNamespaceDeclaration::with_p({
        let p = rt::operator_new(size_of::<NamespaceDeclaration>()) as *mut NamespaceDeclaration;

        NamespaceDeclaration::construct(
            p,
            *__args,
            {
                <basic_string<i8>>::construct_move(t.p(), __args_2);
                t.live()
            },
            {
                *t_2.p() = VectorDeclarationPtrAllocator::new_move(__args_3);
                t_2.live()
            },
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_new_expression(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut VectorNameAndExpression,
    __args_4: *mut bool,
) -> UniquePtrNewExpression {
    rt::temp!(t, VectorNameAndExpression);
    rt::temp!(t_2, VectorNameAndExpression);
    UniquePtrNewExpression::with_p(rt::new_at(
        rt::operator_new(size_of::<NewExpression>()) as *mut NewExpression,
        NewExpression::new(
            *__args,
            __args_2,
            {
                *t_2.p() = VectorNameAndExpression::new_move(__args_3);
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
) -> UniquePtrPrecomputedTypeExpression {
    UniquePtrPrecomputedTypeExpression::with_p(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2 as *const Type),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_expression(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> UniquePtrReturnStatement {
    UniquePtrReturnStatement::with_p(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional::<*mut Expression>::from_v(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_return_statement_intrinsic_call_expression(
    __args: *mut SourcePosition,
    __args_2: *mut IntrinsicCallExpression,
) -> UniquePtrReturnStatement {
    UniquePtrReturnStatement::with_p(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional::<*mut Expression>::from_v_ptr::<IntrinsicCallExpression>(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_specialization_declaration_return_statement(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut VectorTypeExpression,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut VectorLabelAndTypes,
    __args_8: *mut *mut ReturnStatement,
) -> UniquePtrSpecializationDeclaration {
    rt::temp!(t, VectorTypeExpression);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, VectorLabelAndTypes);
    UniquePtrSpecializationDeclaration::with_p({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = VectorTypeExpression::new_move(__args_4);
                t.live()
            },
            {
                ParameterList::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = VectorLabelAndTypes::new_move(__args_7);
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
    __args_4: *mut VectorTypeExpression,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut VectorLabelAndTypes,
    __args_8: *mut *mut Statement,
) -> UniquePtrSpecializationDeclaration {
    rt::temp!(t, VectorTypeExpression);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, VectorLabelAndTypes);
    UniquePtrSpecializationDeclaration::with_p({
        let p = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                *t.p() = VectorTypeExpression::new_move(__args_4);
                t.live()
            },
            {
                ParameterList::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = VectorLabelAndTypes::new_move(__args_7);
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
) -> UniquePtrTorqueBuiltinDeclaration {
    rt::temp!(t, ParameterList);
    rt::temp!(t_2, OptionalStringBasicString);
    UniquePtrTorqueBuiltinDeclaration::with_p({
        let p = rt::operator_new(size_of::<TorqueBuiltinDeclaration>()) as *mut TorqueBuiltinDeclaration;

        TorqueBuiltinDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                ParameterList::construct_move(t.p(), __args_5);
                t.live()
            },
            *__args_6,
            *__args_7,
            *__args_8,
            {
                OptionalStringBasicString::construct_move(t_2.p(), __args_9);
                t_2.live()
            },
            *__args_10,
        );
        p
    })
}

#[inline]
pub unsafe fn make_unique_torque_macro_declaration_statement_ptr_optional(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut OptionalStringBasicString,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut VectorLabelAndTypes,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut optional<*mut Statement>,
) -> UniquePtrTorqueMacroDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, VectorLabelAndTypes);
    UniquePtrTorqueMacroDeclaration::with_p({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                OptionalStringBasicString::construct_move(t.p(), __args_4);
                t.live()
            },
            {
                ParameterList::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = VectorLabelAndTypes::new_move(__args_7);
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
pub unsafe fn make_unique_torque_macro_declaration_statement_ptr(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut OptionalStringBasicString,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut VectorLabelAndTypes,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut *mut Statement,
) -> UniquePtrTorqueMacroDeclaration {
    rt::temp!(t, OptionalStringBasicString);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, VectorLabelAndTypes);
    UniquePtrTorqueMacroDeclaration::with_p({
        let p = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::construct(
            p,
            *__args,
            __args_2,
            __args_3,
            {
                OptionalStringBasicString::construct_move(t.p(), __args_4);
                t.live()
            },
            {
                ParameterList::construct_move(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_3.p() = VectorLabelAndTypes::new_move(__args_7);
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
) -> UniquePtrTryHandler {
    UniquePtrTryHandler::with_p({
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
) -> UniquePtrTryHandler {
    UniquePtrTryHandler::with_p({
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
) -> UniquePtrTryLabelExpression {
    UniquePtrTryLabelExpression::with_p(rt::new_at(
        rt::operator_new(size_of::<TryLabelExpression>()) as *mut TryLabelExpression,
        TryLabelExpression::new(*__args, __args_2 as *mut Expression, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_union_type_expression(
    __args: *mut SourcePosition,
    __args_2: *mut BasicTypeExpression,
    __args_3: *mut BasicTypeExpression,
) -> UniquePtrUnionTypeExpression {
    UniquePtrUnionTypeExpression::with_p(rt::new_at(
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
) -> UniquePtrVarDeclarationStatement {
    UniquePtrVarDeclarationStatement::with_p(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional::<*mut TypeExpression>::from_nullopt_t_nullopt_t_3(__args_4),
            optional::<*mut Expression>::from_v(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_var_declaration_statement_type_expression_ptr_optional(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: optional<*mut TypeExpression>,
    __args_5: *mut Expression,
) -> UniquePtrVarDeclarationStatement {
    UniquePtrVarDeclarationStatement::with_p(rt::new_at(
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
pub unsafe fn make_unique_var_declaration_statement_type_expression_ptr(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut TypeExpression,
    __args_5: *mut Expression,
) -> UniquePtrVarDeclarationStatement {
    UniquePtrVarDeclarationStatement::with_p(rt::new_at(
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
pub unsafe fn __allocate_unique_temporary_buffer(mut __count: isize) -> UniquePtrExternMacroPtr {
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
    UniquePtrExternMacroPtr::with_p_move(ptr, __temporary_buffer_deleter::<*const ExternMacro>::with_count(__count))
}
