// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/unique_ptr.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__hash_table::{
    __bucket_list_deallocator_0095, __bucket_list_deallocator_6f60, __bucket_list_deallocator_b6cf,
    __bucket_list_deallocator_fb24, __hash_node_459f, __hash_node_5ff8, __hash_node_9506, __hash_node_base_5e66,
    __hash_node_base_9383, __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_base_db03,
    __hash_node_destructor_3557, __hash_node_destructor_73da, __hash_node_destructor_a84b, __hash_node_string_void_ptr,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::allocator_destructor::__allocator_destructor_allocator_string;
use crate::lib::__memory::destruct_n::__destruct_n;
use crate::lib::__memory::unique_ptr::{
    __unique_ptr_array_bounds_stateless, unique_ptr_23fa, unique_ptr_2c64, unique_ptr_3daf, unique_ptr_473f,
    unique_ptr_4f2c, unique_ptr_ab0b, unique_ptr_adb2, unique_ptr_d3c8, unique_ptr_f3c8, unique_ptr_f517,
    unique_ptr_ff13, unique_ptr_string_ptr_7010,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__tree::{
    __tree_2d39___tree_deleter, __tree_node_2ade, __tree_node_7f6d, __tree_node_destructor_de30,
    __tree_node_destructor_ed72, __tree_node_destructor_f96f, __tree_node_string_void_ptr,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, AbstractTypeDeclaration_vtable, AssertStatement, AssertStatement_AssertKind,
    AssertStatement_vtable, AssignmentExpression, AssignmentExpression_vtable, AssumeTypeImpossibleExpression,
    AssumeTypeImpossibleExpression_vtable, AstNode, AstNode_vtable, BasicTypeExpression, BasicTypeExpression_vtable,
    BitFieldStructDeclaration, BitFieldStructDeclaration_vtable, BlockStatement, BlockStatement_vtable, BreakStatement,
    BreakStatement_vtable, CallExpression, CallExpression_vtable, CallMethodExpression, CallMethodExpression_vtable,
    CallableDeclaration, ClassBody, ClassBody_vtable, ClassDeclaration, ClassDeclaration_vtable, ConditionalExpression,
    ConditionalExpression_vtable, ConstDeclaration, ConstDeclaration_vtable, ContinueStatement,
    ContinueStatement_vtable, CppIncludeDeclaration, CppIncludeDeclaration_vtable, DebugStatement, DebugStatement_Kind,
    DebugStatement_vtable, DereferenceExpression, DereferenceExpression_vtable, ElementAccessExpression,
    ElementAccessExpression_vtable, Expression, ExpressionStatement, ExpressionStatement_vtable,
    ExternConstDeclaration, ExternConstDeclaration_vtable, ExternalBuiltinDeclaration,
    ExternalBuiltinDeclaration_vtable, ExternalMacroDeclaration, ExternalMacroDeclaration_vtable,
    ExternalRuntimeDeclaration, ExternalRuntimeDeclaration_vtable, FieldAccessExpression, FieldAccessExpression_vtable,
    FloatingPointLiteralExpression, FloatingPointLiteralExpression_vtable, ForLoopStatement, ForLoopStatement_vtable,
    FunctionTypeExpression, FunctionTypeExpression_vtable, GenericCallableDeclaration,
    GenericCallableDeclaration_vtable, GenericTypeDeclaration, GenericTypeDeclaration_vtable, GotoStatement,
    GotoStatement_vtable, Identifier, IdentifierExpression, IdentifierExpression_vtable, Identifier_vtable,
    IfStatement, IfStatement_vtable, IncludeSelector, IncrementDecrementExpression,
    IncrementDecrementExpression_vtable, IncrementDecrementOperator, InstanceTypeConstraints, IntegerLiteralExpression,
    IntegerLiteralExpression_vtable, IntrinsicCallExpression, IntrinsicCallExpression_vtable, IntrinsicDeclaration,
    IntrinsicDeclaration_vtable, LogicalAndExpression, LogicalAndExpression_vtable, LogicalOrExpression,
    LogicalOrExpression_vtable, NamespaceDeclaration, NamespaceDeclaration_vtable, NewExpression, NewExpression_vtable,
    ParameterList, PrecomputedTypeExpression, PrecomputedTypeExpression_vtable, ReturnStatement,
    ReturnStatement_vtable, SpecializationDeclaration, SpecializationDeclaration_vtable, SpreadExpression,
    SpreadExpression_vtable, Statement, StatementExpression, StatementExpression_vtable, StringLiteralExpression,
    StringLiteralExpression_vtable, StructDeclaration, StructDeclaration_vtable, StructExpression,
    StructExpression_vtable, TailCallStatement, TailCallStatement_vtable, TorqueBuiltinDeclaration,
    TorqueBuiltinDeclaration_vtable, TorqueMacroDeclaration, TorqueMacroDeclaration_vtable, TryHandler,
    TryHandler_HandlerKind, TryHandler_vtable, TryLabelExpression, TryLabelExpression_vtable, TypeAliasDeclaration,
    TypeAliasDeclaration_vtable, TypeDeclaration, TypeExpression, UnionTypeExpression, UnionTypeExpression_vtable,
    VarDeclarationStatement, VarDeclarationStatement_vtable, WhileStatement, WhileStatement_vtable,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::constants::AbstractTypeFlag;
use crate::src::torque::copies::lib::__hash_table::{
    __bucket_list_deallocator_08a7, __bucket_list_deallocator_08ef, __bucket_list_deallocator_191f,
    __bucket_list_deallocator_290e, __bucket_list_deallocator_5c5e, __bucket_list_deallocator_5c97,
    __bucket_list_deallocator_8342, __bucket_list_deallocator_84da, __bucket_list_deallocator_a69a,
    __bucket_list_deallocator_b756, __bucket_list_deallocator_b79c, __bucket_list_deallocator_d691,
    __bucket_list_deallocator_e3e5, __bucket_list_deallocator_e82d, __bucket_list_deallocator_e918,
    __bucket_list_deallocator_f83b, __bucket_list_deallocator_f97e, __bucket_list_deallocator_f992, __hash_node_0053,
    __hash_node_0906, __hash_node_0dda, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1, __hash_node_3120,
    __hash_node_57fd, __hash_node_8139, __hash_node_8859, __hash_node_Block_ptr_void_ptr,
    __hash_node_BuiltinPointerType_void_ptr, __hash_node_UnionType_void_ptr, __hash_node_base_0385,
    __hash_node_base_1db0, __hash_node_base_3f9f, __hash_node_base_57c6, __hash_node_base_5ed9, __hash_node_base_6e6e,
    __hash_node_base_889a, __hash_node_base_8b6f, __hash_node_base_92e5, __hash_node_base_9947, __hash_node_base_afdb,
    __hash_node_base_b6af, __hash_node_base_c57a, __hash_node_base_d0b8, __hash_node_base_d60a, __hash_node_base_deba,
    __hash_node_base_e817, __hash_node_base_f157, __hash_node_const_ClassType_ptr_void_ptr,
    __hash_node_const_Macro_ptr_void_ptr, __hash_node_d4ca, __hash_node_destructor_022c, __hash_node_destructor_0eee,
    __hash_node_destructor_2a34, __hash_node_destructor_2beb, __hash_node_destructor_4a5c, __hash_node_destructor_56b4,
    __hash_node_destructor_5f64, __hash_node_destructor_6199, __hash_node_destructor_68c9, __hash_node_destructor_7f58,
    __hash_node_destructor_a145, __hash_node_destructor_ae10, __hash_node_destructor_c28e, __hash_node_destructor_da7d,
    __hash_node_destructor_daab, __hash_node_destructor_eb78, __hash_node_destructor_f611, __hash_node_destructor_fb22,
    __hash_node_f7c6,
};
use crate::src::torque::copies::lib::__memory::allocator_destructor::__allocator_destructor_allocator_Block_ptr;
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __to_address_2e35, __to_address_2f4e, __to_address_3c70, __to_address_4ddc, __to_address_6e78, __to_address_724a,
    __to_address_792b, __to_address_794f, __to_address_7c2b, __to_address_7e9c, __to_address_8d92, __to_address_bd26,
    __to_address_c6d6, __to_address_c6f1, __to_address_c7d6, __to_address_c87d, __to_address_c9d1, __to_address_d009,
    __to_address_d94b, __to_address_f3b6, __to_address_fd2d,
};
use crate::src::torque::copies::lib::__memory::unique_temporary_buffer::__temporary_buffer_deleter_const_ExternMacro_ptr;
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Expression_ptr, optional_Statement_ptr, optional_TypeExpression_ptr,
};
use crate::src::torque::copies::lib::__tree::{
    __tree_const_Type_ptr_5ef6___tree_deleter, __tree_node_0463, __tree_node_087f, __tree_node_0a9b, __tree_node_154f,
    __tree_node_327a, __tree_node_4225, __tree_node_5506, __tree_node_626b, __tree_node_6fc0, __tree_node_81d5,
    __tree_node_9539, __tree_node_CppInclude_void_ptr, __tree_node_SourceId_void_ptr,
    __tree_node___value_type_fn_Symbol_void_ptr, __tree_node_a8af, __tree_node_c194, __tree_node_c5c5,
    __tree_node_c7d7, __tree_node_const_Item_ptr_void_ptr, __tree_node_const_Type_ptr_void_ptr, __tree_node_d861,
    __tree_node_dac4, __tree_node_db3d, __tree_node_destructor_24ef, __tree_node_destructor_2f74,
    __tree_node_destructor_3025, __tree_node_destructor_35d5, __tree_node_destructor_3916, __tree_node_destructor_394a,
    __tree_node_destructor_4358, __tree_node_destructor_46a8, __tree_node_destructor_50d6, __tree_node_destructor_5247,
    __tree_node_destructor_53f6, __tree_node_destructor_5419, __tree_node_destructor_64ae, __tree_node_destructor_699e,
    __tree_node_destructor_6ea4, __tree_node_destructor_7155, __tree_node_destructor_86ad, __tree_node_destructor_938c,
    __tree_node_destructor_9f76, __tree_node_destructor_a4d1, __tree_node_destructor_b612, __tree_node_destructor_c8d8,
    __tree_node_destructor_caea, __tree_node_destructor_d927, __tree_node_destructor_e750, __tree_node_destructor_e8d5,
    __tree_node_destructor_ee89, __tree_node_destructor_eed5, __tree_node_e12c, __tree_node_e233, __tree_node_ebfa,
    __tree_node_ef39, __tree_node_f607,
};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, vector_BitFieldDeclaration, vector_ClassFieldExpression,
    vector_Declaration_ptr, vector_Expression_ptr, vector_Identifier_ptr, vector_NameAndExpression,
    vector_Statement_ptr, vector_StructFieldExpression, vector_TypeExpression_ptr,
};
use crate::src::torque::copies::lib::initializer_list::initializer_list_Rule;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::copies::src::base::flags::{AbstractTypeFlags, ClassFlags, StructFlags};
use crate::src::torque::declarable::{
    Builtin, Builtin_vtable, Declarable, Declarable_vtable, ExternConstant, ExternConstant_vtable, ExternMacro,
    ExternMacro_vtable, GenericCallable, GenericCallable_vtable, GenericType, GenericType_vtable, Intrinsic,
    Intrinsic_vtable, Method, Method_vtable, Namespace, NamespaceConstant, NamespaceConstant_vtable, Namespace_vtable,
    RuntimeFunction, RuntimeFunction_vtable, TorqueMacro, TorqueMacro_vtable, TypeAlias, TypeAlias_vtable,
};
use crate::src::torque::earley_parser::{ParseResultHolderBase, ParseResultHolderBase_vtable, Rule, Symbol};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::implementation_visitor::{
    Binding_LocalLabel, Binding_LocalValue, BindingsManager_LocalLabel, BindingsManager_LocalValue, LocalLabel,
    LocalValue,
};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{InstructionBase, InstructionBase_vtable};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AbstractType_vtable, AggregateType, AggregateType_vtable, BitFieldStructType,
    BitFieldStructType_vtable, ClassType, ClassType_vtable, StructType, StructType_vtable, TopType, TopType_vtable,
    Type, Type_vtable,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_JsonObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_JsonArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InstanceTypeTree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AbstractType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AbstractTypeDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AggregateType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AssertStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AssignmentExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AssumeTypeImpossibleExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_AstNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BasicTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Binding_LocalLabel {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Binding_LocalValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BitFieldStructDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BitFieldStructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BlockStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_BreakStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Builtin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CallExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CallMethodExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ClassBody {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ClassDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ClassType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ConditionalExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ConstDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ContinueStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_CppIncludeDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DebugStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Declarable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_DereferenceExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ElementAccessExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExpressionStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternConstDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternConstant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternMacro {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternalBuiltinDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternalMacroDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ExternalRuntimeDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FieldAccessExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FloatingPointLiteralExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ForLoopStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_FunctionTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GenericCallable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GenericCallableDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GenericType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GenericTypeDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GlobalContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_GotoStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Identifier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IdentifierExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IfStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IncrementDecrementExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_InstructionBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IntegerLiteralExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Intrinsic {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IntrinsicCallExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_IntrinsicDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_LogicalAndExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_LogicalOrExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Method {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Namespace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_NamespaceConstant {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_NamespaceDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_NewExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ParseResultHolderBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_PrecomputedTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_ReturnStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Rule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_RuntimeFunction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SpecializationDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_SpreadExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StatementExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StringLiteralExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StructDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StructExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_StructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Symbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TailCallStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TopType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TorqueBuiltinDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TorqueMacro {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TorqueMacroDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TryHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TryLabelExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TypeAlias {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TypeAliasDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_TypeOracle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_UnionTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_VarDeclarationStatement {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_delete_WhileStatement {
    pub _empty: u8,
}

impl default_delete_AggregateType {
    #[inline]
    pub unsafe fn new_ClassType_0(p1: default_delete_ClassType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StructType_0(p1: default_delete_StructType) -> Self { Self { _empty: 0 } }
}

impl default_delete_AstNode {
    #[inline]
    pub unsafe fn new_AbstractTypeDeclaration_0(p1: default_delete_AbstractTypeDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_AssertStatement_0(p1: default_delete_AssertStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_AssignmentExpression_0(p1: default_delete_AssignmentExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_AssumeTypeImpossibleExpression_0(p1: default_delete_AssumeTypeImpossibleExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_BasicTypeExpression_0(p1: default_delete_BasicTypeExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_BitFieldStructDeclaration_0(p1: default_delete_BitFieldStructDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_BlockStatement_0(p1: default_delete_BlockStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_BreakStatement_0(p1: default_delete_BreakStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_CallExpression_0(p1: default_delete_CallExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_CallMethodExpression_0(p1: default_delete_CallMethodExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ClassBody_0(p1: default_delete_ClassBody) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ClassDeclaration_0(p1: default_delete_ClassDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ConditionalExpression_0(p1: default_delete_ConditionalExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ConstDeclaration_0(p1: default_delete_ConstDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ContinueStatement_0(p1: default_delete_ContinueStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_CppIncludeDeclaration_0(p1: default_delete_CppIncludeDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_DebugStatement_0(p1: default_delete_DebugStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_DereferenceExpression_0(p1: default_delete_DereferenceExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ElementAccessExpression_0(p1: default_delete_ElementAccessExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ExpressionStatement_0(p1: default_delete_ExpressionStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExternConstDeclaration_0(p1: default_delete_ExternConstDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExternalBuiltinDeclaration_0(p1: default_delete_ExternalBuiltinDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ExternalMacroDeclaration_0(p1: default_delete_ExternalMacroDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ExternalRuntimeDeclaration_0(p1: default_delete_ExternalRuntimeDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_FieldAccessExpression_0(p1: default_delete_FieldAccessExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_FloatingPointLiteralExpression_0(p1: default_delete_FloatingPointLiteralExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ForLoopStatement_0(p1: default_delete_ForLoopStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_FunctionTypeExpression_0(p1: default_delete_FunctionTypeExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_GenericCallableDeclaration_0(p1: default_delete_GenericCallableDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_GenericTypeDeclaration_0(p1: default_delete_GenericTypeDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_GotoStatement_0(p1: default_delete_GotoStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Identifier_0(p1: default_delete_Identifier) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_IdentifierExpression_0(p1: default_delete_IdentifierExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_IfStatement_0(p1: default_delete_IfStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_IncrementDecrementExpression_0(p1: default_delete_IncrementDecrementExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_IntegerLiteralExpression_0(p1: default_delete_IntegerLiteralExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_IntrinsicCallExpression_0(p1: default_delete_IntrinsicCallExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_IntrinsicDeclaration_0(p1: default_delete_IntrinsicDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_LogicalAndExpression_0(p1: default_delete_LogicalAndExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_LogicalOrExpression_0(p1: default_delete_LogicalOrExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_NamespaceDeclaration_0(p1: default_delete_NamespaceDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_NewExpression_0(p1: default_delete_NewExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_PrecomputedTypeExpression_0(p1: default_delete_PrecomputedTypeExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_ReturnStatement_0(p1: default_delete_ReturnStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_SpecializationDeclaration_0(p1: default_delete_SpecializationDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_SpreadExpression_0(p1: default_delete_SpreadExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StatementExpression_0(p1: default_delete_StatementExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StringLiteralExpression_0(p1: default_delete_StringLiteralExpression) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_StructDeclaration_0(p1: default_delete_StructDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_StructExpression_0(p1: default_delete_StructExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TailCallStatement_0(p1: default_delete_TailCallStatement) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TorqueBuiltinDeclaration_0(p1: default_delete_TorqueBuiltinDeclaration) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_TorqueMacroDeclaration_0(p1: default_delete_TorqueMacroDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TryHandler_0(p1: default_delete_TryHandler) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TryLabelExpression_0(p1: default_delete_TryLabelExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TypeAliasDeclaration_0(p1: default_delete_TypeAliasDeclaration) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_UnionTypeExpression_0(p1: default_delete_UnionTypeExpression) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_VarDeclarationStatement_0(p1: default_delete_VarDeclarationStatement) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_WhileStatement_0(p1: default_delete_WhileStatement) -> Self { Self { _empty: 0 } }
}

impl default_delete_Declarable {
    #[inline]
    pub unsafe fn new_Builtin_0(p1: default_delete_Builtin) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExternConstant_0(p1: default_delete_ExternConstant) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_ExternMacro_0(p1: default_delete_ExternMacro) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_GenericCallable_0(p1: default_delete_GenericCallable) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_GenericType_0(p1: default_delete_GenericType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Intrinsic_0(p1: default_delete_Intrinsic) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Method_0(p1: default_delete_Method) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Namespace_0(p1: default_delete_Namespace) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_NamespaceConstant_0(p1: default_delete_NamespaceConstant) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_RuntimeFunction_0(p1: default_delete_RuntimeFunction) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TorqueMacro_0(p1: default_delete_TorqueMacro) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TypeAlias_0(p1: default_delete_TypeAlias) -> Self { Self { _empty: 0 } }
}

impl default_delete_Type {
    #[inline]
    pub unsafe fn new_AbstractType_0(p1: default_delete_AbstractType) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_TopType_0(p1: default_delete_TopType) -> Self { Self { _empty: 0 } }
}

impl default_delete_JsonObject {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut JsonObject) {
        if !__ptr.is_null() {
            JsonObject::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_JsonArray {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut JsonArray) {
        if !__ptr.is_null() {
            JsonArray::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_InstanceTypeTree {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InstanceTypeTree) {
        if !__ptr.is_null() {
            InstanceTypeTree::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_AbstractType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AbstractType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AbstractTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractTypeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AggregateType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AggregateType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AggregateType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AssertStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AssertStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssertStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AssignmentExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AssignmentExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssignmentExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AssumeTypeImpossibleExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssumeTypeImpossibleExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_AstNode {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut AstNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AstNode_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_BasicTypeExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BasicTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BasicTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Binding_LocalLabel {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Binding_LocalLabel) {
        if !__ptr.is_null() {
            Binding_LocalLabel::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_Binding_LocalValue {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Binding_LocalValue) {
        if !__ptr.is_null() {
            Binding_LocalValue::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BitFieldStructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_BitFieldStructType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BitFieldStructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_BlockStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BlockStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BlockStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_BreakStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut BreakStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Builtin {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Builtin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Builtin_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CallExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CallMethodExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CallMethodExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMethodExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ClassBody {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ClassBody) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassBody_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ClassDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ClassDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ClassType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ClassType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ConditionalExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ConditionalExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConditionalExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ConstDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConstDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ContinueStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ContinueStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ContinueStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut CppIncludeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppIncludeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DebugStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DebugStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Declarable {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Declarable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Declarable_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_DereferenceExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut DereferenceExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DereferenceExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ElementAccessExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ElementAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ElementAccessExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExpressionStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExpressionStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternConstDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternConstant {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstant_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternMacro {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternMacro_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternalBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalBuiltinDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternalMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalMacroDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ExternalRuntimeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalRuntimeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FieldAccessExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FieldAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FieldAccessExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FloatingPointLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FloatingPointLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ForLoopStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ForLoopStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ForLoopStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_FunctionTypeExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut FunctionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GenericCallable {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GenericCallable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallable_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GenericCallableDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallableDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GenericType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GenericType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GenericTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericTypeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_GlobalContext {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GlobalContext) {
        if !__ptr.is_null() {
            GlobalContext::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_GotoStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut GotoStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GotoStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Identifier {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Identifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Identifier_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IdentifierExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IdentifierExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdentifierExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IfStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IfStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IfStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IncrementDecrementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementDecrementExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_InstructionBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut InstructionBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstructionBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IntegerLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntegerLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Intrinsic {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Intrinsic) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Intrinsic_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IntrinsicCallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicCallExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut IntrinsicDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_LogicalAndExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut LogicalAndExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalAndExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_LogicalOrExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut LogicalOrExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalOrExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Method {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Method) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Method_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Namespace {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Namespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Namespace_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_NamespaceConstant {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut NamespaceConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceConstant_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_NamespaceDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut NamespaceDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_NewExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut NewExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NewExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ParseResultHolderBase {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ParseResultHolderBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParseResultHolderBase_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut PrecomputedTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrecomputedTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_ReturnStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut ReturnStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReturnStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Rule {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Rule) {
        if !__ptr.is_null() {
            Rule::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_RuntimeFunction {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut RuntimeFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RuntimeFunction_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SpecializationDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SpecializationDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpecializationDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_SpreadExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut SpreadExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpreadExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StatementExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StatementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StringLiteralExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StringLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StructDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StructExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StructExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_StructType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut StructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Symbol {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Symbol) {
        if !__ptr.is_null() {
            Symbol::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_TailCallStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TailCallStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TailCallStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TopType {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TopType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TopType_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TorqueBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueBuiltinDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TorqueMacro {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TorqueMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacro_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TorqueMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacroDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TryHandler {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TryHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryHandler_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TryLabelExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TryLabelExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryLabelExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_Type {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Type_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TypeAlias {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TypeAlias) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAlias_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TypeAliasDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAliasDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_TypeOracle {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut TypeOracle) {
        if !__ptr.is_null() {
            TypeOracle::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl default_delete_UnionTypeExpression {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut UnionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnionTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_VarDeclarationStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut VarDeclarationStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VarDeclarationStatement_vtable)).delete)(__ptr);
        }
    }
}

impl default_delete_WhileStatement {
    #[inline]
    pub unsafe fn call(self, __ptr: *mut WhileStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WhileStatement_vtable)).delete)(__ptr);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b6ac {
    pub __ptr_: *mut *const ExternMacro,
    pub __deleter_: *mut __destruct_n,
}

impl rt::Destroy for unique_ptr_b6ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b6ac) { unique_ptr_b6ac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_40bb {
    pub __ptr_: *mut *const ExternMacro,
    pub __deleter_: __temporary_buffer_deleter_const_ExternMacro_ptr,
}

impl rt::Destroy for unique_ptr_40bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_40bb) { unique_ptr_40bb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6e55 {
    pub __ptr_: *mut __hash_node_const_ClassType_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_0eee,
}

impl rt::Destroy for unique_ptr_6e55 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6e55) { unique_ptr_6e55::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_fa59 {
    pub __ptr_: *mut __hash_node_const_Macro_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_da7d,
}

impl rt::Destroy for unique_ptr_fa59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fa59) { unique_ptr_fa59::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c752 {
    pub __ptr_: *mut __hash_node_2dd3,
    pub __deleter_: __hash_node_destructor_f611,
}

impl rt::Destroy for unique_ptr_c752 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c752) { unique_ptr_c752::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0f00 {
    pub __ptr_: *mut __hash_node_3120,
    pub __deleter_: __hash_node_destructor_022c,
}

impl rt::Destroy for unique_ptr_0f00 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0f00) { unique_ptr_0f00::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a644 {
    pub __ptr_: *mut __hash_node_f7c6,
    pub __deleter_: __hash_node_destructor_5f64,
}

impl rt::Destroy for unique_ptr_a644 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a644) { unique_ptr_a644::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ccda {
    pub __ptr_: *mut __hash_node_0053,
    pub __deleter_: __hash_node_destructor_68c9,
}

impl rt::Destroy for unique_ptr_ccda {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ccda) { unique_ptr_ccda::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_91e8 {
    pub __ptr_: *mut __hash_node_0f90,
    pub __deleter_: __hash_node_destructor_2a34,
}

impl rt::Destroy for unique_ptr_91e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_91e8) { unique_ptr_91e8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1e5d {
    pub __ptr_: *mut __hash_node_0dda,
    pub __deleter_: __hash_node_destructor_7f58,
}

impl rt::Destroy for unique_ptr_1e5d {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1e5d) { unique_ptr_1e5d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_dba7 {
    pub __ptr_: *mut __hash_node_8859,
    pub __deleter_: __hash_node_destructor_fb22,
}

impl rt::Destroy for unique_ptr_dba7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dba7) { unique_ptr_dba7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b2ad {
    pub __ptr_: *mut __hash_node_8139,
    pub __deleter_: __hash_node_destructor_56b4,
}

impl rt::Destroy for unique_ptr_b2ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b2ad) { unique_ptr_b2ad::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2438 {
    pub __ptr_: *mut __hash_node_d4ca,
    pub __deleter_: __hash_node_destructor_c28e,
}

impl rt::Destroy for unique_ptr_2438 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2438) { unique_ptr_2438::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_297a {
    pub __ptr_: *mut __hash_node_5ff8,
    pub __deleter_: __hash_node_destructor_2beb,
}

impl rt::Destroy for unique_ptr_297a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_297a) { unique_ptr_297a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5458 {
    pub __ptr_: *mut __hash_node_57fd,
    pub __deleter_: __hash_node_destructor_4a5c,
}

impl rt::Destroy for unique_ptr_5458 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5458) { unique_ptr_5458::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_48ba {
    pub __ptr_: *mut __hash_node_0906,
    pub __deleter_: __hash_node_destructor_ae10,
}

impl rt::Destroy for unique_ptr_48ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_48ba) { unique_ptr_48ba::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_479e {
    pub __ptr_: *mut __hash_node_30c1,
    pub __deleter_: __hash_node_destructor_eb78,
}

impl rt::Destroy for unique_ptr_479e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_479e) { unique_ptr_479e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e2be {
    pub __ptr_: *mut __hash_node_Block_ptr_void_ptr,
    pub __deleter_: __hash_node_destructor_6199,
}

impl rt::Destroy for unique_ptr_e2be {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e2be) { unique_ptr_e2be::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c8ee {
    pub __ptr_: *mut __hash_node_BuiltinPointerType_void_ptr,
    pub __deleter_: __hash_node_destructor_a145,
}

impl rt::Destroy for unique_ptr_c8ee {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c8ee) { unique_ptr_c8ee::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8f75 {
    pub __ptr_: *mut __hash_node_UnionType_void_ptr,
    pub __deleter_: __hash_node_destructor_daab,
}

impl rt::Destroy for unique_ptr_8f75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8f75) { unique_ptr_8f75::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0b15 {
    pub __ptr_: *mut __tree_node_const_Item_ptr_void_ptr,
    pub __deleter_: __tree_node_destructor_e750,
}

impl rt::Destroy for unique_ptr_0b15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0b15) { unique_ptr_0b15::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_85cb {
    pub __ptr_: *mut __tree_node_const_Type_ptr_void_ptr,
    pub __deleter_: __tree_const_Type_ptr_5ef6___tree_deleter,
}

impl rt::Destroy for unique_ptr_85cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_85cb) { unique_ptr_85cb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_676c {
    pub __ptr_: *mut __tree_node_const_Type_ptr_void_ptr,
    pub __deleter_: __tree_node_destructor_3025,
}

impl rt::Destroy for unique_ptr_676c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_676c) { unique_ptr_676c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cc69 {
    pub __ptr_: *mut __tree_node___value_type_fn_Symbol_void_ptr,
    pub __deleter_: __tree_node_destructor_a4d1,
}

impl rt::Destroy for unique_ptr_cc69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cc69) { unique_ptr_cc69::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b209 {
    pub __ptr_: *mut __tree_node_626b,
    pub __deleter_: __tree_node_destructor_2f74,
}

impl rt::Destroy for unique_ptr_b209 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b209) { unique_ptr_b209::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3e87 {
    pub __ptr_: *mut __tree_node_f607,
    pub __deleter_: __tree_node_destructor_53f6,
}

impl rt::Destroy for unique_ptr_3e87 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3e87) { unique_ptr_3e87::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5400 {
    pub __ptr_: *mut __tree_node_dac4,
    pub __deleter_: __tree_node_destructor_50d6,
}

impl rt::Destroy for unique_ptr_5400 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5400) { unique_ptr_5400::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b64e {
    pub __ptr_: *mut __tree_node_e233,
    pub __deleter_: __tree_node_destructor_35d5,
}

impl rt::Destroy for unique_ptr_b64e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b64e) { unique_ptr_b64e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_43c3 {
    pub __ptr_: *mut __tree_node_9539,
    pub __deleter_: __tree_node_destructor_4358,
}

impl rt::Destroy for unique_ptr_43c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_43c3) { unique_ptr_43c3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2ec0 {
    pub __ptr_: *mut __tree_node_e12c,
    pub __deleter_: __tree_node_destructor_9f76,
}

impl rt::Destroy for unique_ptr_2ec0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2ec0) { unique_ptr_2ec0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5f73 {
    pub __ptr_: *mut __tree_node_ef39,
    pub __deleter_: __tree_node_destructor_699e,
}

impl rt::Destroy for unique_ptr_5f73 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5f73) { unique_ptr_5f73::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_bf15 {
    pub __ptr_: *mut __tree_node_0a9b,
    pub __deleter_: __tree_node_destructor_938c,
}

impl rt::Destroy for unique_ptr_bf15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bf15) { unique_ptr_bf15::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_985e {
    pub __ptr_: *mut __tree_node_5506,
    pub __deleter_: __tree_node_destructor_7155,
}

impl rt::Destroy for unique_ptr_985e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_985e) { unique_ptr_985e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a1da {
    pub __ptr_: *mut __tree_node_c194,
    pub __deleter_: __tree_node_destructor_5247,
}

impl rt::Destroy for unique_ptr_a1da {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a1da) { unique_ptr_a1da::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_94b1 {
    pub __ptr_: *mut __tree_node_0463,
    pub __deleter_: __tree_node_destructor_eed5,
}

impl rt::Destroy for unique_ptr_94b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_94b1) { unique_ptr_94b1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_f4d1 {
    pub __ptr_: *mut __tree_node_6fc0,
    pub __deleter_: __tree_node_destructor_394a,
}

impl rt::Destroy for unique_ptr_f4d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f4d1) { unique_ptr_f4d1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8dbc {
    pub __ptr_: *mut __tree_node_a8af,
    pub __deleter_: __tree_node_destructor_64ae,
}

impl rt::Destroy for unique_ptr_8dbc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8dbc) { unique_ptr_8dbc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_88b4 {
    pub __ptr_: *mut __tree_node_d861,
    pub __deleter_: __tree_node_destructor_b612,
}

impl rt::Destroy for unique_ptr_88b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_88b4) { unique_ptr_88b4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cd7f {
    pub __ptr_: *mut __tree_node_c7d7,
    pub __deleter_: __tree_node_destructor_3916,
}

impl rt::Destroy for unique_ptr_cd7f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cd7f) { unique_ptr_cd7f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_959c {
    pub __ptr_: *mut __tree_node_087f,
    pub __deleter_: __tree_node_destructor_caea,
}

impl rt::Destroy for unique_ptr_959c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_959c) { unique_ptr_959c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_d980 {
    pub __ptr_: *mut __tree_node_154f,
    pub __deleter_: __tree_node_destructor_6ea4,
}

impl rt::Destroy for unique_ptr_d980 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d980) { unique_ptr_d980::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2e4f {
    pub __ptr_: *mut __tree_node_ebfa,
    pub __deleter_: __tree_node_destructor_e8d5,
}

impl rt::Destroy for unique_ptr_2e4f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2e4f) { unique_ptr_2e4f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6a27 {
    pub __ptr_: *mut __tree_node_db3d,
    pub __deleter_: __tree_node_destructor_c8d8,
}

impl rt::Destroy for unique_ptr_6a27 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6a27) { unique_ptr_6a27::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6d76 {
    pub __ptr_: *mut __tree_node_81d5,
    pub __deleter_: __tree_node_destructor_24ef,
}

impl rt::Destroy for unique_ptr_6d76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d76) { unique_ptr_6d76::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_e913 {
    pub __ptr_: *mut __tree_node_327a,
    pub __deleter_: __tree_node_destructor_d927,
}

impl rt::Destroy for unique_ptr_e913 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e913) { unique_ptr_e913::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_5aab {
    pub __ptr_: *mut __tree_node_4225,
    pub __deleter_: __tree_node_destructor_86ad,
}

impl rt::Destroy for unique_ptr_5aab {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5aab) { unique_ptr_5aab::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3252 {
    pub __ptr_: *mut __tree_node_c5c5,
    pub __deleter_: __tree_node_destructor_5419,
}

impl rt::Destroy for unique_ptr_3252 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3252) { unique_ptr_3252::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_eec5 {
    pub __ptr_: *mut __tree_node_CppInclude_void_ptr,
    pub __deleter_: __tree_node_destructor_46a8,
}

impl rt::Destroy for unique_ptr_eec5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_eec5) { unique_ptr_eec5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_addd {
    pub __ptr_: *mut __tree_node_SourceId_void_ptr,
    pub __deleter_: __tree_node_destructor_ee89,
}

impl rt::Destroy for unique_ptr_addd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_addd) { unique_ptr_addd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_JsonObject {
    pub __ptr_: *mut JsonObject,
}

impl rt::Destroy for unique_ptr_JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JsonObject) { unique_ptr_JsonObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_JsonArray {
    pub __ptr_: *mut JsonArray,
}

impl rt::Destroy for unique_ptr_JsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JsonArray) { unique_ptr_JsonArray::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InstanceTypeTree {
    pub __ptr_: *mut InstanceTypeTree,
}

impl rt::Destroy for unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstanceTypeTree) { unique_ptr_InstanceTypeTree::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AbstractType {
    pub __ptr_: *mut AbstractType,
}

impl rt::Destroy for unique_ptr_AbstractType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AbstractType) { unique_ptr_AbstractType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AbstractTypeDeclaration {
    pub __ptr_: *mut AbstractTypeDeclaration,
}

impl rt::Destroy for unique_ptr_AbstractTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AbstractTypeDeclaration) { unique_ptr_AbstractTypeDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AggregateType {
    pub __ptr_: *mut AggregateType,
}

impl rt::Destroy for unique_ptr_AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AggregateType) { unique_ptr_AggregateType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AssertStatement {
    pub __ptr_: *mut AssertStatement,
}

impl rt::Destroy for unique_ptr_AssertStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssertStatement) { unique_ptr_AssertStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AssignmentExpression {
    pub __ptr_: *mut AssignmentExpression,
}

impl rt::Destroy for unique_ptr_AssignmentExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssignmentExpression) { unique_ptr_AssignmentExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AssumeTypeImpossibleExpression {
    pub __ptr_: *mut AssumeTypeImpossibleExpression,
}

impl rt::Destroy for unique_ptr_AssumeTypeImpossibleExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssumeTypeImpossibleExpression) {
        unique_ptr_AssumeTypeImpossibleExpression::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_AstNode {
    pub __ptr_: *mut AstNode,
}

impl rt::Destroy for unique_ptr_AstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AstNode) { unique_ptr_AstNode::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BasicTypeExpression {
    pub __ptr_: *mut BasicTypeExpression,
}

impl rt::Destroy for unique_ptr_BasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BasicTypeExpression) { unique_ptr_BasicTypeExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Binding_LocalLabel {
    pub __ptr_: *mut Binding_LocalLabel,
}

impl rt::Destroy for unique_ptr_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        unique_ptr_Binding_LocalLabel::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Binding_LocalValue {
    pub __ptr_: *mut Binding_LocalValue,
}

impl rt::Destroy for unique_ptr_Binding_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_LocalValue) {
        let _hidden = rt::hide_thrown();
        unique_ptr_Binding_LocalValue::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BitFieldStructDeclaration {
    pub __ptr_: *mut BitFieldStructDeclaration,
}

impl rt::Destroy for unique_ptr_BitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BitFieldStructDeclaration) {
        unique_ptr_BitFieldStructDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BitFieldStructType {
    pub __ptr_: *mut BitFieldStructType,
}

impl rt::Destroy for unique_ptr_BitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BitFieldStructType) { unique_ptr_BitFieldStructType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Block_ptr_ptr_a2cc {
    pub __ptr_: *mut *mut Block,
    pub __deleter_: __allocator_destructor_allocator_Block_ptr,
}

impl rt::Destroy for unique_ptr_Block_ptr_ptr_a2cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Block_ptr_ptr_a2cc) { unique_ptr_Block_ptr_ptr_a2cc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BlockStatement {
    pub __ptr_: *mut BlockStatement,
}

impl rt::Destroy for unique_ptr_BlockStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BlockStatement) { unique_ptr_BlockStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_BreakStatement {
    pub __ptr_: *mut BreakStatement,
}

impl rt::Destroy for unique_ptr_BreakStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BreakStatement) { unique_ptr_BreakStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Builtin {
    pub __ptr_: *mut Builtin,
}

impl rt::Destroy for unique_ptr_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Builtin) { unique_ptr_Builtin::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CallExpression {
    pub __ptr_: *mut CallExpression,
}

impl rt::Destroy for unique_ptr_CallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallExpression) { unique_ptr_CallExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CallMethodExpression {
    pub __ptr_: *mut CallMethodExpression,
}

impl rt::Destroy for unique_ptr_CallMethodExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallMethodExpression) { unique_ptr_CallMethodExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ClassBody {
    pub __ptr_: *mut ClassBody,
}

impl rt::Destroy for unique_ptr_ClassBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassBody) { unique_ptr_ClassBody::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ClassDeclaration {
    pub __ptr_: *mut ClassDeclaration,
}

impl rt::Destroy for unique_ptr_ClassDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassDeclaration) { unique_ptr_ClassDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ClassType {
    pub __ptr_: *mut ClassType,
}

impl rt::Destroy for unique_ptr_ClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassType) { unique_ptr_ClassType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ConditionalExpression {
    pub __ptr_: *mut ConditionalExpression,
}

impl rt::Destroy for unique_ptr_ConditionalExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConditionalExpression) { unique_ptr_ConditionalExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ConstDeclaration {
    pub __ptr_: *mut ConstDeclaration,
}

impl rt::Destroy for unique_ptr_ConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConstDeclaration) { unique_ptr_ConstDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ContinueStatement {
    pub __ptr_: *mut ContinueStatement,
}

impl rt::Destroy for unique_ptr_ContinueStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ContinueStatement) { unique_ptr_ContinueStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_CppIncludeDeclaration {
    pub __ptr_: *mut CppIncludeDeclaration,
}

impl rt::Destroy for unique_ptr_CppIncludeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CppIncludeDeclaration) { unique_ptr_CppIncludeDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DebugStatement {
    pub __ptr_: *mut DebugStatement,
}

impl rt::Destroy for unique_ptr_DebugStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugStatement) { unique_ptr_DebugStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Declarable {
    pub __ptr_: *mut Declarable,
}

impl rt::Destroy for unique_ptr_Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Declarable) { unique_ptr_Declarable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_DereferenceExpression {
    pub __ptr_: *mut DereferenceExpression,
}

impl rt::Destroy for unique_ptr_DereferenceExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DereferenceExpression) { unique_ptr_DereferenceExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ElementAccessExpression {
    pub __ptr_: *mut ElementAccessExpression,
}

impl rt::Destroy for unique_ptr_ElementAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ElementAccessExpression) { unique_ptr_ElementAccessExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExpressionStatement {
    pub __ptr_: *mut ExpressionStatement,
}

impl rt::Destroy for unique_ptr_ExpressionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionStatement) { unique_ptr_ExpressionStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternConstDeclaration {
    pub __ptr_: *mut ExternConstDeclaration,
}

impl rt::Destroy for unique_ptr_ExternConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternConstDeclaration) { unique_ptr_ExternConstDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternConstant {
    pub __ptr_: *mut ExternConstant,
}

impl rt::Destroy for unique_ptr_ExternConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternConstant) { unique_ptr_ExternConstant::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternMacro {
    pub __ptr_: *mut ExternMacro,
}

impl rt::Destroy for unique_ptr_ExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternMacro) { unique_ptr_ExternMacro::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternalBuiltinDeclaration {
    pub __ptr_: *mut ExternalBuiltinDeclaration,
}

impl rt::Destroy for unique_ptr_ExternalBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalBuiltinDeclaration) {
        unique_ptr_ExternalBuiltinDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternalMacroDeclaration {
    pub __ptr_: *mut ExternalMacroDeclaration,
}

impl rt::Destroy for unique_ptr_ExternalMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalMacroDeclaration) {
        unique_ptr_ExternalMacroDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ExternalRuntimeDeclaration {
    pub __ptr_: *mut ExternalRuntimeDeclaration,
}

impl rt::Destroy for unique_ptr_ExternalRuntimeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalRuntimeDeclaration) {
        unique_ptr_ExternalRuntimeDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FieldAccessExpression {
    pub __ptr_: *mut FieldAccessExpression,
}

impl rt::Destroy for unique_ptr_FieldAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FieldAccessExpression) { unique_ptr_FieldAccessExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FloatingPointLiteralExpression {
    pub __ptr_: *mut FloatingPointLiteralExpression,
}

impl rt::Destroy for unique_ptr_FloatingPointLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FloatingPointLiteralExpression) {
        unique_ptr_FloatingPointLiteralExpression::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ForLoopStatement {
    pub __ptr_: *mut ForLoopStatement,
}

impl rt::Destroy for unique_ptr_ForLoopStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ForLoopStatement) { unique_ptr_ForLoopStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_FunctionTypeExpression {
    pub __ptr_: *mut FunctionTypeExpression,
}

impl rt::Destroy for unique_ptr_FunctionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionTypeExpression) { unique_ptr_FunctionTypeExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GenericCallable {
    pub __ptr_: *mut GenericCallable,
}

impl rt::Destroy for unique_ptr_GenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericCallable) { unique_ptr_GenericCallable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GenericCallableDeclaration {
    pub __ptr_: *mut GenericCallableDeclaration,
}

impl rt::Destroy for unique_ptr_GenericCallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericCallableDeclaration) {
        unique_ptr_GenericCallableDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GenericType {
    pub __ptr_: *mut GenericType,
}

impl rt::Destroy for unique_ptr_GenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericType) { unique_ptr_GenericType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GenericTypeDeclaration {
    pub __ptr_: *mut GenericTypeDeclaration,
}

impl rt::Destroy for unique_ptr_GenericTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericTypeDeclaration) { unique_ptr_GenericTypeDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GlobalContext {
    pub __ptr_: *mut GlobalContext,
}

impl rt::Destroy for unique_ptr_GlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GlobalContext) { unique_ptr_GlobalContext::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_GotoStatement {
    pub __ptr_: *mut GotoStatement,
}

impl rt::Destroy for unique_ptr_GotoStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GotoStatement) { unique_ptr_GotoStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Identifier {
    pub __ptr_: *mut Identifier,
}

impl rt::Destroy for unique_ptr_Identifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Identifier) { unique_ptr_Identifier::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IdentifierExpression {
    pub __ptr_: *mut IdentifierExpression,
}

impl rt::Destroy for unique_ptr_IdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IdentifierExpression) { unique_ptr_IdentifierExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IfStatement {
    pub __ptr_: *mut IfStatement,
}

impl rt::Destroy for unique_ptr_IfStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IfStatement) { unique_ptr_IfStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IncrementDecrementExpression {
    pub __ptr_: *mut IncrementDecrementExpression,
}

impl rt::Destroy for unique_ptr_IncrementDecrementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncrementDecrementExpression) {
        unique_ptr_IncrementDecrementExpression::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_InstructionBase {
    pub __ptr_: *mut InstructionBase,
}

impl rt::Destroy for unique_ptr_InstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstructionBase) { unique_ptr_InstructionBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IntegerLiteralExpression {
    pub __ptr_: *mut IntegerLiteralExpression,
}

impl rt::Destroy for unique_ptr_IntegerLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntegerLiteralExpression) {
        unique_ptr_IntegerLiteralExpression::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Intrinsic {
    pub __ptr_: *mut Intrinsic,
}

impl rt::Destroy for unique_ptr_Intrinsic {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Intrinsic) { unique_ptr_Intrinsic::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IntrinsicCallExpression {
    pub __ptr_: *mut IntrinsicCallExpression,
}

impl rt::Destroy for unique_ptr_IntrinsicCallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntrinsicCallExpression) { unique_ptr_IntrinsicCallExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_IntrinsicDeclaration {
    pub __ptr_: *mut IntrinsicDeclaration,
}

impl rt::Destroy for unique_ptr_IntrinsicDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntrinsicDeclaration) { unique_ptr_IntrinsicDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_LogicalAndExpression {
    pub __ptr_: *mut LogicalAndExpression,
}

impl rt::Destroy for unique_ptr_LogicalAndExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogicalAndExpression) { unique_ptr_LogicalAndExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_LogicalOrExpression {
    pub __ptr_: *mut LogicalOrExpression,
}

impl rt::Destroy for unique_ptr_LogicalOrExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogicalOrExpression) { unique_ptr_LogicalOrExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Method {
    pub __ptr_: *mut Method,
}

impl rt::Destroy for unique_ptr_Method {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Method) { unique_ptr_Method::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Namespace {
    pub __ptr_: *mut Namespace,
}

impl rt::Destroy for unique_ptr_Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Namespace) { unique_ptr_Namespace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_NamespaceConstant {
    pub __ptr_: *mut NamespaceConstant,
}

impl rt::Destroy for unique_ptr_NamespaceConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NamespaceConstant) { unique_ptr_NamespaceConstant::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_NamespaceDeclaration {
    pub __ptr_: *mut NamespaceDeclaration,
}

impl rt::Destroy for unique_ptr_NamespaceDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NamespaceDeclaration) { unique_ptr_NamespaceDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_NewExpression {
    pub __ptr_: *mut NewExpression,
}

impl rt::Destroy for unique_ptr_NewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NewExpression) { unique_ptr_NewExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ParseResultHolderBase {
    pub __ptr_: *mut ParseResultHolderBase,
}

impl rt::Destroy for unique_ptr_ParseResultHolderBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParseResultHolderBase) { unique_ptr_ParseResultHolderBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_PrecomputedTypeExpression {
    pub __ptr_: *mut PrecomputedTypeExpression,
}

impl rt::Destroy for unique_ptr_PrecomputedTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrecomputedTypeExpression) {
        unique_ptr_PrecomputedTypeExpression::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_ReturnStatement {
    pub __ptr_: *mut ReturnStatement,
}

impl rt::Destroy for unique_ptr_ReturnStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReturnStatement) { unique_ptr_ReturnStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Rule {
    pub __ptr_: *mut Rule,
}

impl rt::Destroy for unique_ptr_Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Rule) { unique_ptr_Rule::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_RuntimeFunction {
    pub __ptr_: *mut RuntimeFunction,
}

impl rt::Destroy for unique_ptr_RuntimeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RuntimeFunction) { unique_ptr_RuntimeFunction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SpecializationDeclaration {
    pub __ptr_: *mut SpecializationDeclaration,
}

impl rt::Destroy for unique_ptr_SpecializationDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpecializationDeclaration) {
        unique_ptr_SpecializationDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_SpreadExpression {
    pub __ptr_: *mut SpreadExpression,
}

impl rt::Destroy for unique_ptr_SpreadExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpreadExpression) { unique_ptr_SpreadExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StatementExpression {
    pub __ptr_: *mut StatementExpression,
}

impl rt::Destroy for unique_ptr_StatementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StatementExpression) { unique_ptr_StatementExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StringLiteralExpression {
    pub __ptr_: *mut StringLiteralExpression,
}

impl rt::Destroy for unique_ptr_StringLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringLiteralExpression) { unique_ptr_StringLiteralExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StructDeclaration {
    pub __ptr_: *mut StructDeclaration,
}

impl rt::Destroy for unique_ptr_StructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructDeclaration) { unique_ptr_StructDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StructExpression {
    pub __ptr_: *mut StructExpression,
}

impl rt::Destroy for unique_ptr_StructExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructExpression) { unique_ptr_StructExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_StructType {
    pub __ptr_: *mut StructType,
}

impl rt::Destroy for unique_ptr_StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructType) { unique_ptr_StructType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Symbol {
    pub __ptr_: *mut Symbol,
}

impl rt::Destroy for unique_ptr_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Symbol) { unique_ptr_Symbol::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TailCallStatement {
    pub __ptr_: *mut TailCallStatement,
}

impl rt::Destroy for unique_ptr_TailCallStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TailCallStatement) { unique_ptr_TailCallStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TopType {
    pub __ptr_: *mut TopType,
}

impl rt::Destroy for unique_ptr_TopType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TopType) { unique_ptr_TopType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TorqueBuiltinDeclaration {
    pub __ptr_: *mut TorqueBuiltinDeclaration,
}

impl rt::Destroy for unique_ptr_TorqueBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueBuiltinDeclaration) {
        unique_ptr_TorqueBuiltinDeclaration::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TorqueMacro {
    pub __ptr_: *mut TorqueMacro,
}

impl rt::Destroy for unique_ptr_TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueMacro) { unique_ptr_TorqueMacro::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TorqueMacroDeclaration {
    pub __ptr_: *mut TorqueMacroDeclaration,
}

impl rt::Destroy for unique_ptr_TorqueMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueMacroDeclaration) { unique_ptr_TorqueMacroDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TryHandler {
    pub __ptr_: *mut TryHandler,
}

impl rt::Destroy for unique_ptr_TryHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TryHandler) { unique_ptr_TryHandler::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TryLabelExpression {
    pub __ptr_: *mut TryLabelExpression,
}

impl rt::Destroy for unique_ptr_TryLabelExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TryLabelExpression) { unique_ptr_TryLabelExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_Type {
    pub __ptr_: *mut Type,
}

impl rt::Destroy for unique_ptr_Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Type) { unique_ptr_Type::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TypeAlias {
    pub __ptr_: *mut TypeAlias,
}

impl rt::Destroy for unique_ptr_TypeAlias {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeAlias) { unique_ptr_TypeAlias::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TypeAliasDeclaration {
    pub __ptr_: *mut TypeAliasDeclaration,
}

impl rt::Destroy for unique_ptr_TypeAliasDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeAliasDeclaration) { unique_ptr_TypeAliasDeclaration::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_TypeOracle {
    pub __ptr_: *mut TypeOracle,
}

impl rt::Destroy for unique_ptr_TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeOracle) { unique_ptr_TypeOracle::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_UnionTypeExpression {
    pub __ptr_: *mut UnionTypeExpression,
}

impl rt::Destroy for unique_ptr_UnionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnionTypeExpression) { unique_ptr_UnionTypeExpression::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_VarDeclarationStatement {
    pub __ptr_: *mut VarDeclarationStatement,
}

impl rt::Destroy for unique_ptr_VarDeclarationStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_VarDeclarationStatement) { unique_ptr_VarDeclarationStatement::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_WhileStatement {
    pub __ptr_: *mut WhileStatement,
}

impl rt::Destroy for unique_ptr_WhileStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WhileStatement) { unique_ptr_WhileStatement::dtor(this) }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn new_4df2() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*const ExternMacro>(),
            __deleter_: __temporary_buffer_deleter_const_ExternMacro_ptr::new(),
        }
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn new_default_delete_JsonObject_0() -> Self { Self { __ptr_: std::ptr::null_mut::<JsonObject>() } }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn new_default_delete_JsonArray_0() -> Self { Self { __ptr_: std::ptr::null_mut::<JsonArray>() } }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn new_b02d() -> Self { Self { __ptr_: std::ptr::null_mut::<InstanceTypeTree>() } }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn new_default_delete_GlobalContext_0() -> Self {
        Self { __ptr_: std::ptr::null_mut::<GlobalContext>() }
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn new_default_delete_TypeOracle_0() -> Self { Self { __ptr_: std::ptr::null_mut::<TypeOracle>() } }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn new_4300(p1: *mut rt::c_void) -> Self { Self { __ptr_: std::ptr::null_mut::<InstanceTypeTree>() } }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn new_default_delete_JsonObject_0_JsonObject_ptr(__p: *mut JsonObject) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn new_default_delete_JsonArray_0_JsonArray_ptr(__p: *mut JsonArray) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn new_c674(__p: *mut InstanceTypeTree) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn new_default_delete_AbstractType_0(__p: *mut AbstractType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn new_fa5f(__p: *mut AbstractTypeDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn new_default_delete_AssertStatement_0(__p: *mut AssertStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn new_aeff(__p: *mut AssignmentExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn new_e8dd(__p: *mut AssumeTypeImpossibleExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn new_7d44(__p: *mut BasicTypeExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn new_e70a(__p: *mut Binding_LocalLabel) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn new_fdcf(__p: *mut Binding_LocalValue) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn new_adb3(__p: *mut BitFieldStructDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn new_ec00(__p: *mut BitFieldStructType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn new_default_delete_BlockStatement_0(__p: *mut BlockStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn new_default_delete_BreakStatement_0(__p: *mut BreakStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn new_default_delete_Builtin_0(__p: *mut Builtin) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn new_default_delete_CallExpression_0(__p: *mut CallExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn new_49e4(__p: *mut CallMethodExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn new_default_delete_ClassBody_0(__p: *mut ClassBody) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn new_51b9(__p: *mut ClassDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn new_default_delete_ClassType_0(__p: *mut ClassType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn new_54f2(__p: *mut ConditionalExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn new_81cc(__p: *mut ConstDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn new_476d(__p: *mut ContinueStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn new_fa64(__p: *mut CppIncludeDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn new_default_delete_DebugStatement_0(__p: *mut DebugStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn new_bff1(__p: *mut DereferenceExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn new_e341(__p: *mut ElementAccessExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn new_5059(__p: *mut ExpressionStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn new_5302(__p: *mut ExternConstDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn new_default_delete_ExternConstant_0(__p: *mut ExternConstant) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn new_default_delete_ExternMacro_0(__p: *mut ExternMacro) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn new_202d(__p: *mut ExternalBuiltinDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn new_7d20(__p: *mut ExternalMacroDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn new_fa90(__p: *mut ExternalRuntimeDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn new_a92b(__p: *mut FieldAccessExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn new_f14c(__p: *mut FloatingPointLiteralExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn new_67d6(__p: *mut ForLoopStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn new_1767(__p: *mut FunctionTypeExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn new_default_delete_GenericCallable_0(__p: *mut GenericCallable) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn new_cfe7(__p: *mut GenericCallableDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn new_default_delete_GenericType_0(__p: *mut GenericType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn new_7cbd(__p: *mut GenericTypeDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn new_default_delete_GlobalContext_0_GlobalContext_ptr(__p: *mut GlobalContext) -> Self {
        Self { __ptr_: __p }
    }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn new_default_delete_GotoStatement_0(__p: *mut GotoStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn new_default_delete_Identifier_0(__p: *mut Identifier) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn new_0617(__p: *mut IdentifierExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn new_default_delete_IfStatement_0(__p: *mut IfStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn new_b976(__p: *mut IncrementDecrementExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn new_default_delete_InstructionBase_0(__p: *mut InstructionBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn new_d187(__p: *mut IntegerLiteralExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn new_default_delete_Intrinsic_0(__p: *mut Intrinsic) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn new_4da8(__p: *mut IntrinsicCallExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn new_2dd8(__p: *mut IntrinsicDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn new_d79e(__p: *mut LogicalAndExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn new_0a10(__p: *mut LogicalOrExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn new_default_delete_Method_0(__p: *mut Method) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn new_default_delete_Namespace_0(__p: *mut Namespace) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn new_393e(__p: *mut NamespaceConstant) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn new_b1b0(__p: *mut NamespaceDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn new_default_delete_NewExpression_0(__p: *mut NewExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn new_a66f(__p: *mut ParseResultHolderBase) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn new_bd06(__p: *mut PrecomputedTypeExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn new_default_delete_ReturnStatement_0(__p: *mut ReturnStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn new_default_delete_Rule_0(__p: *mut Rule) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn new_default_delete_RuntimeFunction_0(__p: *mut RuntimeFunction) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn new_14e7(__p: *mut SpecializationDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn new_636f(__p: *mut SpreadExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn new_df3a(__p: *mut StatementExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn new_0b8b(__p: *mut StringLiteralExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn new_34f2(__p: *mut StructDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn new_9c38(__p: *mut StructExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn new_default_delete_StructType_0(__p: *mut StructType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn new_default_delete_Symbol_0(__p: *mut Symbol) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn new_ab77(__p: *mut TailCallStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn new_default_delete_TopType_0(__p: *mut TopType) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn new_9f00(__p: *mut TorqueBuiltinDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn new_default_delete_TorqueMacro_0(__p: *mut TorqueMacro) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn new_08b0(__p: *mut TorqueMacroDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn new_default_delete_TryHandler_0(__p: *mut TryHandler) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn new_4d6f(__p: *mut TryLabelExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn new_default_delete_TypeAlias_0(__p: *mut TypeAlias) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn new_aeaa(__p: *mut TypeAliasDeclaration) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn new_default_delete_TypeOracle_0_TypeOracle_ptr(__p: *mut TypeOracle) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn new_2125(__p: *mut UnionTypeExpression) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn new_a220(__p: *mut VarDeclarationStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn new_default_delete_WhileStatement_0(__p: *mut WhileStatement) -> Self { Self { __ptr_: __p } }
}

impl unique_ptr_b6ac {
    #[inline]
    pub unsafe fn new___destruct_n_ref_0(__p: *mut *const ExternMacro, __d: *mut __destruct_n) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn new_79b3(
        __p: *mut *const ExternMacro,
        __d: __temporary_buffer_deleter_const_ExternMacro_ptr,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn new_0e72(
        __p: *mut __hash_node_const_ClassType_ptr_void_ptr,
        __d: __hash_node_destructor_0eee,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn new_8c83(__p: *mut __hash_node_const_Macro_ptr_void_ptr, __d: __hash_node_destructor_da7d) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn new_87f9(__p: *mut __hash_node_2dd3, __d: __hash_node_destructor_f611) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn new_fb2b(__p: *mut __hash_node_3120, __d: __hash_node_destructor_022c) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn new_ec1c(__p: *mut __hash_node_f7c6, __d: __hash_node_destructor_5f64) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn new_3631(__p: *mut __hash_node_0053, __d: __hash_node_destructor_68c9) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn new_419a(__p: *mut __hash_node_0f90, __d: __hash_node_destructor_2a34) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn new_6fae(__p: *mut __hash_node_0dda, __d: __hash_node_destructor_7f58) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn new_4f90(__p: *mut __hash_node_8859, __d: __hash_node_destructor_fb22) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn new_db10(__p: *mut __hash_node_8139, __d: __hash_node_destructor_56b4) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn new_8c5b(__p: *mut __hash_node_459f, __d: __hash_node_destructor_a84b) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn new_304d(__p: *mut __hash_node_d4ca, __d: __hash_node_destructor_c28e) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn new_c3f0(__p: *mut __hash_node_5ff8, __d: __hash_node_destructor_2beb) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn new_573b(__p: *mut __hash_node_57fd, __d: __hash_node_destructor_4a5c) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn new_e66d(__p: *mut __hash_node_0906, __d: __hash_node_destructor_ae10) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn new_fae9(__p: *mut __hash_node_9506, __d: __hash_node_destructor_73da) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn new_ae90(__p: *mut __hash_node_30c1, __d: __hash_node_destructor_eb78) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn new_b2e9(__p: *mut __hash_node_string_void_ptr, __d: __hash_node_destructor_3557) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn new_e5c8(__p: *mut __hash_node_Block_ptr_void_ptr, __d: __hash_node_destructor_6199) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn new_9e56(
        __p: *mut __hash_node_BuiltinPointerType_void_ptr,
        __d: __hash_node_destructor_a145,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn new_d49c(__p: *mut __hash_node_UnionType_void_ptr, __d: __hash_node_destructor_daab) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn new_5e9d(__p: *mut __tree_node_const_Item_ptr_void_ptr, __d: __tree_node_destructor_e750) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_85cb {
    #[inline]
    pub unsafe fn new___tree_deleter_0(
        __p: *mut __tree_node_const_Type_ptr_void_ptr,
        __d: __tree_const_Type_ptr_5ef6___tree_deleter,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn new_471a(__p: *mut __tree_node_const_Type_ptr_void_ptr, __d: __tree_node_destructor_3025) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn new_117f(
        __p: *mut __tree_node___value_type_fn_Symbol_void_ptr,
        __d: __tree_node_destructor_a4d1,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn new_fd62(__p: *mut __tree_node_626b, __d: __tree_node_destructor_2f74) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn new_bffe(__p: *mut __tree_node_f607, __d: __tree_node_destructor_53f6) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn new_d39b(__p: *mut __tree_node_dac4, __d: __tree_node_destructor_50d6) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn new_c824(__p: *mut __tree_node_e233, __d: __tree_node_destructor_35d5) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn new_2ab4(__p: *mut __tree_node_9539, __d: __tree_node_destructor_4358) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn new_464e(__p: *mut __tree_node_e12c, __d: __tree_node_destructor_9f76) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn new_9716(__p: *mut __tree_node_ef39, __d: __tree_node_destructor_699e) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_adb2 {
    #[inline]
    pub unsafe fn __Cr_new___tree_deleter_0___tree_node_7f6d_ptr___tree_deleter_ref_176_1f9a8(
        __p: *mut __tree_node_7f6d,
        __d: __tree_2d39___tree_deleter,
    ) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn new_ad25(__p: *mut __tree_node_7f6d, __d: __tree_node_destructor_de30) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn new_9efb(__p: *mut __tree_node_0a9b, __d: __tree_node_destructor_938c) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn new_5f65(__p: *mut __tree_node_2ade, __d: __tree_node_destructor_f96f) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn new_8a3f(__p: *mut __tree_node_5506, __d: __tree_node_destructor_7155) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn new_730d(__p: *mut __tree_node_c194, __d: __tree_node_destructor_5247) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn new_2151(__p: *mut __tree_node_0463, __d: __tree_node_destructor_eed5) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn new_1293(__p: *mut __tree_node_6fc0, __d: __tree_node_destructor_394a) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn new_b11e(__p: *mut __tree_node_a8af, __d: __tree_node_destructor_64ae) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn new_4067(__p: *mut __tree_node_d861, __d: __tree_node_destructor_b612) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn new_1818(__p: *mut __tree_node_c7d7, __d: __tree_node_destructor_3916) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn new_e0cc(__p: *mut __tree_node_087f, __d: __tree_node_destructor_caea) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn new_2e0f(__p: *mut __tree_node_154f, __d: __tree_node_destructor_6ea4) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn new_4e75(__p: *mut __tree_node_ebfa, __d: __tree_node_destructor_e8d5) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn new_13a2(__p: *mut __tree_node_db3d, __d: __tree_node_destructor_c8d8) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn new_1df0(__p: *mut __tree_node_81d5, __d: __tree_node_destructor_24ef) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn new_99f5(__p: *mut __tree_node_327a, __d: __tree_node_destructor_d927) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn new_0a03(__p: *mut __tree_node_4225, __d: __tree_node_destructor_86ad) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn new_a8bf(__p: *mut __tree_node_c5c5, __d: __tree_node_destructor_5419) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn new_4f93(__p: *mut __tree_node_string_void_ptr, __d: __tree_node_destructor_ed72) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn new_3f32(__p: *mut __tree_node_CppInclude_void_ptr, __d: __tree_node_destructor_46a8) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn new_793a(__p: *mut __tree_node_SourceId_void_ptr, __d: __tree_node_destructor_ee89) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn new_8e76(__p: *mut string, __d: __allocator_destructor_allocator_string) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_Block_ptr_ptr_a2cc {
    #[inline]
    pub unsafe fn new_522e(__p: *mut *mut Block, __d: __allocator_destructor_allocator_Block_ptr) -> Self {
        Self { __ptr_: __p, __deleter_: __d }
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        let this = Self { __ptr_: Self::release(__u) };
        _ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn new_ClassType_c76e(__u: *mut unique_ptr_ClassType) -> Self {
        let this = Self { __ptr_: unique_ptr_ClassType::release(__u) as *mut AggregateType };
        _ = default_delete_AggregateType::new_ClassType_0(*unique_ptr_ClassType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_StructType_a80f(__u: *mut unique_ptr_StructType) -> Self {
        let this = Self { __ptr_: unique_ptr_StructType::release(__u) as *mut AggregateType };
        _ = default_delete_AggregateType::new_StructType_0(*unique_ptr_StructType::get_deleter(__u));
        this
    }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn new_e409(__u: *mut unique_ptr_AbstractTypeDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_AbstractTypeDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_AbstractTypeDeclaration_0(*unique_ptr_AbstractTypeDeclaration::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_AssertStatement_2e96(__u: *mut unique_ptr_AssertStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_AssertStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_AssertStatement_0(*unique_ptr_AssertStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_caba(__u: *mut unique_ptr_AssignmentExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_AssignmentExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_AssignmentExpression_0(*unique_ptr_AssignmentExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_df00(__u: *mut unique_ptr_AssumeTypeImpossibleExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_AssumeTypeImpossibleExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_AssumeTypeImpossibleExpression_0(
            *unique_ptr_AssumeTypeImpossibleExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ec0a(__u: *mut unique_ptr_BasicTypeExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_BasicTypeExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_BasicTypeExpression_0(*unique_ptr_BasicTypeExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e141(__u: *mut unique_ptr_BitFieldStructDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_BitFieldStructDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_BitFieldStructDeclaration_0(
            *unique_ptr_BitFieldStructDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_BlockStatement_224d(__u: *mut unique_ptr_BlockStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_BlockStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_BlockStatement_0(*unique_ptr_BlockStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_BreakStatement_e206(__u: *mut unique_ptr_BreakStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_BreakStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_BreakStatement_0(*unique_ptr_BreakStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_CallExpression_73ef(__u: *mut unique_ptr_CallExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_CallExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_CallExpression_0(*unique_ptr_CallExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1120(__u: *mut unique_ptr_CallMethodExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_CallMethodExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_CallMethodExpression_0(*unique_ptr_CallMethodExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ClassBody_971a(__u: *mut unique_ptr_ClassBody) -> Self {
        let this = Self { __ptr_: unique_ptr_ClassBody::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ClassBody_0(*unique_ptr_ClassBody::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ClassDeclaration_c001(__u: *mut unique_ptr_ClassDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_ClassDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ClassDeclaration_0(*unique_ptr_ClassDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a369(__u: *mut unique_ptr_ConditionalExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ConditionalExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_ConditionalExpression_0(*unique_ptr_ConditionalExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ConstDeclaration_3c81(__u: *mut unique_ptr_ConstDeclaration) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ConstDeclaration::release(__u)).base.base };
        _ = default_delete_AstNode::new_ConstDeclaration_0(*unique_ptr_ConstDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_003a(__u: *mut unique_ptr_ContinueStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ContinueStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_ContinueStatement_0(*unique_ptr_ContinueStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7388(__u: *mut unique_ptr_CppIncludeDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_CppIncludeDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_CppIncludeDeclaration_0(*unique_ptr_CppIncludeDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_DebugStatement_8136(__u: *mut unique_ptr_DebugStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_DebugStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_DebugStatement_0(*unique_ptr_DebugStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7a5f(__u: *mut unique_ptr_DereferenceExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_DereferenceExpression::release(__u)).base.base.base };
        _ = default_delete_AstNode::new_DereferenceExpression_0(*unique_ptr_DereferenceExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2f70(__u: *mut unique_ptr_ElementAccessExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ElementAccessExpression::release(__u)).base.base.base };
        _ = default_delete_AstNode::new_ElementAccessExpression_0(*unique_ptr_ElementAccessExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_762e(__u: *mut unique_ptr_ExpressionStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ExpressionStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_ExpressionStatement_0(*unique_ptr_ExpressionStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_8d70(__u: *mut unique_ptr_ExternConstDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternConstDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ExternConstDeclaration_0(*unique_ptr_ExternConstDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2573(__u: *mut unique_ptr_ExternalBuiltinDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternalBuiltinDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ExternalBuiltinDeclaration_0(
            *unique_ptr_ExternalBuiltinDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_4d9d(__u: *mut unique_ptr_ExternalMacroDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternalMacroDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ExternalMacroDeclaration_0(*unique_ptr_ExternalMacroDeclaration::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_497f(__u: *mut unique_ptr_ExternalRuntimeDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternalRuntimeDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ExternalRuntimeDeclaration_0(
            *unique_ptr_ExternalRuntimeDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5835(__u: *mut unique_ptr_FieldAccessExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_FieldAccessExpression::release(__u)).base.base.base };
        _ = default_delete_AstNode::new_FieldAccessExpression_0(*unique_ptr_FieldAccessExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1714(__u: *mut unique_ptr_FloatingPointLiteralExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_FloatingPointLiteralExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_FloatingPointLiteralExpression_0(
            *unique_ptr_FloatingPointLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ForLoopStatement_34bd(__u: *mut unique_ptr_ForLoopStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_ForLoopStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_ForLoopStatement_0(*unique_ptr_ForLoopStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5eb9(__u: *mut unique_ptr_FunctionTypeExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_FunctionTypeExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_FunctionTypeExpression_0(*unique_ptr_FunctionTypeExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_682e(__u: *mut unique_ptr_GenericCallableDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_GenericCallableDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_GenericCallableDeclaration_0(
            *unique_ptr_GenericCallableDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_2a16(__u: *mut unique_ptr_GenericTypeDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_GenericTypeDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_GenericTypeDeclaration_0(*unique_ptr_GenericTypeDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_GotoStatement_28da(__u: *mut unique_ptr_GotoStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_GotoStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_GotoStatement_0(*unique_ptr_GotoStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Identifier_a289(__u: *mut unique_ptr_Identifier) -> Self {
        let this = Self { __ptr_: unique_ptr_Identifier::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_Identifier_0(*unique_ptr_Identifier::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_4b32(__u: *mut unique_ptr_IdentifierExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_IdentifierExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_IdentifierExpression_0(*unique_ptr_IdentifierExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_IfStatement_1812(__u: *mut unique_ptr_IfStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_IfStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_IfStatement_0(*unique_ptr_IfStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_e11c(__u: *mut unique_ptr_IncrementDecrementExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_IncrementDecrementExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_IncrementDecrementExpression_0(
            *unique_ptr_IncrementDecrementExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_75da(__u: *mut unique_ptr_IntegerLiteralExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_IntegerLiteralExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_IntegerLiteralExpression_0(*unique_ptr_IntegerLiteralExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_1643(__u: *mut unique_ptr_IntrinsicCallExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_IntrinsicCallExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_IntrinsicCallExpression_0(*unique_ptr_IntrinsicCallExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_c1c2(__u: *mut unique_ptr_IntrinsicDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_IntrinsicDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_IntrinsicDeclaration_0(*unique_ptr_IntrinsicDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_5668(__u: *mut unique_ptr_LogicalAndExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_LogicalAndExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_LogicalAndExpression_0(*unique_ptr_LogicalAndExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_beff(__u: *mut unique_ptr_LogicalOrExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_LogicalOrExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_LogicalOrExpression_0(*unique_ptr_LogicalOrExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2843(__u: *mut unique_ptr_NamespaceDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_NamespaceDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_NamespaceDeclaration_0(*unique_ptr_NamespaceDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_NewExpression_d524(__u: *mut unique_ptr_NewExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_NewExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_NewExpression_0(*unique_ptr_NewExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_1efc(__u: *mut unique_ptr_PrecomputedTypeExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_PrecomputedTypeExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_PrecomputedTypeExpression_0(
            *unique_ptr_PrecomputedTypeExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ReturnStatement_87f0(__u: *mut unique_ptr_ReturnStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_ReturnStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_ReturnStatement_0(*unique_ptr_ReturnStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_decc(__u: *mut unique_ptr_SpecializationDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_SpecializationDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_SpecializationDeclaration_0(
            *unique_ptr_SpecializationDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_SpreadExpression_bd1f(__u: *mut unique_ptr_SpreadExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_SpreadExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_SpreadExpression_0(*unique_ptr_SpreadExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7821(__u: *mut unique_ptr_StatementExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_StatementExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_StatementExpression_0(*unique_ptr_StatementExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_3c84(__u: *mut unique_ptr_StringLiteralExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_StringLiteralExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_StringLiteralExpression_0(*unique_ptr_StringLiteralExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_eecd(__u: *mut unique_ptr_StructDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_StructDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_StructDeclaration_0(*unique_ptr_StructDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_StructExpression_6cb8(__u: *mut unique_ptr_StructExpression) -> Self {
        let this = Self { __ptr_: unique_ptr_StructExpression::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_StructExpression_0(*unique_ptr_StructExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_fe7a(__u: *mut unique_ptr_TailCallStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TailCallStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_TailCallStatement_0(*unique_ptr_TailCallStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_9bf8(__u: *mut unique_ptr_TorqueBuiltinDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_TorqueBuiltinDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_TorqueBuiltinDeclaration_0(*unique_ptr_TorqueBuiltinDeclaration::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_7fa2(__u: *mut unique_ptr_TorqueMacroDeclaration) -> Self {
        let this = Self { __ptr_: unique_ptr_TorqueMacroDeclaration::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_TorqueMacroDeclaration_0(*unique_ptr_TorqueMacroDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TryHandler_a2e3(__u: *mut unique_ptr_TryHandler) -> Self {
        let this = Self { __ptr_: unique_ptr_TryHandler::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_TryHandler_0(*unique_ptr_TryHandler::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ca9a(__u: *mut unique_ptr_TryLabelExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TryLabelExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_TryLabelExpression_0(*unique_ptr_TryLabelExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_d6e2(__u: *mut unique_ptr_TypeAliasDeclaration) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_TypeAliasDeclaration::release(__u)).base.base.base };
        _ = default_delete_AstNode::new_TypeAliasDeclaration_0(*unique_ptr_TypeAliasDeclaration::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_2807(__u: *mut unique_ptr_UnionTypeExpression) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_UnionTypeExpression::release(__u)).base.base };
        _ = default_delete_AstNode::new_UnionTypeExpression_0(*unique_ptr_UnionTypeExpression::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_f062(__u: *mut unique_ptr_VarDeclarationStatement) -> Self {
        let this = Self { __ptr_: unique_ptr_VarDeclarationStatement::release(__u) as *mut AstNode };
        _ = default_delete_AstNode::new_VarDeclarationStatement_0(*unique_ptr_VarDeclarationStatement::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_WhileStatement_8cfd(__u: *mut unique_ptr_WhileStatement) -> Self {
        let this = Self { __ptr_: &raw mut (*unique_ptr_WhileStatement::release(__u)).base.base };
        _ = default_delete_AstNode::new_WhileStatement_0(*unique_ptr_WhileStatement::get_deleter(__u));
        this
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn new_Builtin_d405(__u: *mut unique_ptr_Builtin) -> Self {
        let this = Self { __ptr_: unique_ptr_Builtin::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_Builtin_0(*unique_ptr_Builtin::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ExternConstant_a8c2(__u: *mut unique_ptr_ExternConstant) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternConstant::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_ExternConstant_0(*unique_ptr_ExternConstant::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_ExternMacro_6147(__u: *mut unique_ptr_ExternMacro) -> Self {
        let this = Self { __ptr_: unique_ptr_ExternMacro::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_ExternMacro_0(*unique_ptr_ExternMacro::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_GenericCallable_35fd(__u: *mut unique_ptr_GenericCallable) -> Self {
        let this = Self { __ptr_: unique_ptr_GenericCallable::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_GenericCallable_0(*unique_ptr_GenericCallable::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_GenericType_a0bb(__u: *mut unique_ptr_GenericType) -> Self {
        let this = Self { __ptr_: unique_ptr_GenericType::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_GenericType_0(*unique_ptr_GenericType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Intrinsic_4c7c(__u: *mut unique_ptr_Intrinsic) -> Self {
        let this = Self { __ptr_: unique_ptr_Intrinsic::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_Intrinsic_0(*unique_ptr_Intrinsic::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Method_6ae9(__u: *mut unique_ptr_Method) -> Self {
        let this = Self { __ptr_: unique_ptr_Method::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_Method_0(*unique_ptr_Method::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_Namespace_95ed(__u: *mut unique_ptr_Namespace) -> Self {
        let this = Self { __ptr_: unique_ptr_Namespace::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_Namespace_0(*unique_ptr_Namespace::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a315(__u: *mut unique_ptr_NamespaceConstant) -> Self {
        let this = Self { __ptr_: unique_ptr_NamespaceConstant::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_NamespaceConstant_0(*unique_ptr_NamespaceConstant::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_RuntimeFunction_1625(__u: *mut unique_ptr_RuntimeFunction) -> Self {
        let this = Self { __ptr_: unique_ptr_RuntimeFunction::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_RuntimeFunction_0(*unique_ptr_RuntimeFunction::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TorqueMacro_c122(__u: *mut unique_ptr_TorqueMacro) -> Self {
        let this = Self { __ptr_: unique_ptr_TorqueMacro::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_TorqueMacro_0(*unique_ptr_TorqueMacro::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TypeAlias_3695(__u: *mut unique_ptr_TypeAlias) -> Self {
        let this = Self { __ptr_: unique_ptr_TypeAlias::release(__u) as *mut Declarable };
        _ = default_delete_Declarable::new_TypeAlias_0(*unique_ptr_TypeAlias::get_deleter(__u));
        this
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn new_AbstractType_1c2e(__u: *mut unique_ptr_AbstractType) -> Self {
        let this = Self { __ptr_: unique_ptr_AbstractType::release(__u) as *mut Type };
        _ = default_delete_Type::new_AbstractType_0(*unique_ptr_AbstractType::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_TopType_0c08(__u: *mut unique_ptr_TopType) -> Self {
        let this = Self { __ptr_: unique_ptr_TopType::release(__u) as *mut Type };
        _ = default_delete_Type::new_TopType_0(*unique_ptr_TopType::get_deleter(__u));
        this
    }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset(this, Self::release(__u));
        this
    }
}

impl unique_ptr_b6ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*const ExternMacro>()); }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*const ExternMacro>()); }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_const_ClassType_ptr_void_ptr>());
    }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_const_Macro_ptr_void_ptr>());
    }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_2dd3>()); }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_3120>()); }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_f7c6>()); }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_0053>()); }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_0f90>()); }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_0dda>()); }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_8859>()); }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_8139>()); }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_d4ca>()); }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_5ff8>()); }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_57fd>()); }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_0906>()); }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_30c1>()); }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_Block_ptr_void_ptr>()); }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__hash_node_BuiltinPointerType_void_ptr>());
    }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__hash_node_UnionType_void_ptr>()); }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node_const_Item_ptr_void_ptr>());
    }
}

impl unique_ptr_85cb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>());
    }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>());
    }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::reset(this, std::ptr::null_mut::<__tree_node___value_type_fn_Symbol_void_ptr>());
    }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_626b>()); }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_f607>()); }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_dac4>()); }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_e233>()); }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_9539>()); }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_e12c>()); }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_ef39>()); }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_0a9b>()); }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_5506>()); }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_c194>()); }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_0463>()); }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_6fc0>()); }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_a8af>()); }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_d861>()); }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_c7d7>()); }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_087f>()); }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_154f>()); }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_ebfa>()); }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_db3d>()); }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_81d5>()); }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_327a>()); }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_4225>()); }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_c5c5>()); }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_CppInclude_void_ptr>()); }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<__tree_node_SourceId_void_ptr>()); }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<JsonObject>()); }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<JsonArray>()); }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InstanceTypeTree>()); }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AbstractType>()); }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AbstractTypeDeclaration>()); }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AggregateType>()); }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AssertStatement>()); }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AssignmentExpression>()); }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AssumeTypeImpossibleExpression>()); }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<AstNode>()); }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BasicTypeExpression>()); }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Binding_LocalLabel>()); }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Binding_LocalValue>()); }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BitFieldStructDeclaration>()); }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BitFieldStructType>()); }
}

impl unique_ptr_Block_ptr_ptr_a2cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<*mut Block>()); }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BlockStatement>()); }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<BreakStatement>()); }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Builtin>()); }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CallExpression>()); }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CallMethodExpression>()); }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ClassBody>()); }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ClassDeclaration>()); }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ClassType>()); }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ConditionalExpression>()); }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ConstDeclaration>()); }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ContinueStatement>()); }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<CppIncludeDeclaration>()); }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DebugStatement>()); }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Declarable>()); }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<DereferenceExpression>()); }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ElementAccessExpression>()); }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExpressionStatement>()); }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternConstDeclaration>()); }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternConstant>()); }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternMacro>()); }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternalBuiltinDeclaration>()); }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternalMacroDeclaration>()); }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ExternalRuntimeDeclaration>()); }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FieldAccessExpression>()); }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FloatingPointLiteralExpression>()); }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ForLoopStatement>()); }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<FunctionTypeExpression>()); }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GenericCallable>()); }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GenericCallableDeclaration>()); }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GenericType>()); }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GenericTypeDeclaration>()); }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GlobalContext>()); }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<GotoStatement>()); }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Identifier>()); }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IdentifierExpression>()); }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IfStatement>()); }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IncrementDecrementExpression>()); }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<InstructionBase>()); }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IntegerLiteralExpression>()); }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Intrinsic>()); }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IntrinsicCallExpression>()); }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<IntrinsicDeclaration>()); }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<LogicalAndExpression>()); }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<LogicalOrExpression>()); }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Method>()); }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Namespace>()); }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<NamespaceConstant>()); }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<NamespaceDeclaration>()); }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<NewExpression>()); }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ParseResultHolderBase>()); }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<PrecomputedTypeExpression>()); }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<ReturnStatement>()); }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Rule>()); }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<RuntimeFunction>()); }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SpecializationDeclaration>()); }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<SpreadExpression>()); }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StatementExpression>()); }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StringLiteralExpression>()); }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StructDeclaration>()); }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StructExpression>()); }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<StructType>()); }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Symbol>()); }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TailCallStatement>()); }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TopType>()); }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TorqueBuiltinDeclaration>()); }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TorqueMacro>()); }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TorqueMacroDeclaration>()); }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TryHandler>()); }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TryLabelExpression>()); }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<Type>()); }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TypeAlias>()); }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TypeAliasDeclaration>()); }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<TypeOracle>()); }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<UnionTypeExpression>()); }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<VarDeclarationStatement>()); }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<WhileStatement>()); }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn op_deref_f5db(this: *const Self) -> *mut __hash_node_const_ClassType_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn op_deref_0345(this: *const Self) -> *mut __hash_node_const_Macro_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn op_deref_7ac8(this: *const Self) -> *mut __hash_node_2dd3 { (*this).__ptr_ }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn op_deref_2125(this: *const Self) -> *mut __hash_node_3120 { (*this).__ptr_ }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn op_deref_8911(this: *const Self) -> *mut __hash_node_f7c6 { (*this).__ptr_ }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn op_deref_dccf(this: *const Self) -> *mut __hash_node_0053 { (*this).__ptr_ }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn op_deref_da64(this: *const Self) -> *mut __hash_node_0f90 { (*this).__ptr_ }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn op_deref_a99d(this: *const Self) -> *mut __hash_node_0dda { (*this).__ptr_ }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn op_deref_adfc(this: *const Self) -> *mut __hash_node_8859 { (*this).__ptr_ }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn op_deref_741e(this: *const Self) -> *mut __hash_node_8139 { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn op_deref_fb5d(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn op_deref_d2b3(this: *const Self) -> *mut __hash_node_d4ca { (*this).__ptr_ }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn op_deref_cff8(this: *const Self) -> *mut __hash_node_5ff8 { (*this).__ptr_ }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn op_deref_9dad(this: *const Self) -> *mut __hash_node_57fd { (*this).__ptr_ }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn op_deref_81c7(this: *const Self) -> *mut __hash_node_0906 { (*this).__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn op_deref_47f0(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn op_deref_9da6(this: *const Self) -> *mut __hash_node_30c1 { (*this).__ptr_ }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn op_deref_db25(this: *const Self) -> *mut __hash_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn op_deref_6ba1(this: *const Self) -> *mut __hash_node_Block_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn op_deref_c3c6(this: *const Self) -> *mut __hash_node_BuiltinPointerType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn op_deref_05f0(this: *const Self) -> *mut __hash_node_UnionType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn op_deref_5cf2(this: *const Self) -> *mut __tree_node_const_Item_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn op_deref_8515(this: *const Self) -> *mut __tree_node_const_Type_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn op_deref_83bd(this: *const Self) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        (*this).__ptr_
    }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn op_deref_aced(this: *const Self) -> *mut __tree_node_626b { (*this).__ptr_ }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn op_deref_6930(this: *const Self) -> *mut __tree_node_f607 { (*this).__ptr_ }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn op_deref_c812(this: *const Self) -> *mut __tree_node_dac4 { (*this).__ptr_ }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn op_deref_8745(this: *const Self) -> *mut __tree_node_e233 { (*this).__ptr_ }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn op_deref_71e2(this: *const Self) -> *mut __tree_node_9539 { (*this).__ptr_ }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn op_deref_8edb(this: *const Self) -> *mut __tree_node_e12c { (*this).__ptr_ }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn op_deref_444f(this: *const Self) -> *mut __tree_node_ef39 { (*this).__ptr_ }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn op_deref_b7fb(this: *const Self) -> *mut __tree_node_7f6d { (*this).__ptr_ }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn op_deref_50ab(this: *const Self) -> *mut __tree_node_0a9b { (*this).__ptr_ }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn op_deref_f4e2(this: *const Self) -> *mut __tree_node_2ade { (*this).__ptr_ }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn op_deref_33ce(this: *const Self) -> *mut __tree_node_5506 { (*this).__ptr_ }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn op_deref_c37c(this: *const Self) -> *mut __tree_node_c194 { (*this).__ptr_ }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn op_deref_fc5c(this: *const Self) -> *mut __tree_node_0463 { (*this).__ptr_ }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn op_deref_ae09(this: *const Self) -> *mut __tree_node_6fc0 { (*this).__ptr_ }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn op_deref_c763(this: *const Self) -> *mut __tree_node_a8af { (*this).__ptr_ }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn op_deref_61b5(this: *const Self) -> *mut __tree_node_d861 { (*this).__ptr_ }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn op_deref_dfbf(this: *const Self) -> *mut __tree_node_c7d7 { (*this).__ptr_ }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn op_deref_0a6e(this: *const Self) -> *mut __tree_node_087f { (*this).__ptr_ }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn op_deref_08b1(this: *const Self) -> *mut __tree_node_154f { (*this).__ptr_ }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn op_deref_3338(this: *const Self) -> *mut __tree_node_ebfa { (*this).__ptr_ }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn op_deref_853b(this: *const Self) -> *mut __tree_node_db3d { (*this).__ptr_ }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn op_deref_2204(this: *const Self) -> *mut __tree_node_81d5 { (*this).__ptr_ }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn op_deref_2b01(this: *const Self) -> *mut __tree_node_327a { (*this).__ptr_ }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn op_deref_334c(this: *const Self) -> *mut __tree_node_4225 { (*this).__ptr_ }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn op_deref_5c92(this: *const Self) -> *mut __tree_node_c5c5 { (*this).__ptr_ }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn op_deref_8394(this: *const Self) -> *mut __tree_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn op_deref_1108(this: *const Self) -> *mut __tree_node_CppInclude_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn op_deref_6bd8(this: *const Self) -> *mut __tree_node_SourceId_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn op_deref_JsonObject_ptr_0(self) -> *mut JsonObject { self.__ptr_ }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn op_deref_JsonArray_ptr_0(self) -> *mut JsonArray { self.__ptr_ }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn op_deref_InstructionBase_ptr_0(self) -> *mut InstructionBase { self.__ptr_ }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_const_ClassType_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_const_Macro_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_2dd3 { (*this).__ptr_ }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_3120 { (*this).__ptr_ }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_f7c6 { (*this).__ptr_ }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_0053 { (*this).__ptr_ }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_0f90 { (*this).__ptr_ }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_45921(this: *const Self) -> *mut __hash_node_0dda { (*this).__ptr_ }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_8859 { (*this).__ptr_ }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_8139 { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_6c05a(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_d4ca { (*this).__ptr_ }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_17dd9(this: *const Self) -> *mut __hash_node_5ff8 { (*this).__ptr_ }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_57fd { (*this).__ptr_ }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_0906 { (*this).__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_de336(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_30c1 { (*this).__ptr_ }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_ce268(this: *const Self) -> *mut __hash_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_Block_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_BuiltinPointerType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __hash_node_UnionType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut __tree_node_f607 { (*this).__ptr_ }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InstanceTypeTree { self.__ptr_ }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AggregateType { self.__ptr_ }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Binding_LocalLabel { self.__ptr_ }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Binding_LocalValue { self.__ptr_ }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut BitFieldStructType { self.__ptr_ }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Declarable { self.__ptr_ }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut GlobalContext { self.__ptr_ }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut InstructionBase { self.__ptr_ }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_06925(self) -> *mut ParseResultHolderBase { self.__ptr_ }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Rule { self.__ptr_ }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn get(self) -> *mut *const ExternMacro { self.__ptr_ }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_const_ClassType_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_const_Macro_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_2dd3 { (*this).__ptr_ }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_3120 { (*this).__ptr_ }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_f7c6 { (*this).__ptr_ }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_0053 { (*this).__ptr_ }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_0f90 { (*this).__ptr_ }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn __Cr_get_const_3b840(this: *const Self) -> *mut __hash_node_0dda { (*this).__ptr_ }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_8859 { (*this).__ptr_ }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_8139 { (*this).__ptr_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_get_const_22a0e(this: *const Self) -> *mut __hash_node_459f { (*this).__ptr_ }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_d4ca { (*this).__ptr_ }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn __Cr_get_const_cb560(this: *const Self) -> *mut __hash_node_5ff8 { (*this).__ptr_ }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_57fd { (*this).__ptr_ }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_0906 { (*this).__ptr_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_get_const_1b69a(this: *const Self) -> *mut __hash_node_9506 { (*this).__ptr_ }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_30c1 { (*this).__ptr_ }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn __Cr_get_const_951ff(this: *const Self) -> *mut __hash_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_Block_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_BuiltinPointerType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __hash_node_UnionType_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_const_Item_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_const_Type_ptr_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node___value_type_fn_Symbol_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_626b { (*this).__ptr_ }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_f607 { (*this).__ptr_ }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_dac4 { (*this).__ptr_ }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_e233 { (*this).__ptr_ }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_9539 { (*this).__ptr_ }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_e12c { (*this).__ptr_ }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_ef39 { (*this).__ptr_ }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn __Cr_get_const_1fe75(this: *const Self) -> *mut __tree_node_7f6d { (*this).__ptr_ }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_0a9b { (*this).__ptr_ }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn __Cr_get_const_d174e(this: *const Self) -> *mut __tree_node_2ade { (*this).__ptr_ }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_5506 { (*this).__ptr_ }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_c194 { (*this).__ptr_ }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_0463 { (*this).__ptr_ }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_6fc0 { (*this).__ptr_ }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_a8af { (*this).__ptr_ }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_d861 { (*this).__ptr_ }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn __Cr_get_const_e4a81(this: *const Self) -> *mut __tree_node_c7d7 { (*this).__ptr_ }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_087f { (*this).__ptr_ }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_154f { (*this).__ptr_ }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_ebfa { (*this).__ptr_ }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_db3d { (*this).__ptr_ }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_81d5 { (*this).__ptr_ }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_327a { (*this).__ptr_ }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_4225 { (*this).__ptr_ }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_c5c5 { (*this).__ptr_ }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn __Cr_get_const_ce38a(this: *const Self) -> *mut __tree_node_string_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_CppInclude_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut __tree_node_SourceId_void_ptr { (*this).__ptr_ }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn __Cr_get_const_a8dab(this: *const Self) -> *mut string { (*this).__ptr_ }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn get(self) -> *mut InstanceTypeTree { self.__ptr_ }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn get(self) -> *mut AbstractType { self.__ptr_ }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut AbstractTypeDeclaration { self.__ptr_ }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn get(self) -> *mut AggregateType { self.__ptr_ }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut AssertStatement { self.__ptr_ }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut AssignmentExpression { self.__ptr_ }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut AssumeTypeImpossibleExpression { self.__ptr_ }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut BasicTypeExpression { self.__ptr_ }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn get(self) -> *mut Binding_LocalLabel { self.__ptr_ }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn get(self) -> *mut Binding_LocalValue { self.__ptr_ }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut BitFieldStructDeclaration { self.__ptr_ }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn get(self) -> *mut BitFieldStructType { self.__ptr_ }
}

impl unique_ptr_Block_ptr_ptr_a2cc {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut *mut Block { (*this).__ptr_ }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut BlockStatement { self.__ptr_ }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut BreakStatement { self.__ptr_ }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn get(self) -> *mut Builtin { self.__ptr_ }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut CallExpression { self.__ptr_ }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut CallMethodExpression { self.__ptr_ }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn get(self) -> *mut ClassBody { self.__ptr_ }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ClassDeclaration { self.__ptr_ }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn get(self) -> *mut ClassType { self.__ptr_ }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut ConditionalExpression { self.__ptr_ }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ConstDeclaration { self.__ptr_ }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut ContinueStatement { self.__ptr_ }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut CppIncludeDeclaration { self.__ptr_ }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut DebugStatement { self.__ptr_ }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn get(self) -> *mut Declarable { self.__ptr_ }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut DereferenceExpression { self.__ptr_ }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut ElementAccessExpression { self.__ptr_ }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut ExpressionStatement { self.__ptr_ }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternConstDeclaration { self.__ptr_ }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternConstant { self.__ptr_ }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternMacro { self.__ptr_ }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternalBuiltinDeclaration { self.__ptr_ }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternalMacroDeclaration { self.__ptr_ }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut ExternalRuntimeDeclaration { self.__ptr_ }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut FieldAccessExpression { self.__ptr_ }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut FloatingPointLiteralExpression { self.__ptr_ }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut ForLoopStatement { self.__ptr_ }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut FunctionTypeExpression { self.__ptr_ }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn get(self) -> *mut GenericCallable { self.__ptr_ }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut GenericCallableDeclaration { self.__ptr_ }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn get(self) -> *mut GenericType { self.__ptr_ }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut GenericTypeDeclaration { self.__ptr_ }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut GotoStatement { self.__ptr_ }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn get(self) -> *mut Identifier { self.__ptr_ }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut IdentifierExpression { self.__ptr_ }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut IfStatement { self.__ptr_ }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut IncrementDecrementExpression { self.__ptr_ }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn get(self) -> *mut InstructionBase { self.__ptr_ }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut IntegerLiteralExpression { self.__ptr_ }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn get(self) -> *mut Intrinsic { self.__ptr_ }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut IntrinsicCallExpression { self.__ptr_ }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut IntrinsicDeclaration { self.__ptr_ }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut LogicalAndExpression { self.__ptr_ }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut LogicalOrExpression { self.__ptr_ }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn get(self) -> *mut Method { self.__ptr_ }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn get(self) -> *mut Namespace { self.__ptr_ }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn get(self) -> *mut NamespaceConstant { self.__ptr_ }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut NamespaceDeclaration { self.__ptr_ }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut NewExpression { self.__ptr_ }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut PrecomputedTypeExpression { self.__ptr_ }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut ReturnStatement { self.__ptr_ }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn get(self) -> *mut Rule { self.__ptr_ }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn get(self) -> *mut RuntimeFunction { self.__ptr_ }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut SpecializationDeclaration { self.__ptr_ }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut SpreadExpression { self.__ptr_ }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut StatementExpression { self.__ptr_ }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut StringLiteralExpression { self.__ptr_ }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut StructDeclaration { self.__ptr_ }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut StructExpression { self.__ptr_ }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn get(self) -> *mut StructType { self.__ptr_ }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn get(self) -> *mut Symbol { self.__ptr_ }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut TailCallStatement { self.__ptr_ }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn get(self) -> *mut TopType { self.__ptr_ }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut TorqueBuiltinDeclaration { self.__ptr_ }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn get(self) -> *mut TorqueMacro { self.__ptr_ }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut TorqueMacroDeclaration { self.__ptr_ }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn get(self) -> *mut TryHandler { self.__ptr_ }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut TryLabelExpression { self.__ptr_ }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn get(self) -> *mut TypeAlias { self.__ptr_ }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn get(self) -> *mut TypeAliasDeclaration { self.__ptr_ }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn get(self) -> *mut UnionTypeExpression { self.__ptr_ }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut VarDeclarationStatement { self.__ptr_ }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn get(self) -> *mut WhileStatement { self.__ptr_ }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __temporary_buffer_deleter_const_ExternMacro_ptr {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_0eee { &raw mut (*this).__deleter_ }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_da7d { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_f611 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_022c { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_5f64 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_68c9 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_2a34 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn __Cr_get_deleter_7f542(this: *mut Self) -> *mut __hash_node_destructor_7f58 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_fb22 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_56b4 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_e36f8(this: *mut Self) -> *mut __hash_node_destructor_a84b {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_c28e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn __Cr_get_deleter_cec13(this: *mut Self) -> *mut __hash_node_destructor_2beb {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_4a5c { &raw mut (*this).__deleter_ }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_ae10 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_get_deleter_7f7b0(this: *mut Self) -> *mut __hash_node_destructor_73da {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_eb78 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn __Cr_get_deleter_9636e(this: *mut Self) -> *mut __hash_node_destructor_3557 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_6199 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_a145 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __hash_node_destructor_daab { &raw mut (*this).__deleter_ }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_e750 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_3025 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_a4d1 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_2f74 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_53f6 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_50d6 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_35d5 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_4358 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_9f76 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_699e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn __Cr_get_deleter_9c00d(this: *mut Self) -> *mut __tree_node_destructor_de30 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_938c { &raw mut (*this).__deleter_ }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_86178(this: *mut Self) -> *mut __tree_node_destructor_f96f {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_7155 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_5247 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_eed5 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_394a { &raw mut (*this).__deleter_ }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_64ae { &raw mut (*this).__deleter_ }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_b612 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn __Cr_get_deleter_aa61b(this: *mut Self) -> *mut __tree_node_destructor_3916 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_caea { &raw mut (*this).__deleter_ }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_6ea4 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_e8d5 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_c8d8 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_24ef { &raw mut (*this).__deleter_ }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_d927 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_86ad { &raw mut (*this).__deleter_ }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_5419 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn __Cr_get_deleter_95d1d(this: *mut Self) -> *mut __tree_node_destructor_ed72 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_46a8 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __tree_node_destructor_ee89 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_JsonObject {
        this as *mut default_delete_JsonObject
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_JsonArray {
        this as *mut default_delete_JsonArray
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_InstanceTypeTree {
        this as *mut default_delete_InstanceTypeTree
    }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AbstractType {
        this as *mut default_delete_AbstractType
    }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AbstractTypeDeclaration {
        this as *mut default_delete_AbstractTypeDeclaration
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AggregateType {
        this as *mut default_delete_AggregateType
    }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AssertStatement {
        this as *mut default_delete_AssertStatement
    }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AssignmentExpression {
        this as *mut default_delete_AssignmentExpression
    }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AssumeTypeImpossibleExpression {
        this as *mut default_delete_AssumeTypeImpossibleExpression
    }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_AstNode { this as *mut default_delete_AstNode }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BasicTypeExpression {
        this as *mut default_delete_BasicTypeExpression
    }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Binding_LocalLabel {
        this as *mut default_delete_Binding_LocalLabel
    }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Binding_LocalValue {
        this as *mut default_delete_Binding_LocalValue
    }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BitFieldStructDeclaration {
        this as *mut default_delete_BitFieldStructDeclaration
    }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BitFieldStructType {
        this as *mut default_delete_BitFieldStructType
    }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BlockStatement {
        this as *mut default_delete_BlockStatement
    }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_BreakStatement {
        this as *mut default_delete_BreakStatement
    }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Builtin { this as *mut default_delete_Builtin }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CallExpression {
        this as *mut default_delete_CallExpression
    }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CallMethodExpression {
        this as *mut default_delete_CallMethodExpression
    }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ClassBody {
        this as *mut default_delete_ClassBody
    }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ClassDeclaration {
        this as *mut default_delete_ClassDeclaration
    }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ClassType {
        this as *mut default_delete_ClassType
    }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ConditionalExpression {
        this as *mut default_delete_ConditionalExpression
    }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ConstDeclaration {
        this as *mut default_delete_ConstDeclaration
    }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ContinueStatement {
        this as *mut default_delete_ContinueStatement
    }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_CppIncludeDeclaration {
        this as *mut default_delete_CppIncludeDeclaration
    }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DebugStatement {
        this as *mut default_delete_DebugStatement
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Declarable {
        this as *mut default_delete_Declarable
    }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_DereferenceExpression {
        this as *mut default_delete_DereferenceExpression
    }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ElementAccessExpression {
        this as *mut default_delete_ElementAccessExpression
    }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExpressionStatement {
        this as *mut default_delete_ExpressionStatement
    }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternConstDeclaration {
        this as *mut default_delete_ExternConstDeclaration
    }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternConstant {
        this as *mut default_delete_ExternConstant
    }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternMacro {
        this as *mut default_delete_ExternMacro
    }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternalBuiltinDeclaration {
        this as *mut default_delete_ExternalBuiltinDeclaration
    }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternalMacroDeclaration {
        this as *mut default_delete_ExternalMacroDeclaration
    }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ExternalRuntimeDeclaration {
        this as *mut default_delete_ExternalRuntimeDeclaration
    }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FieldAccessExpression {
        this as *mut default_delete_FieldAccessExpression
    }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FloatingPointLiteralExpression {
        this as *mut default_delete_FloatingPointLiteralExpression
    }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ForLoopStatement {
        this as *mut default_delete_ForLoopStatement
    }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_FunctionTypeExpression {
        this as *mut default_delete_FunctionTypeExpression
    }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GenericCallable {
        this as *mut default_delete_GenericCallable
    }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GenericCallableDeclaration {
        this as *mut default_delete_GenericCallableDeclaration
    }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GenericType {
        this as *mut default_delete_GenericType
    }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GenericTypeDeclaration {
        this as *mut default_delete_GenericTypeDeclaration
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GlobalContext {
        this as *mut default_delete_GlobalContext
    }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_GotoStatement {
        this as *mut default_delete_GotoStatement
    }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Identifier {
        this as *mut default_delete_Identifier
    }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IdentifierExpression {
        this as *mut default_delete_IdentifierExpression
    }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IfStatement {
        this as *mut default_delete_IfStatement
    }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IncrementDecrementExpression {
        this as *mut default_delete_IncrementDecrementExpression
    }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IntegerLiteralExpression {
        this as *mut default_delete_IntegerLiteralExpression
    }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Intrinsic {
        this as *mut default_delete_Intrinsic
    }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IntrinsicCallExpression {
        this as *mut default_delete_IntrinsicCallExpression
    }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_IntrinsicDeclaration {
        this as *mut default_delete_IntrinsicDeclaration
    }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_LogicalAndExpression {
        this as *mut default_delete_LogicalAndExpression
    }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_LogicalOrExpression {
        this as *mut default_delete_LogicalOrExpression
    }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Method { this as *mut default_delete_Method }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Namespace {
        this as *mut default_delete_Namespace
    }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_NamespaceConstant {
        this as *mut default_delete_NamespaceConstant
    }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_NamespaceDeclaration {
        this as *mut default_delete_NamespaceDeclaration
    }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_NewExpression {
        this as *mut default_delete_NewExpression
    }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ParseResultHolderBase {
        this as *mut default_delete_ParseResultHolderBase
    }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_PrecomputedTypeExpression {
        this as *mut default_delete_PrecomputedTypeExpression
    }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_ReturnStatement {
        this as *mut default_delete_ReturnStatement
    }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Rule { this as *mut default_delete_Rule }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_RuntimeFunction {
        this as *mut default_delete_RuntimeFunction
    }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SpecializationDeclaration {
        this as *mut default_delete_SpecializationDeclaration
    }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_SpreadExpression {
        this as *mut default_delete_SpreadExpression
    }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StatementExpression {
        this as *mut default_delete_StatementExpression
    }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StringLiteralExpression {
        this as *mut default_delete_StringLiteralExpression
    }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StructDeclaration {
        this as *mut default_delete_StructDeclaration
    }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StructExpression {
        this as *mut default_delete_StructExpression
    }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_StructType {
        this as *mut default_delete_StructType
    }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Symbol { this as *mut default_delete_Symbol }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TailCallStatement {
        this as *mut default_delete_TailCallStatement
    }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TopType { this as *mut default_delete_TopType }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TorqueBuiltinDeclaration {
        this as *mut default_delete_TorqueBuiltinDeclaration
    }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TorqueMacro {
        this as *mut default_delete_TorqueMacro
    }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TorqueMacroDeclaration {
        this as *mut default_delete_TorqueMacroDeclaration
    }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TryHandler {
        this as *mut default_delete_TryHandler
    }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TryLabelExpression {
        this as *mut default_delete_TryLabelExpression
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_Type { this as *mut default_delete_Type }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TypeAlias {
        this as *mut default_delete_TypeAlias
    }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TypeAliasDeclaration {
        this as *mut default_delete_TypeAliasDeclaration
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_TypeOracle {
        this as *mut default_delete_TypeOracle
    }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_UnionTypeExpression {
        this as *mut default_delete_UnionTypeExpression
    }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_VarDeclarationStatement {
        this as *mut default_delete_VarDeclarationStatement
    }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut default_delete_WhileStatement {
        this as *mut default_delete_WhileStatement
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.__ptr_.is_null() }
}

impl unique_ptr_b6ac {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *const ExternMacro {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*const ExternMacro>();
        t
    }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *const ExternMacro {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*const ExternMacro>();
        t
    }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_const_ClassType_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_const_Macro_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_const_Macro_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_2dd3 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_2dd3>();
        t
    }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_3120 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_3120>();
        t
    }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_f7c6 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_f7c6>();
        t
    }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_0053 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_0053>();
        t
    }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_0f90 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_0f90>();
        t
    }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn __Cr_release_e2b38(this: *mut Self) -> *mut __hash_node_0dda {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_0dda>();
        t
    }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_8859 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_8859>();
        t
    }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_8139 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_8139>();
        t
    }
}

impl unique_ptr_2c64 {
    #[inline]
    pub unsafe fn __Cr_release_cf2d0(this: *mut Self) -> *mut __hash_node_459f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_459f>();
        t
    }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_d4ca {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_d4ca>();
        t
    }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn __Cr_release_4394e(this: *mut Self) -> *mut __hash_node_5ff8 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_5ff8>();
        t
    }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_57fd {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_57fd>();
        t
    }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_0906 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_0906>();
        t
    }
}

impl unique_ptr_ab0b {
    #[inline]
    pub unsafe fn __Cr_release_e2b7c(this: *mut Self) -> *mut __hash_node_9506 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_9506>();
        t
    }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_30c1 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_30c1>();
        t
    }
}

impl unique_ptr_3daf {
    #[inline]
    pub unsafe fn __Cr_release_8fcc3(this: *mut Self) -> *mut __hash_node_string_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_string_void_ptr>();
        t
    }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_Block_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_Block_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_BuiltinPointerType_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_BuiltinPointerType_void_ptr>();
        t
    }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __hash_node_UnionType_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__hash_node_UnionType_void_ptr>();
        t
    }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_const_Item_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_const_Item_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_85cb {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_const_Type_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_const_Type_ptr_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_const_Type_ptr_void_ptr>();
        t
    }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node___value_type_fn_Symbol_void_ptr>();
        t
    }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_626b {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_626b>();
        t
    }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_f607 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_f607>();
        t
    }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_dac4 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_dac4>();
        t
    }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_e233 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_e233>();
        t
    }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_9539 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_9539>();
        t
    }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_e12c {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_e12c>();
        t
    }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_ef39 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_ef39>();
        t
    }
}

impl unique_ptr_adb2 {
    #[inline]
    pub unsafe fn __Cr_release_32f48(this: *mut Self) -> *mut __tree_node_7f6d {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_7f6d>();
        t
    }
}

impl unique_ptr_473f {
    #[inline]
    pub unsafe fn __Cr_release_ec84f(this: *mut Self) -> *mut __tree_node_7f6d {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_7f6d>();
        t
    }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_0a9b {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_0a9b>();
        t
    }
}

impl unique_ptr_f3c8 {
    #[inline]
    pub unsafe fn __Cr_release_8111d(this: *mut Self) -> *mut __tree_node_2ade {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_2ade>();
        t
    }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_5506 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_5506>();
        t
    }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_c194 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_c194>();
        t
    }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_0463 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_0463>();
        t
    }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_6fc0 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_6fc0>();
        t
    }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_a8af {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_a8af>();
        t
    }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_d861 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_d861>();
        t
    }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn __Cr_release_606b8(this: *mut Self) -> *mut __tree_node_c7d7 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_c7d7>();
        t
    }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_087f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_087f>();
        t
    }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_154f {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_154f>();
        t
    }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_ebfa {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_ebfa>();
        t
    }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_db3d {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_db3d>();
        t
    }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_81d5 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_81d5>();
        t
    }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_327a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_327a>();
        t
    }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_4225 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_4225>();
        t
    }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_c5c5 {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_c5c5>();
        t
    }
}

impl unique_ptr_23fa {
    #[inline]
    pub unsafe fn __Cr_release_1ba78(this: *mut Self) -> *mut __tree_node_string_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_string_void_ptr>();
        t
    }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_CppInclude_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_CppInclude_void_ptr>();
        t
    }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut __tree_node_SourceId_void_ptr {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__tree_node_SourceId_void_ptr>();
        t
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut JsonObject {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<JsonObject>();
        t
    }
}

impl unique_ptr_string_ptr_7010 {
    #[inline]
    pub unsafe fn __Cr_release_94a0d(this: *mut Self) -> *mut string {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<string>();
        t
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut JsonArray {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<JsonArray>();
        t
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut InstanceTypeTree {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<InstanceTypeTree>();
        t
    }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AbstractType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AbstractType>();
        t
    }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AbstractTypeDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AbstractTypeDeclaration>();
        t
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AggregateType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AggregateType>();
        t
    }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AssertStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AssertStatement>();
        t
    }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AssignmentExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AssignmentExpression>();
        t
    }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AssumeTypeImpossibleExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AssumeTypeImpossibleExpression>();
        t
    }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut AstNode {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<AstNode>();
        t
    }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BasicTypeExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BasicTypeExpression>();
        t
    }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Binding_LocalLabel {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Binding_LocalLabel>();
        t
    }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Binding_LocalValue {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Binding_LocalValue>();
        t
    }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BitFieldStructDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BitFieldStructDeclaration>();
        t
    }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BitFieldStructType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BitFieldStructType>();
        t
    }
}

impl unique_ptr_Block_ptr_ptr_a2cc {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut Block {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut Block>();
        t
    }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BlockStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BlockStatement>();
        t
    }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut BreakStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<BreakStatement>();
        t
    }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Builtin {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Builtin>();
        t
    }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CallExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CallExpression>();
        t
    }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CallMethodExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CallMethodExpression>();
        t
    }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ClassBody {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ClassBody>();
        t
    }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ClassDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ClassDeclaration>();
        t
    }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ClassType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ClassType>();
        t
    }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ConditionalExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ConditionalExpression>();
        t
    }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ConstDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ConstDeclaration>();
        t
    }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ContinueStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ContinueStatement>();
        t
    }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut CppIncludeDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<CppIncludeDeclaration>();
        t
    }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DebugStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DebugStatement>();
        t
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Declarable {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Declarable>();
        t
    }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut DereferenceExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<DereferenceExpression>();
        t
    }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ElementAccessExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ElementAccessExpression>();
        t
    }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExpressionStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExpressionStatement>();
        t
    }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternConstDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternConstDeclaration>();
        t
    }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternConstant {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternConstant>();
        t
    }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternMacro {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternMacro>();
        t
    }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternalBuiltinDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternalBuiltinDeclaration>();
        t
    }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternalMacroDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternalMacroDeclaration>();
        t
    }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ExternalRuntimeDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ExternalRuntimeDeclaration>();
        t
    }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FieldAccessExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FieldAccessExpression>();
        t
    }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FloatingPointLiteralExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FloatingPointLiteralExpression>();
        t
    }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ForLoopStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ForLoopStatement>();
        t
    }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut FunctionTypeExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<FunctionTypeExpression>();
        t
    }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GenericCallable {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GenericCallable>();
        t
    }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GenericCallableDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GenericCallableDeclaration>();
        t
    }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GenericType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GenericType>();
        t
    }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GenericTypeDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GenericTypeDeclaration>();
        t
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GlobalContext {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GlobalContext>();
        t
    }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut GotoStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<GotoStatement>();
        t
    }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Identifier {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Identifier>();
        t
    }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IdentifierExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IdentifierExpression>();
        t
    }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IfStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IfStatement>();
        t
    }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IncrementDecrementExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IncrementDecrementExpression>();
        t
    }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut InstructionBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<InstructionBase>();
        t
    }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IntegerLiteralExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IntegerLiteralExpression>();
        t
    }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Intrinsic {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Intrinsic>();
        t
    }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IntrinsicCallExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IntrinsicCallExpression>();
        t
    }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut IntrinsicDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<IntrinsicDeclaration>();
        t
    }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut LogicalAndExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<LogicalAndExpression>();
        t
    }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut LogicalOrExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<LogicalOrExpression>();
        t
    }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Method {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Method>();
        t
    }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Namespace {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Namespace>();
        t
    }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut NamespaceConstant {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<NamespaceConstant>();
        t
    }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut NamespaceDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<NamespaceDeclaration>();
        t
    }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut NewExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<NewExpression>();
        t
    }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ParseResultHolderBase {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ParseResultHolderBase>();
        t
    }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut PrecomputedTypeExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<PrecomputedTypeExpression>();
        t
    }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut ReturnStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<ReturnStatement>();
        t
    }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Rule {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Rule>();
        t
    }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut RuntimeFunction {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<RuntimeFunction>();
        t
    }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SpecializationDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SpecializationDeclaration>();
        t
    }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut SpreadExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<SpreadExpression>();
        t
    }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StatementExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StatementExpression>();
        t
    }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StringLiteralExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StringLiteralExpression>();
        t
    }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StructDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StructDeclaration>();
        t
    }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StructExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StructExpression>();
        t
    }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut StructType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<StructType>();
        t
    }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Symbol {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Symbol>();
        t
    }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TailCallStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TailCallStatement>();
        t
    }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TopType {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TopType>();
        t
    }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TorqueBuiltinDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TorqueBuiltinDeclaration>();
        t
    }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TorqueMacro {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TorqueMacro>();
        t
    }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TorqueMacroDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TorqueMacroDeclaration>();
        t
    }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TryHandler {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TryHandler>();
        t
    }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TryLabelExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TryLabelExpression>();
        t
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut Type {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<Type>();
        t
    }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TypeAlias {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TypeAlias>();
        t
    }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TypeAliasDeclaration {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TypeAliasDeclaration>();
        t
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut TypeOracle {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<TypeOracle>();
        t
    }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut UnionTypeExpression {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<UnionTypeExpression>();
        t
    }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut VarDeclarationStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<VarDeclarationStatement>();
        t
    }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut WhileStatement {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<WhileStatement>();
        t
    }
}

impl unique_ptr_b6ac {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *const ExternMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {}
    }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *const ExternMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter_const_ExternMacro_ptr::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6e55 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_const_ClassType_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_0eee::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_fa59 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_const_Macro_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_da7d::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c752 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_2dd3) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_f611::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0f00 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_3120) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_022c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a644 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_f7c6) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_5f64::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ccda {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_0053) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_68c9::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_91e8 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_0f90) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_2a34::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1e5d {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_0dda) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_7f58::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_dba7 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_8859) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_fb22::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b2ad {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_8139) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_56b4::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_d4ca) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_c28e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_297a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_5ff8) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_2beb::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_5458 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_57fd) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_4a5c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_48ba {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_0906) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_ae10::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_479e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_30c1) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_eb78::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_e2be {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_Block_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_6199::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c8ee {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_BuiltinPointerType_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_a145::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8f75 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __hash_node_UnionType_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor_daab::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0b15 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_const_Item_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_e750::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_85cb {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_const_Type_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_const_Type_ptr_5ef6___tree_deleter::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_676c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_const_Type_ptr_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_3025::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node___value_type_fn_Symbol_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_a4d1::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b209 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_626b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_2f74::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3e87 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_f607) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_53f6::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_5400 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_dac4) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_50d6::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b64e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_e233) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_35d5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_43c3 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_9539) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_4358::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_e12c) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_9f76::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_5f73 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_ef39) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_699e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_0a9b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_938c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_985e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_5506) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_7155::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a1da {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_c194) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_5247::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_94b1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_0463) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_eed5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f4d1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_6fc0) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_394a::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8dbc {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_a8af) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_64ae::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_d861) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_b612::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cd7f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_c7d7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_3916::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_959c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_087f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_caea::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_d980 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_154f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_6ea4::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_ebfa) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_e8d5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6a27 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_db3d) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_c8d8::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6d76 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_81d5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_24ef::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_327a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_d927::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_4225) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_86ad::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3252 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_c5c5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_5419::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_CppInclude_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_46a8::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_addd {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut __tree_node_SourceId_void_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor_ee89::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut JsonObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_JsonObject)).call(tmp);
        }
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut JsonArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_JsonArray)).call(tmp);
        }
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InstanceTypeTree) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InstanceTypeTree)).call(tmp);
        }
    }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AbstractType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AbstractType)).call(tmp);
        }
    }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AbstractTypeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AbstractTypeDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AggregateType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AggregateType)).call(tmp);
        }
    }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AssertStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AssertStatement)).call(tmp);
        }
    }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AssignmentExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AssignmentExpression)).call(tmp);
        }
    }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AssumeTypeImpossibleExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AssumeTypeImpossibleExpression)).call(tmp);
        }
    }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut AstNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_AstNode)).call(tmp);
        }
    }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BasicTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BasicTypeExpression)).call(tmp);
        }
    }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Binding_LocalLabel) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Binding_LocalLabel)).call(tmp);
        }
    }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Binding_LocalValue) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Binding_LocalValue)).call(tmp);
        }
    }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BitFieldStructDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BitFieldStructDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BitFieldStructType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BitFieldStructType)).call(tmp);
        }
    }
}

impl unique_ptr_Block_ptr_ptr_a2cc {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut *mut Block) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __allocator_destructor_allocator_Block_ptr::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BlockStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BlockStatement)).call(tmp);
        }
    }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut BreakStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_BreakStatement)).call(tmp);
        }
    }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Builtin) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Builtin)).call(tmp);
        }
    }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CallExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CallExpression)).call(tmp);
        }
    }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CallMethodExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CallMethodExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ClassBody) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ClassBody)).call(tmp);
        }
    }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ClassDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ClassDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ClassType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ClassType)).call(tmp);
        }
    }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ConditionalExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ConditionalExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ConstDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ConstDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ContinueStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ContinueStatement)).call(tmp);
        }
    }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut CppIncludeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_CppIncludeDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DebugStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DebugStatement)).call(tmp);
        }
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Declarable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Declarable)).call(tmp);
        }
    }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut DereferenceExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_DereferenceExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ElementAccessExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ElementAccessExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExpressionStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExpressionStatement)).call(tmp);
        }
    }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternConstDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternConstDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternConstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternConstant)).call(tmp);
        }
    }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternMacro)).call(tmp);
        }
    }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternalBuiltinDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternalBuiltinDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternalMacroDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternalMacroDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ExternalRuntimeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ExternalRuntimeDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FieldAccessExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FieldAccessExpression)).call(tmp);
        }
    }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FloatingPointLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FloatingPointLiteralExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ForLoopStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ForLoopStatement)).call(tmp);
        }
    }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut FunctionTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_FunctionTypeExpression)).call(tmp);
        }
    }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GenericCallable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GenericCallable)).call(tmp);
        }
    }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GenericCallableDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GenericCallableDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GenericType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GenericType)).call(tmp);
        }
    }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GenericTypeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GenericTypeDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GlobalContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GlobalContext)).call(tmp);
        }
    }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut GotoStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_GotoStatement)).call(tmp);
        }
    }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Identifier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Identifier)).call(tmp);
        }
    }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IdentifierExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IdentifierExpression)).call(tmp);
        }
    }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IfStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IfStatement)).call(tmp);
        }
    }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IncrementDecrementExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IncrementDecrementExpression)).call(tmp);
        }
    }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut InstructionBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_InstructionBase)).call(tmp);
        }
    }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IntegerLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IntegerLiteralExpression)).call(tmp);
        }
    }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Intrinsic) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Intrinsic)).call(tmp);
        }
    }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IntrinsicCallExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IntrinsicCallExpression)).call(tmp);
        }
    }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut IntrinsicDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_IntrinsicDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut LogicalAndExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_LogicalAndExpression)).call(tmp);
        }
    }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut LogicalOrExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_LogicalOrExpression)).call(tmp);
        }
    }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Method) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Method)).call(tmp);
        }
    }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Namespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Namespace)).call(tmp);
        }
    }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut NamespaceConstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_NamespaceConstant)).call(tmp);
        }
    }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut NamespaceDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_NamespaceDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut NewExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_NewExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ParseResultHolderBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ParseResultHolderBase)).call(tmp);
        }
    }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut PrecomputedTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_PrecomputedTypeExpression)).call(tmp);
        }
    }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut ReturnStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_ReturnStatement)).call(tmp);
        }
    }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Rule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Rule)).call(tmp);
        }
    }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut RuntimeFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_RuntimeFunction)).call(tmp);
        }
    }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SpecializationDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SpecializationDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut SpreadExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_SpreadExpression)).call(tmp);
        }
    }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StatementExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StatementExpression)).call(tmp);
        }
    }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StringLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StringLiteralExpression)).call(tmp);
        }
    }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StructDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StructDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StructExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StructExpression)).call(tmp);
        }
    }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut StructType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_StructType)).call(tmp);
        }
    }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Symbol) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Symbol)).call(tmp);
        }
    }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TailCallStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TailCallStatement)).call(tmp);
        }
    }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TopType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TopType)).call(tmp);
        }
    }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TorqueBuiltinDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TorqueBuiltinDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TorqueMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TorqueMacro)).call(tmp);
        }
    }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TorqueMacroDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TorqueMacroDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TryHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TryHandler)).call(tmp);
        }
    }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TryLabelExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TryLabelExpression)).call(tmp);
        }
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_Type)).call(tmp);
        }
    }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TypeAlias) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TypeAlias)).call(tmp);
        }
    }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TypeAliasDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TypeAliasDeclaration)).call(tmp);
        }
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut TypeOracle) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_TypeOracle)).call(tmp);
        }
    }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut UnionTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_UnionTypeExpression)).call(tmp);
        }
    }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut VarDeclarationStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_VarDeclarationStatement)).call(tmp);
        }
    }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn reset(this: *mut Self, __p: *mut WhileStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            (*(this as *const default_delete_WhileStatement)).call(tmp);
        }
    }
}

impl __unique_ptr_array_bounds_stateless {
    #[inline]
    pub unsafe fn __in_bounds_f701(self, p1: *mut *mut __hash_node_base_e817, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_a3af(self, p1: *mut *mut __hash_node_base_6e6e, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_4deb(self, p1: *mut *mut __hash_node_base_deba, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_0ec1(self, p1: *mut *mut __hash_node_base_afdb, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_4b1e(self, p1: *mut *mut __hash_node_base_3f9f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_f0ee(self, p1: *mut *mut __hash_node_base_92e5, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_f2da(self, p1: *mut *mut __hash_node_base_8b6f, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_c170(self, p1: *mut *mut __hash_node_base_5ed9, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_3380(self, p1: *mut *mut __hash_node_base_0385, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_ea19(self, p1: *mut *mut __hash_node_base_57c6, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_cc2e(self, p1: *mut *mut __hash_node_base_db03, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_4334(self, p1: *mut *mut __hash_node_base_1db0, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_758d(self, p1: *mut *mut __hash_node_base_5e66, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_b5b1(self, p1: *mut *mut __hash_node_base_b6af, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_63c2(self, p1: *mut *mut __hash_node_base_c57a, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_62ae(self, p1: *mut *mut __hash_node_base_9383, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_6022(self, p1: *mut *mut __hash_node_base_f157, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_037f(
        self,
        p1: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr,
        p2: usize,
    ) -> bool {
        true
    }

    #[inline]
    pub unsafe fn __in_bounds_68c4(self, p1: *mut *mut __hash_node_base_9947, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_434e(self, p1: *mut *mut __hash_node_base_889a, p2: usize) -> bool { true }

    #[inline]
    pub unsafe fn __in_bounds_02cd(self, p1: *mut *mut __hash_node_base_d60a, p2: usize) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2d5b {
    pub __ptr_: *mut *mut __hash_node_base_e817,
    pub __deleter_: __bucket_list_deallocator_5c97,
}

impl rt::Destroy for unique_ptr_2d5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2d5b) { unique_ptr_2d5b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a39c {
    pub __ptr_: *mut *mut __hash_node_base_6e6e,
    pub __deleter_: __bucket_list_deallocator_f83b,
}

impl rt::Destroy for unique_ptr_a39c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a39c) { unique_ptr_a39c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_c88e {
    pub __ptr_: *mut *mut __hash_node_base_deba,
    pub __deleter_: __bucket_list_deallocator_e918,
}

impl rt::Destroy for unique_ptr_c88e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c88e) { unique_ptr_c88e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a451 {
    pub __ptr_: *mut *mut __hash_node_base_afdb,
    pub __deleter_: __bucket_list_deallocator_f992,
}

impl rt::Destroy for unique_ptr_a451 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a451) { unique_ptr_a451::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_3f40 {
    pub __ptr_: *mut *mut __hash_node_base_3f9f,
    pub __deleter_: __bucket_list_deallocator_f97e,
}

impl rt::Destroy for unique_ptr_3f40 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3f40) { unique_ptr_3f40::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6d15 {
    pub __ptr_: *mut *mut __hash_node_base_d0b8,
    pub __deleter_: __bucket_list_deallocator_e82d,
}

impl rt::Destroy for unique_ptr_6d15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d15) { unique_ptr_6d15::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_0fca {
    pub __ptr_: *mut *mut __hash_node_base_92e5,
    pub __deleter_: __bucket_list_deallocator_d691,
}

impl rt::Destroy for unique_ptr_0fca {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0fca) { unique_ptr_0fca::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_b264 {
    pub __ptr_: *mut *mut __hash_node_base_8b6f,
    pub __deleter_: __bucket_list_deallocator_08a7,
}

impl rt::Destroy for unique_ptr_b264 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b264) { unique_ptr_b264::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_6821 {
    pub __ptr_: *mut *mut __hash_node_base_5ed9,
    pub __deleter_: __bucket_list_deallocator_a69a,
}

impl rt::Destroy for unique_ptr_6821 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6821) { unique_ptr_6821::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2608 {
    pub __ptr_: *mut *mut __hash_node_base_0385,
    pub __deleter_: __bucket_list_deallocator_8342,
}

impl rt::Destroy for unique_ptr_2608 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2608) { unique_ptr_2608::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_7e8e {
    pub __ptr_: *mut *mut __hash_node_base_57c6,
    pub __deleter_: __bucket_list_deallocator_08ef,
}

impl rt::Destroy for unique_ptr_7e8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_7e8e) { unique_ptr_7e8e::dtor(this) }
}

impl rt::Destroy for unique_ptr_d3c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d3c8) { unique_ptr_d3c8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_1e64 {
    pub __ptr_: *mut *mut __hash_node_base_1db0,
    pub __deleter_: __bucket_list_deallocator_290e,
}

impl rt::Destroy for unique_ptr_1e64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_1e64) { unique_ptr_1e64::dtor(this) }
}

impl rt::Destroy for unique_ptr_ff13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ff13) { unique_ptr_ff13::__Cr_dtor_2ddae(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_2209 {
    pub __ptr_: *mut *mut __hash_node_base_b6af,
    pub __deleter_: __bucket_list_deallocator_b756,
}

impl rt::Destroy for unique_ptr_2209 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2209) { unique_ptr_2209::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_8d79 {
    pub __ptr_: *mut *mut __hash_node_base_c57a,
    pub __deleter_: __bucket_list_deallocator_84da,
}

impl rt::Destroy for unique_ptr_8d79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8d79) { unique_ptr_8d79::dtor(this) }
}

impl rt::Destroy for unique_ptr_4f2c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4f2c) { unique_ptr_4f2c::__Cr_dtor_e41bf(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_19e2 {
    pub __ptr_: *mut *mut __hash_node_base_f157,
    pub __deleter_: __bucket_list_deallocator_191f,
}

impl rt::Destroy for unique_ptr_19e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_19e2) { unique_ptr_19e2::dtor(this) }
}

impl rt::Destroy for unique_ptr_f517 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f517) { unique_ptr_f517::__Cr_dtor_3ef55(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_a298 {
    pub __ptr_: *mut *mut __hash_node_base_9947,
    pub __deleter_: __bucket_list_deallocator_5c5e,
}

impl rt::Destroy for unique_ptr_a298 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a298) { unique_ptr_a298::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_978a {
    pub __ptr_: *mut *mut __hash_node_base_889a,
    pub __deleter_: __bucket_list_deallocator_b79c,
}

impl rt::Destroy for unique_ptr_978a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_978a) { unique_ptr_978a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unique_ptr_cf93 {
    pub __ptr_: *mut *mut __hash_node_base_d60a,
    pub __deleter_: __bucket_list_deallocator_e3e5,
}

impl rt::Destroy for unique_ptr_cf93 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cf93) { unique_ptr_cf93::dtor(this) }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn new_fddc() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_e817>(),
            __deleter_: __bucket_list_deallocator_5c97::new(),
        }
    }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn new_14b1() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_6e6e>(),
            __deleter_: __bucket_list_deallocator_f83b::new(),
        }
    }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn new_26f2() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_deba>(),
            __deleter_: __bucket_list_deallocator_e918::new(),
        }
    }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn new_078b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_afdb>(),
            __deleter_: __bucket_list_deallocator_f992::new(),
        }
    }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn new_3ec8() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_3f9f>(),
            __deleter_: __bucket_list_deallocator_f97e::new(),
        }
    }
}

impl unique_ptr_6d15 {
    #[inline]
    pub unsafe fn new_d6a1() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_d0b8>(),
            __deleter_: __bucket_list_deallocator_e82d::new(),
        }
    }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn new_9bb7() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_92e5>(),
            __deleter_: __bucket_list_deallocator_d691::new(),
        }
    }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn new_043e() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_8b6f>(),
            __deleter_: __bucket_list_deallocator_08a7::new(),
        }
    }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn new_227f() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_5ed9>(),
            __deleter_: __bucket_list_deallocator_a69a::__Cr_new_3281c(),
        }
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn new_a3ff() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_0385>(),
            __deleter_: __bucket_list_deallocator_8342::new(),
        }
    }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn new_7e77() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_57c6>(),
            __deleter_: __bucket_list_deallocator_08ef::new(),
        }
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn new_0fba() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_db03>(),
            __deleter_: __bucket_list_deallocator_fb24::__Cr_new_5f02e(),
        }
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn new_e46e() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_1db0>(),
            __deleter_: __bucket_list_deallocator_290e::new(),
        }
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn new_2430() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_b6af>(),
            __deleter_: __bucket_list_deallocator_b756::new(),
        }
    }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn new_271b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_c57a>(),
            __deleter_: __bucket_list_deallocator_84da::new(),
        }
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn new_139a() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_9383>(),
            __deleter_: __bucket_list_deallocator_6f60::__Cr_new_c2625(),
        }
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn new_aa9b() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_f157>(),
            __deleter_: __bucket_list_deallocator_191f::new(),
        }
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn new_de64() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>(),
            __deleter_: __bucket_list_deallocator_0095::__Cr_new_02b5e(),
        }
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn new_83a1() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_9947>(),
            __deleter_: __bucket_list_deallocator_5c5e::new(),
        }
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn new_8c8e() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_889a>(),
            __deleter_: __bucket_list_deallocator_b79c::new(),
        }
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn new_a656() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_d60a>(),
            __deleter_: __bucket_list_deallocator_e3e5::new(),
        }
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn new_e72a(p1: *mut rt::c_void, __deleter: *mut __bucket_list_deallocator_b6cf) -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<*mut __hash_node_base_5e66>(),
            __deleter_: __bucket_list_deallocator_b6cf::new___bucket_list_deallocator_b6cf_ref(__deleter),
        }
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        Self {
            __ptr_: Self::release(__u),
            __deleter_: __bucket_list_deallocator_b79c::new___bucket_list_deallocator_b79c_ref(Self::get_deleter(__u)),
        }
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn new(__u: *mut Self) -> Self {
        Self {
            __ptr_: Self::release(__u),
            __deleter_: __bucket_list_deallocator_e3e5::new___bucket_list_deallocator_e3e5_ref(Self::get_deleter(__u)),
        }
    }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_6d15 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_dtor_2ddae(this: *mut Self) {
        Self::__Cr_reset_mutrtcvoid_637c5(this, std::ptr::null_mut::<rt::c_void>());
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::reset(this, std::ptr::null_mut::<rt::c_void>()); }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_e817 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_f701(__to_address_8d92((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_6e6e {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_a3af(__to_address_6e78((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_deba {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4deb(__to_address_bd26((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_afdb {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_0ec1(__to_address_f3b6((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_3f9f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4b1e(__to_address_2e35((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_92e5 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_f0ee(__to_address_792b((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_8b6f {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_f2da(__to_address_fd2d((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_4ba8f(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_5ed9 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_c170(__to_address_c6f1((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_0385 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_3380(__to_address_c6d6((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_57c6 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_ea19(__to_address_c7d6((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_77557(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_db03 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_cc2e(__to_address_7e9c((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_1db0 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_4334(__to_address_c9d1((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_98b38(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_5e66 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_758d(__to_address_c87d((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_b6af {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_b5b1(__to_address_d009((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_c57a {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_63c2(__to_address_2f4e((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_f57c8(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_9383 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_62ae(__to_address_4ddc((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_f157 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_6022(__to_address_d94b((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_cb19d(
        this: *const Self,
        __i: usize,
    ) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_037f(__to_address_3c70((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_9947 {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_68c4(__to_address_794f((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_889a {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_434e(__to_address_7c2b((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __i: usize) -> *mut *mut __hash_node_base_d60a {
        rt::check!((*(this as *const __unique_ptr_array_bounds_stateless)).__in_bounds_02cd(__to_address_724a((*this).__ptr_), __i), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"unique_ptr.h:535: libc++ Hardening assertion __checker_.__in_bounds<deleter_type>(std::__to_address(__ptr_), __i) failed: unique_ptr<T[]>::operator[](index): index out of range\n".as_ptr()));
        (*this).__ptr_.add(__i)
    }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_5c97 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_f83b { &raw mut (*this).__deleter_ }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_e918 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_f992 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_f97e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_d691 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_08a7 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_4d814(this: *mut Self) -> *mut __bucket_list_deallocator_a69a {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_8342 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_08ef { &raw mut (*this).__deleter_ }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_5dbea(this: *mut Self) -> *mut __bucket_list_deallocator_fb24 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_290e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_d6264(this: *mut Self) -> *mut __bucket_list_deallocator_b6cf {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_b756 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_84da { &raw mut (*this).__deleter_ }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_get_deleter_5e713(this: *mut Self) -> *mut __bucket_list_deallocator_6f60 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_191f { &raw mut (*this).__deleter_ }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_db4d5(this: *mut Self) -> *mut __bucket_list_deallocator_0095 {
        &raw mut (*this).__deleter_
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_5c5e { &raw mut (*this).__deleter_ }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_b79c { &raw mut (*this).__deleter_ }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn get_deleter(this: *mut Self) -> *mut __bucket_list_deallocator_e3e5 { &raw mut (*this).__deleter_ }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_5c97 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_f83b {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_e918 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_f992 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_f97e {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_d691 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_08a7 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_7c1e9(this: *const Self) -> *const __bucket_list_deallocator_a69a {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_8342 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_08ef {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_9af41(this: *const Self) -> *const __bucket_list_deallocator_fb24 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_290e {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_aa1ba(this: *const Self) -> *const __bucket_list_deallocator_b6cf {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_b756 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_84da {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_cbffe(this: *const Self) -> *const __bucket_list_deallocator_6f60 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_191f {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn __Cr_get_deleter_const_fe4af(this: *const Self) -> *const __bucket_list_deallocator_0095 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_5c5e {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_b79c {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn get_deleter_const(this: *const Self) -> *const __bucket_list_deallocator_e3e5 {
        &raw const (*this).__deleter_
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut __hash_node_base_889a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_889a>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut *mut __hash_node_base_d60a {
        let t = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_d60a>();
        // The deleter and the optional bounds-checker are left unchanged. The bounds-checker
        // will be reinitialized appropriately when/if the unique_ptr gets assigned-to or reset.
        t
    }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn reset_83ba(this: *mut Self, __ptr: *mut *mut __hash_node_base_e817) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_5c97::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn reset_c3d6(this: *mut Self, __ptr: *mut *mut __hash_node_base_6e6e) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_f83b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn reset_1478(this: *mut Self, __ptr: *mut *mut __hash_node_base_deba) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_e918::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn reset_78b6(this: *mut Self, __ptr: *mut *mut __hash_node_base_afdb) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_f992::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn reset_da3b(this: *mut Self, __ptr: *mut *mut __hash_node_base_3f9f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_f97e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn reset_86c7(this: *mut Self, __ptr: *mut *mut __hash_node_base_92e5) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_d691::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn reset_481d(this: *mut Self, __ptr: *mut *mut __hash_node_base_8b6f) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_08a7::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn reset_db5f(this: *mut Self, __ptr: *mut *mut __hash_node_base_5ed9) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_a69a::__Cr_call___hash_node_base_5ed9_ptr_ptr_8ed40(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn reset_a450(this: *mut Self, __ptr: *mut *mut __hash_node_base_0385) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_8342::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn reset_f26f(this: *mut Self, __ptr: *mut *mut __hash_node_base_57c6) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_08ef::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_d3c8 {
    #[inline]
    pub unsafe fn reset_4fb0(this: *mut Self, __ptr: *mut *mut __hash_node_base_db03) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_fb24::__Cr_call___hash_node_base_db03_ptr_ptr_6c04b(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn reset_1694(this: *mut Self, __ptr: *mut *mut __hash_node_base_1db0) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_290e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn reset_f305(this: *mut Self, __ptr: *mut *mut __hash_node_base_5e66) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_b6cf::__Cr_call___hash_node_base_5e66_ptr_ptr_d65d6(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn reset_c10b(this: *mut Self, __ptr: *mut *mut __hash_node_base_b6af) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_b756::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn reset_c329(this: *mut Self, __ptr: *mut *mut __hash_node_base_c57a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_84da::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_4f2c {
    #[inline]
    pub unsafe fn reset_82ba(this: *mut Self, __ptr: *mut *mut __hash_node_base_9383) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_6f60::__Cr_call___hash_node_base_9383_ptr_ptr_d6905(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn reset_5124(this: *mut Self, __ptr: *mut *mut __hash_node_base_f157) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_191f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_f517 {
    #[inline]
    pub unsafe fn reset_8c32(this: *mut Self, __ptr: *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_0095::__Cr_call___hash_node_base___hash_node_string_void_ptr_pt_5d552(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn reset_c6b3(this: *mut Self, __ptr: *mut *mut __hash_node_base_9947) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_5c5e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn reset_b36e(this: *mut Self, __ptr: *mut *mut __hash_node_base_889a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_b79c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn reset_1752(this: *mut Self, __ptr: *mut *mut __hash_node_base_d60a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __ptr;
        if !tmp.is_null() {
            __bucket_list_deallocator_e3e5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_2d5b {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_e817>();
        if !tmp.is_null() {
            __bucket_list_deallocator_5c97::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a39c {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_6e6e>();
        if !tmp.is_null() {
            __bucket_list_deallocator_f83b::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_c88e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_deba>();
        if !tmp.is_null() {
            __bucket_list_deallocator_e918::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a451 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_afdb>();
        if !tmp.is_null() {
            __bucket_list_deallocator_f992::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_3f40 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_3f9f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_f97e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6d15 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_d0b8>();
        if !tmp.is_null() {
            __bucket_list_deallocator_e82d::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_0fca {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_92e5>();
        if !tmp.is_null() {
            __bucket_list_deallocator_d691::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_b264 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_8b6f>();
        if !tmp.is_null() {
            __bucket_list_deallocator_08a7::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_6821 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_5ed9>();
        if !tmp.is_null() {
            __bucket_list_deallocator_a69a::__Cr_call___hash_node_base_5ed9_ptr_ptr_8ed40(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2608 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_0385>();
        if !tmp.is_null() {
            __bucket_list_deallocator_8342::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_7e8e {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_57c6>();
        if !tmp.is_null() {
            __bucket_list_deallocator_08ef::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_1e64 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_1db0>();
        if !tmp.is_null() {
            __bucket_list_deallocator_290e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_ff13 {
    #[inline]
    pub unsafe fn __Cr_reset_mutrtcvoid_637c5(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_5e66>();
        if !tmp.is_null() {
            __bucket_list_deallocator_b6cf::__Cr_call___hash_node_base_5e66_ptr_ptr_d65d6(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2209 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_b6af>();
        if !tmp.is_null() {
            __bucket_list_deallocator_b756::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_8d79 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_c57a>();
        if !tmp.is_null() {
            __bucket_list_deallocator_84da::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_19e2 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_f157>();
        if !tmp.is_null() {
            __bucket_list_deallocator_191f::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_a298 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_9947>();
        if !tmp.is_null() {
            __bucket_list_deallocator_5c5e::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_978a {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_889a>();
        if !tmp.is_null() {
            __bucket_list_deallocator_b79c::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cf93 {
    #[inline]
    pub unsafe fn reset(this: *mut Self, p1: *mut rt::c_void) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<*mut __hash_node_base_d60a>();
        if !tmp.is_null() {
            __bucket_list_deallocator_e3e5::call(&raw mut (*this).__deleter_, tmp);
        }
    }
}

#[inline]
pub unsafe fn op_eq_InstanceTypeTree_0544(__x: unique_ptr_InstanceTypeTree, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}

#[inline]
pub unsafe fn make_unique_JsonObject_JsonObject_0(__args: *mut JsonObject) -> unique_ptr_JsonObject {
    unique_ptr_JsonObject::new_default_delete_JsonObject_0_JsonObject_ptr({
        let p_1 = rt::operator_new(size_of::<JsonObject>()) as *mut JsonObject;
        JsonObject::ctor_JsonObject_ref(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_JsonArray_JsonArray_0(__args: *mut JsonArray) -> unique_ptr_JsonArray {
    unique_ptr_JsonArray::new_default_delete_JsonArray_0_JsonArray_ptr(rt::new_at(
        rt::operator_new(size_of::<JsonArray>()) as *mut JsonArray,
        JsonArray::new_JsonArray_ref(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_InstanceTypeTree_6d68(__args: *const ClassType) -> unique_ptr_InstanceTypeTree {
    unique_ptr_InstanceTypeTree::new_c674(rt::new_at(
        rt::operator_new(size_of::<InstanceTypeTree>()) as *mut InstanceTypeTree,
        InstanceTypeTree::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5907(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlags,
    __args_4: optional_TypeExpression_ptr,
    __args_5: *mut optional_string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(p_1, *__args, __args_2, __args_3, __args_4, {
            optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_5);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_7e9a(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlags,
    __args_4: *mut TypeExpression,
    __args_5: *mut string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            optional_TypeExpression_ptr::new_TypeExpression_ptr_0(__args_4),
            {
                optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_a6aa(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: optional_TypeExpression_ptr,
    __args_5: nullopt_t,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            AbstractTypeFlags::new_AbstractTypeFlag(__args_3),
            __args_4,
            {
                *t_2.p() = optional_string::__Cr_new_nullopt_t_8e6df(__args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_6dea(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: optional_TypeExpression_ptr,
    __args_5: *mut string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            AbstractTypeFlags::new_AbstractTypeFlag(__args_3),
            __args_4,
            {
                optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_3cf5(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: *mut TypeExpression,
    __args_5: nullopt_t,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            AbstractTypeFlags::new_AbstractTypeFlag(__args_3),
            optional_TypeExpression_ptr::new_TypeExpression_ptr_0(__args_4),
            {
                *t_2.p() = optional_string::__Cr_new_nullopt_t_8e6df(__args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_b1a3(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: AbstractTypeFlag,
    __args_4: *mut TypeExpression,
    __args_5: *mut string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, optional_string);
    unique_ptr_AbstractTypeDeclaration::new_fa5f({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;
        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            AbstractTypeFlags::new_AbstractTypeFlag(__args_3),
            optional_TypeExpression_ptr::new_TypeExpression_ptr_0(__args_4),
            {
                optional_string::__Cr_ctor_string_0_string_ref_389_3ce25(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_AssertStatement_ba7d(
    __args: *mut SourcePosition,
    __args_2: AssertStatement_AssertKind,
    __args_3: *mut Expression,
    __args_4: *mut string,
) -> unique_ptr_AssertStatement {
    rt::temp!(t_2, string);
    unique_ptr_AssertStatement::new_default_delete_AssertStatement_0({
        let p_1 = rt::operator_new(size_of::<AssertStatement>()) as *mut AssertStatement;
        AssertStatement::ctor(p_1, *__args, __args_2, __args_3, {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_4);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_1f7a(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut optional_string,
    __args_4: *mut *mut Expression,
) -> unique_ptr_AssignmentExpression {
    rt::temp!(t_2, optional_string);
    unique_ptr_AssignmentExpression::new_aeff({
        let p_1 = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;
        AssignmentExpression::ctor_optional_string(
            p_1,
            *__args,
            __args_2,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_3);
                t_2.live()
            },
            *__args_4,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_7a77(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut IdentifierExpression,
) -> unique_ptr_AssignmentExpression {
    unique_ptr_AssignmentExpression::new_aeff({
        let p_1 = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;
        AssignmentExpression::ctor(p_1, *__args, __args_2, __args_3 as *mut Expression);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_4f5e(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut Expression,
) -> unique_ptr_AssumeTypeImpossibleExpression {
    unique_ptr_AssumeTypeImpossibleExpression::new_e8dd(rt::new_at(
        rt::operator_new(size_of::<AssumeTypeImpossibleExpression>()) as *mut AssumeTypeImpossibleExpression,
        AssumeTypeImpossibleExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_4406(
    __args: *mut SourcePosition,
    __args_2: *mut vector_string,
    __args_3: *mut *mut Identifier,
    __args_4: *mut vector_TypeExpression_ptr,
) -> unique_ptr_BasicTypeExpression {
    rt::temp!(t_2, vector_string);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    rt::temp!(t_4, vector_string);
    rt::temp!(t_5, vector_TypeExpression_ptr);
    unique_ptr_BasicTypeExpression::new_7d44(rt::new_at(
        rt::operator_new(size_of::<BasicTypeExpression>()) as *mut BasicTypeExpression,
        BasicTypeExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_vector_string_ref_06d32(__args_2);
                t_4.live()
            },
            *__args_3,
            {
                *t_5.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_4);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_636c(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
) -> unique_ptr_BasicTypeExpression {
    unique_ptr_BasicTypeExpression::new_7d44(rt::new_at(
        rt::operator_new(size_of::<BasicTypeExpression>()) as *mut BasicTypeExpression,
        BasicTypeExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_841e(
    __args: *mut BindingsManager_LocalLabel,
    __args_2: *const Identifier,
    __args_3: *mut LocalLabel,
) -> unique_ptr_Binding_LocalLabel {
    unique_ptr_Binding_LocalLabel::new_e70a({
        let p_1 = rt::operator_new(size_of::<Binding_LocalLabel>()) as *mut Binding_LocalLabel;
        Binding_LocalLabel::ctor_LocalLabel_Identifier_ptr(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_310f(
    __args: *mut BindingsManager_LocalValue,
    __args_2: *const Identifier,
    __args_3: *mut LocalValue,
) -> unique_ptr_Binding_LocalValue {
    unique_ptr_Binding_LocalValue::new_fdcf({
        let p_1 = rt::operator_new(size_of::<Binding_LocalValue>()) as *mut Binding_LocalValue;
        Binding_LocalValue::ctor_LocalValue_Identifier_ptr(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_3448(
    __args: *mut BindingsManager_LocalValue,
    __args_2: *mut string,
    __args_3: *mut LocalValue,
) -> unique_ptr_Binding_LocalValue {
    unique_ptr_Binding_LocalValue::new_fdcf({
        let p_1 = rt::operator_new(size_of::<Binding_LocalValue>()) as *mut Binding_LocalValue;
        Binding_LocalValue::ctor_LocalValue(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_81b9(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut vector_BitFieldDeclaration,
    __args_5: *mut optional_string,
) -> unique_ptr_BitFieldStructDeclaration {
    rt::temp!(t_3, vector_BitFieldDeclaration);
    rt::temp!(t_2, optional_string);
    unique_ptr_BitFieldStructDeclaration::new_adb3({
        let p_1 = rt::operator_new(size_of::<BitFieldStructDeclaration>()) as *mut BitFieldStructDeclaration;
        BitFieldStructDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_BitFieldDeclaration::new_vector_BitFieldDeclaration_ref(__args_4);
                t_3.live()
            },
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_5);
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_BlockStatement_5921(__args: *mut SourcePosition) -> unique_ptr_BlockStatement {
    rt::temp!(t_2, vector_Statement_ptr);
    rt::temp!(t_3, vector_Statement_ptr);
    unique_ptr_BlockStatement::new_default_delete_BlockStatement_0(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, false, {
            *t_3.p() = vector_Statement_ptr::new();
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_BlockStatement_7b77(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut vector_Statement_ptr,
) -> unique_ptr_BlockStatement {
    rt::temp!(t_2, vector_Statement_ptr);
    rt::temp!(t_3, vector_Statement_ptr);
    unique_ptr_BlockStatement::new_default_delete_BlockStatement_0(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, __args_2, {
            *t_3.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(__args_3);
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_BreakStatement_760b(__args: *mut SourcePosition) -> unique_ptr_BreakStatement {
    unique_ptr_BreakStatement::new_default_delete_BreakStatement_0(rt::new_at(
        rt::operator_new(size_of::<BreakStatement>()) as *mut BreakStatement,
        BreakStatement::new(*__args),
    ))
}

#[inline]
pub unsafe fn make_unique_CallExpression_2d9c(
    __args: *mut SourcePosition,
    __args_2: *mut IdentifierExpression,
    __args_3: *mut vector_Expression_ptr,
    __args_4: *mut vector_Identifier_ptr,
) -> unique_ptr_CallExpression {
    rt::temp!(t_2, vector_Expression_ptr);
    rt::temp!(t_3, vector_Identifier_ptr);
    rt::temp!(t_4, vector_Expression_ptr);
    rt::temp!(t_5, vector_Identifier_ptr);
    unique_ptr_CallExpression::new_default_delete_CallExpression_0(rt::new_at(
        rt::operator_new(size_of::<CallExpression>()) as *mut CallExpression,
        CallExpression::new(
            *__args,
            __args_2,
            {
                *t_4.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(__args_3);
                t_4.live()
            },
            {
                *t_5.p() = vector_Identifier_ptr::new_vector_Identifier_ptr_ref(__args_4);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_d219(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut IdentifierExpression,
    __args_4: *mut vector_Expression_ptr,
    __args_5: *mut vector_Identifier_ptr,
) -> unique_ptr_CallMethodExpression {
    rt::temp!(t_2, vector_Expression_ptr);
    rt::temp!(t_3, vector_Identifier_ptr);
    rt::temp!(t_4, vector_Expression_ptr);
    rt::temp!(t_5, vector_Identifier_ptr);
    unique_ptr_CallMethodExpression::new_49e4(rt::new_at(
        rt::operator_new(size_of::<CallMethodExpression>()) as *mut CallMethodExpression,
        CallMethodExpression::new(
            *__args,
            __args_2,
            __args_3,
            {
                *t_4.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(__args_4);
                t_4.live()
            },
            {
                *t_5.p() = vector_Identifier_ptr::new_vector_Identifier_ptr_ref(__args_5);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_ClassBody_94bb(
    __args: *mut SourcePosition,
    __args_2: *mut vector_Declaration_ptr,
    __args_3: *mut vector_ClassFieldExpression,
) -> unique_ptr_ClassBody {
    rt::temp!(t_2, vector_Declaration_ptr);
    rt::temp!(t_3, vector_ClassFieldExpression);
    rt::temp!(t_4, vector_Declaration_ptr);
    rt::temp!(t_5, vector_ClassFieldExpression);
    unique_ptr_ClassBody::new_default_delete_ClassBody_0(rt::new_at(
        rt::operator_new(size_of::<ClassBody>()) as *mut ClassBody,
        ClassBody::new(
            *__args,
            {
                *t_4.p() = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(__args_2);
                t_4.live()
            },
            {
                *t_5.p() = vector_ClassFieldExpression::new_vector_ClassFieldExpression_ref(__args_3);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_ClassDeclaration_e44f(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: ClassFlags,
    __args_4: *mut TypeExpression,
    __args_5: *mut optional_string,
    __args_6: *mut vector_Declaration_ptr,
    __args_7: *mut vector_ClassFieldExpression,
    __args_8: *mut InstanceTypeConstraints,
) -> unique_ptr_ClassDeclaration {
    rt::temp!(t_2, optional_string);
    rt::temp!(t_3, vector_Declaration_ptr);
    rt::temp!(t_4, vector_ClassFieldExpression);
    unique_ptr_ClassDeclaration::new_51b9({
        let p_1 = rt::operator_new(size_of::<ClassDeclaration>()) as *mut ClassDeclaration;
        ClassDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_5);
                t_2.live()
            },
            {
                *t_3.p() = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(__args_6);
                t_3.live()
            },
            {
                *t_4.p() = vector_ClassFieldExpression::new_vector_ClassFieldExpression_ref(__args_7);
                t_4.live()
            },
            *__args_8,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_a26a(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Expression,
    __args_4: *mut Expression,
) -> unique_ptr_ConditionalExpression {
    unique_ptr_ConditionalExpression::new_54f2(rt::new_at(
        rt::operator_new(size_of::<ConditionalExpression>()) as *mut ConditionalExpression,
        ConditionalExpression::new(*__args, __args_2, __args_3, __args_4),
    ))
}

#[inline]
pub unsafe fn make_unique_ConstDeclaration_ed5f(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut Expression,
) -> unique_ptr_ConstDeclaration {
    unique_ptr_ConstDeclaration::new_81cc(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()) as *mut ConstDeclaration,
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4),
    ))
}

#[inline]
pub unsafe fn make_unique_ConstDeclaration_0ea3(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut IntrinsicCallExpression,
) -> unique_ptr_ConstDeclaration {
    unique_ptr_ConstDeclaration::new_81cc(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()) as *mut ConstDeclaration,
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_e8c1(__args: *mut SourcePosition) -> unique_ptr_ContinueStatement {
    unique_ptr_ContinueStatement::new_476d(rt::new_at(
        rt::operator_new(size_of::<ContinueStatement>()) as *mut ContinueStatement,
        ContinueStatement::new(*__args),
    ))
}

#[inline]
pub unsafe fn make_unique_b8e4(
    __args: *mut SourcePosition,
    __args_2: *mut string,
    __args_3: *mut IncludeSelector,
) -> unique_ptr_CppIncludeDeclaration {
    rt::temp!(t_2, string);
    unique_ptr_CppIncludeDeclaration::new_fa64({
        let p_1 = rt::operator_new(size_of::<CppIncludeDeclaration>()) as *mut CppIncludeDeclaration;
        CppIncludeDeclaration::ctor(
            p_1,
            *__args,
            {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
                t_2.live()
            },
            *__args_3,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_DebugStatement_9caf(
    __args: *mut SourcePosition,
    __args_2: DebugStatement_Kind,
) -> unique_ptr_DebugStatement {
    unique_ptr_DebugStatement::new_default_delete_DebugStatement_0(rt::new_at(
        rt::operator_new(size_of::<DebugStatement>()) as *mut DebugStatement,
        DebugStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_8048(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_DereferenceExpression {
    unique_ptr_DereferenceExpression::new_bff1(rt::new_at(
        rt::operator_new(size_of::<DereferenceExpression>()) as *mut DereferenceExpression,
        DereferenceExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_f05a(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Expression,
) -> unique_ptr_ElementAccessExpression {
    unique_ptr_ElementAccessExpression::new_e341(rt::new_at(
        rt::operator_new(size_of::<ElementAccessExpression>()) as *mut ElementAccessExpression,
        ElementAccessExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_b386(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut IdentifierExpression,
) -> unique_ptr_ElementAccessExpression {
    unique_ptr_ElementAccessExpression::new_e341(rt::new_at(
        rt::operator_new(size_of::<ElementAccessExpression>()) as *mut ElementAccessExpression,
        ElementAccessExpression::new(*__args, __args_2, __args_3 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_96fe(
    __args: *mut SourcePosition,
    __args_2: *mut AssignmentExpression,
) -> unique_ptr_ExpressionStatement {
    unique_ptr_ExpressionStatement::new_5059(rt::new_at(
        rt::operator_new(size_of::<ExpressionStatement>()) as *mut ExpressionStatement,
        ExpressionStatement::new(*__args, __args_2 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_0050(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_ExpressionStatement {
    unique_ptr_ExpressionStatement::new_5059(rt::new_at(
        rt::operator_new(size_of::<ExpressionStatement>()) as *mut ExpressionStatement,
        ExpressionStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_02b6(
    __args: *mut SourcePosition,
    __args_2: *mut IdentifierExpression,
) -> unique_ptr_ExpressionStatement {
    unique_ptr_ExpressionStatement::new_5059(rt::new_at(
        rt::operator_new(size_of::<ExpressionStatement>()) as *mut ExpressionStatement,
        ExpressionStatement::new(*__args, __args_2 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_237d(
    __args: *mut SourcePosition,
    __args_2: *mut TryLabelExpression,
) -> unique_ptr_ExpressionStatement {
    unique_ptr_ExpressionStatement::new_5059(rt::new_at(
        rt::operator_new(size_of::<ExpressionStatement>()) as *mut ExpressionStatement,
        ExpressionStatement::new(*__args, __args_2 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_8bfc(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut BasicTypeExpression,
    __args_4: *mut string,
) -> unique_ptr_ExternConstDeclaration {
    rt::temp!(t_2, string);
    unique_ptr_ExternConstDeclaration::new_5302({
        let p_1 = rt::operator_new(size_of::<ExternConstDeclaration>()) as *mut ExternConstDeclaration;
        ExternConstDeclaration::ctor(p_1, *__args, __args_2, __args_3 as *mut TypeExpression, {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_4);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_e08e(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut string,
) -> unique_ptr_ExternConstDeclaration {
    rt::temp!(t_2, string);
    unique_ptr_ExternConstDeclaration::new_5302({
        let p_1 = rt::operator_new(size_of::<ExternConstDeclaration>()) as *mut ExternConstDeclaration;
        ExternConstDeclaration::ctor(p_1, *__args, __args_2, __args_3, {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_4);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_ca99(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: bool,
    __args_4: *mut Identifier,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
) -> unique_ptr_ExternalBuiltinDeclaration {
    rt::temp!(t_2, ParameterList);
    unique_ptr_ExternalBuiltinDeclaration::new_202d({
        let p_1 = rt::operator_new(size_of::<ExternalBuiltinDeclaration>()) as *mut ExternalBuiltinDeclaration;
        ExternalBuiltinDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_c946(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut string,
    __args_4: *mut *mut Identifier,
    __args_5: *mut optional_string,
    __args_6: *mut ParameterList,
    __args_7: *mut *mut TypeExpression,
    __args_8: *mut LabelAndTypesVector,
) -> unique_ptr_ExternalMacroDeclaration {
    rt::temp!(t_2, string);
    rt::temp!(t_3, optional_string);
    rt::temp!(t_4, ParameterList);
    rt::temp!(t_5, LabelAndTypesVector);
    unique_ptr_ExternalMacroDeclaration::new_7d20({
        let p_1 = rt::operator_new(size_of::<ExternalMacroDeclaration>()) as *mut ExternalMacroDeclaration;
        ExternalMacroDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_3);
                t_2.live()
            },
            *__args_4,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_3.p(), __args_5);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_4.p(), __args_6);
                t_4.live()
            },
            *__args_7,
            {
                *t_5.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(__args_8);
                t_5.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_499a(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut *mut TypeExpression,
) -> unique_ptr_ExternalRuntimeDeclaration {
    rt::temp!(t_2, ParameterList);
    unique_ptr_ExternalRuntimeDeclaration::new_fa90({
        let p_1 = rt::operator_new(size_of::<ExternalRuntimeDeclaration>()) as *mut ExternalRuntimeDeclaration;
        ExternalRuntimeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_4);
                t_2.live()
            },
            *__args_5,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_3b3b(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Identifier,
) -> unique_ptr_FieldAccessExpression {
    unique_ptr_FieldAccessExpression::new_a92b(rt::new_at(
        rt::operator_new(size_of::<FieldAccessExpression>()) as *mut FieldAccessExpression,
        FieldAccessExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_fd87(
    __args: *mut SourcePosition,
    __args_2: f64,
) -> unique_ptr_FloatingPointLiteralExpression {
    unique_ptr_FloatingPointLiteralExpression::new_f14c(rt::new_at(
        rt::operator_new(size_of::<FloatingPointLiteralExpression>()) as *mut FloatingPointLiteralExpression,
        FloatingPointLiteralExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_ForLoopStatement_4921(
    __args: *mut SourcePosition,
    __args_2: optional_Statement_ptr,
    __args_3: optional_Expression_ptr,
    __args_4: optional_Statement_ptr,
    __args_5: *mut Statement,
) -> unique_ptr_ForLoopStatement {
    unique_ptr_ForLoopStatement::new_67d6({
        let p_1 = rt::operator_new(size_of::<ForLoopStatement>()) as *mut ForLoopStatement;
        ForLoopStatement::ctor(p_1, *__args, __args_2, __args_3, __args_4, __args_5);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_bfbe(
    __args: *mut SourcePosition,
    __args_2: *mut vector_TypeExpression_ptr,
    __args_3: *mut *mut TypeExpression,
) -> unique_ptr_FunctionTypeExpression {
    rt::temp!(t_2, vector_TypeExpression_ptr);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    unique_ptr_FunctionTypeExpression::new_1767(rt::new_at(
        rt::operator_new(size_of::<FunctionTypeExpression>()) as *mut FunctionTypeExpression,
        FunctionTypeExpression::new(
            *__args,
            {
                *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_2);
                t_3.live()
            },
            *__args_3,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_4137(
    __args: *mut SourcePosition,
    __args_2: *mut GenericParameters,
    __args_3: *mut *mut CallableDeclaration,
) -> unique_ptr_GenericCallableDeclaration {
    rt::temp!(t_2, GenericParameters);
    rt::temp!(t_3, GenericParameters);
    unique_ptr_GenericCallableDeclaration::new_cfe7(rt::new_at(
        rt::operator_new(size_of::<GenericCallableDeclaration>()) as *mut GenericCallableDeclaration,
        GenericCallableDeclaration::new(
            *__args,
            {
                *t_3.p() = GenericParameters::new_GenericParameters_ref(__args_2);
                t_3.live()
            },
            *__args_3,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_7aac(
    __args: *mut SourcePosition,
    __args_2: *mut GenericParameters,
    __args_3: *mut *mut TypeDeclaration,
) -> unique_ptr_GenericTypeDeclaration {
    rt::temp!(t_2, GenericParameters);
    rt::temp!(t_3, GenericParameters);
    unique_ptr_GenericTypeDeclaration::new_7cbd(rt::new_at(
        rt::operator_new(size_of::<GenericTypeDeclaration>()) as *mut GenericTypeDeclaration,
        GenericTypeDeclaration::new(
            *__args,
            {
                *t_3.p() = GenericParameters::new_GenericParameters_ref(__args_2);
                t_3.live()
            },
            *__args_3,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_GlobalContext_GlobalContext_0(__args: *mut GlobalContext) -> unique_ptr_GlobalContext {
    unique_ptr_GlobalContext::new_default_delete_GlobalContext_0_GlobalContext_ptr({
        let p_1 = rt::operator_new(size_of::<GlobalContext>()) as *mut GlobalContext;
        GlobalContext::ctor_GlobalContext_ref(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_GotoStatement_a93b(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut vector_Expression_ptr,
) -> unique_ptr_GotoStatement {
    unique_ptr_GotoStatement::new_default_delete_GotoStatement_0({
        let p_1 = rt::operator_new(size_of::<GotoStatement>()) as *mut GotoStatement;
        GotoStatement::ctor(p_1, *__args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Identifier_c12c(__args: *mut SourcePosition, __args_2: *const i8) -> unique_ptr_Identifier {
    rt::temp!(t_2, string);
    unique_ptr_Identifier::new_default_delete_Identifier_0({
        let p_1 = rt::operator_new(size_of::<Identifier>()) as *mut Identifier;
        Identifier::ctor(p_1, *__args, {
            string::ctor_0(t_2.p(), __args_2, rt::zeroed!(allocator_i8));
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Identifier_8a2e(__args: *mut SourcePosition, __args_2: *mut string) -> unique_ptr_Identifier {
    rt::temp!(t_2, string);
    unique_ptr_Identifier::new_default_delete_Identifier_0({
        let p_1 = rt::operator_new(size_of::<Identifier>()) as *mut Identifier;
        Identifier::ctor(p_1, *__args, {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_fbaf(
    __args: *mut SourcePosition,
    __args_2: *mut vector_string,
    __args_3: *mut *mut Identifier,
) -> unique_ptr_IdentifierExpression {
    rt::temp!(t_2, vector_string);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    rt::temp!(t_4, vector_string);
    rt::temp!(t_5, vector_TypeExpression_ptr);
    unique_ptr_IdentifierExpression::new_0617(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_vector_string_ref_06d32(__args_2);
                t_4.live()
            },
            *__args_3,
            {
                *t_5.p() = vector_TypeExpression_ptr::new();
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_d0dd(
    __args: *mut SourcePosition,
    __args_2: *mut vector_string,
    __args_3: *mut *mut Identifier,
    __args_4: *mut vector_TypeExpression_ptr,
) -> unique_ptr_IdentifierExpression {
    rt::temp!(t_2, vector_string);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    rt::temp!(t_4, vector_string);
    rt::temp!(t_5, vector_TypeExpression_ptr);
    unique_ptr_IdentifierExpression::new_0617(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_vector_string_ref_06d32(__args_2);
                t_4.live()
            },
            *__args_3,
            {
                *t_5.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_4);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_119a(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
) -> unique_ptr_IdentifierExpression {
    rt::temp!(t_2, vector_TypeExpression_ptr);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    unique_ptr_IdentifierExpression::new_0617(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new(*__args, __args_2, {
            *t_3.p() = vector_TypeExpression_ptr::new();
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_c50c(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut vector_TypeExpression_ptr,
) -> unique_ptr_IdentifierExpression {
    rt::temp!(t_2, vector_TypeExpression_ptr);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    unique_ptr_IdentifierExpression::new_0617(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new(*__args, __args_2, {
            *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_3);
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_IfStatement_3c5a(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Expression,
    __args_4: *mut Statement,
    __args_5: optional_Statement_ptr,
) -> unique_ptr_IfStatement {
    unique_ptr_IfStatement::new_default_delete_IfStatement_0(rt::new_at(
        rt::operator_new(size_of::<IfStatement>()) as *mut IfStatement,
        IfStatement::new(*__args, __args_2, __args_3, __args_4, __args_5),
    ))
}

#[inline]
pub unsafe fn make_unique_bcd5(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: IncrementDecrementOperator,
    __args_4: bool,
) -> unique_ptr_IncrementDecrementExpression {
    unique_ptr_IncrementDecrementExpression::new_b976(rt::new_at(
        rt::operator_new(size_of::<IncrementDecrementExpression>()) as *mut IncrementDecrementExpression,
        IncrementDecrementExpression::new(*__args, __args_2, __args_3, __args_4),
    ))
}

#[inline]
pub unsafe fn make_unique_6ede(
    __args: *mut SourcePosition,
    __args_2: IntegerLiteral,
) -> unique_ptr_IntegerLiteralExpression {
    unique_ptr_IntegerLiteralExpression::new_d187(rt::new_at(
        rt::operator_new(size_of::<IntegerLiteralExpression>()) as *mut IntegerLiteralExpression,
        IntegerLiteralExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_323f(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut vector_TypeExpression_ptr,
    __args_4: *mut vector_Expression_ptr,
) -> unique_ptr_IntrinsicCallExpression {
    rt::temp!(t_2, vector_TypeExpression_ptr);
    rt::temp!(t_3, vector_Expression_ptr);
    rt::temp!(t_4, vector_TypeExpression_ptr);
    rt::temp!(t_5, vector_Expression_ptr);
    unique_ptr_IntrinsicCallExpression::new_4da8(rt::new_at(
        rt::operator_new(size_of::<IntrinsicCallExpression>()) as *mut IntrinsicCallExpression,
        IntrinsicCallExpression::new(
            *__args,
            __args_2,
            {
                *t_4.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_3);
                t_4.live()
            },
            {
                *t_5.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(__args_4);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_c2da(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut ParameterList,
    __args_4: *mut *mut TypeExpression,
) -> unique_ptr_IntrinsicDeclaration {
    rt::temp!(t_2, ParameterList);
    unique_ptr_IntrinsicDeclaration::new_2dd8({
        let p_1 = rt::operator_new(size_of::<IntrinsicDeclaration>()) as *mut IntrinsicDeclaration;
        IntrinsicDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_3);
                t_2.live()
            },
            *__args_4,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_81b4(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Expression,
) -> unique_ptr_LogicalAndExpression {
    unique_ptr_LogicalAndExpression::new_d79e(rt::new_at(
        rt::operator_new(size_of::<LogicalAndExpression>()) as *mut LogicalAndExpression,
        LogicalAndExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_ecfe(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Expression,
) -> unique_ptr_LogicalOrExpression {
    unique_ptr_LogicalOrExpression::new_0a10(rt::new_at(
        rt::operator_new(size_of::<LogicalOrExpression>()) as *mut LogicalOrExpression,
        LogicalOrExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_Namespace_i8_ptr_ref_0(__args: *const i8) -> unique_ptr_Namespace {
    rt::temp!(t_2, string);
    unique_ptr_Namespace::new_default_delete_Namespace_0({
        let p_1 = rt::operator_new(size_of::<Namespace>()) as *mut Namespace;
        Namespace::ctor(p_1, {
            string::ctor_0(t_2.p(), __args, rt::zeroed!(allocator_i8));
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Namespace_string_ref_0(__args: *const string) -> unique_ptr_Namespace {
    unique_ptr_Namespace::new_default_delete_Namespace_0({
        let p_1 = rt::operator_new(size_of::<Namespace>()) as *mut Namespace;
        Namespace::ctor(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_40a9(
    __args: *mut SourcePosition,
    __args_2: *mut string,
    __args_3: *mut vector_Declaration_ptr,
) -> unique_ptr_NamespaceDeclaration {
    rt::temp!(t_2, string);
    rt::temp!(t_3, vector_Declaration_ptr);
    unique_ptr_NamespaceDeclaration::new_b1b0({
        let p_1 = rt::operator_new(size_of::<NamespaceDeclaration>()) as *mut NamespaceDeclaration;
        NamespaceDeclaration::ctor(
            p_1,
            *__args,
            {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
                t_2.live()
            },
            {
                *t_3.p() = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(__args_3);
                t_3.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_NewExpression_f784(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut vector_NameAndExpression,
    __args_4: *mut bool,
) -> unique_ptr_NewExpression {
    rt::temp!(t_2, vector_NameAndExpression);
    rt::temp!(t_3, vector_NameAndExpression);
    unique_ptr_NewExpression::new_default_delete_NewExpression_0(rt::new_at(
        rt::operator_new(size_of::<NewExpression>()) as *mut NewExpression,
        NewExpression::new(
            *__args,
            __args_2,
            {
                *t_3.p() = vector_NameAndExpression::new_vector_NameAndExpression_ref(__args_3);
                t_3.live()
            },
            *__args_4,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_3550(
    __args: *mut SourcePosition,
    __args_2: *const Type,
) -> unique_ptr_PrecomputedTypeExpression {
    unique_ptr_PrecomputedTypeExpression::new_bd06(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_34d7(
    __args: *mut SourcePosition,
    __args_2: *mut ClassType,
) -> unique_ptr_PrecomputedTypeExpression {
    unique_ptr_PrecomputedTypeExpression::new_bd06(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2 as *const Type),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_fa73(
    __args: *mut SourcePosition,
    __args_2: optional_Expression_ptr,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_default_delete_ReturnStatement_0(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_8769(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_default_delete_ReturnStatement_0(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional_Expression_ptr::new_Expression_ptr_0(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_a467(
    __args: *mut SourcePosition,
    __args_2: *mut IntrinsicCallExpression,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_default_delete_ReturnStatement_0(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, optional_Expression_ptr::new_IntrinsicCallExpression_ptr_0(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_Rule_Rule_ref_0(__args: *const Rule) -> unique_ptr_Rule {
    unique_ptr_Rule::new_default_delete_Rule_0({
        let p_1 = rt::operator_new(size_of::<Rule>()) as *mut Rule;
        Rule::ctor(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_83e4(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut vector_TypeExpression_ptr,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut *mut ReturnStatement,
) -> unique_ptr_SpecializationDeclaration {
    rt::temp!(t_3, vector_TypeExpression_ptr);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_SpecializationDeclaration::new_14e7({
        let p_1 = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;
        SpecializationDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_4);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(__args_7);
                t_4.live()
            },
            *__args_8 as *mut Statement,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_2731(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut vector_TypeExpression_ptr,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut *mut Statement,
) -> unique_ptr_SpecializationDeclaration {
    rt::temp!(t_3, vector_TypeExpression_ptr);
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_SpecializationDeclaration::new_14e7({
        let p_1 = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;
        SpecializationDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args_4);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(__args_7);
                t_4.live()
            },
            *__args_8,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_SpreadExpression_d48f(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_SpreadExpression {
    unique_ptr_SpreadExpression::new_636f(rt::new_at(
        rt::operator_new(size_of::<SpreadExpression>()) as *mut SpreadExpression,
        SpreadExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_061d(
    __args: *mut SourcePosition,
    __args_2: *mut BlockStatement,
) -> unique_ptr_StatementExpression {
    unique_ptr_StatementExpression::new_df3a(rt::new_at(
        rt::operator_new(size_of::<StatementExpression>()) as *mut StatementExpression,
        StatementExpression::new(*__args, __args_2 as *mut Statement),
    ))
}

#[inline]
pub unsafe fn make_unique_67cb(
    __args: *mut SourcePosition,
    __args_2: *mut Statement,
) -> unique_ptr_StatementExpression {
    unique_ptr_StatementExpression::new_df3a(rt::new_at(
        rt::operator_new(size_of::<StatementExpression>()) as *mut StatementExpression,
        StatementExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_43bf(
    __args: *mut SourcePosition,
    __args_2: *mut string,
) -> unique_ptr_StringLiteralExpression {
    rt::temp!(t_2, string);
    unique_ptr_StringLiteralExpression::new_0b8b({
        let p_1 = rt::operator_new(size_of::<StringLiteralExpression>()) as *mut StringLiteralExpression;
        StringLiteralExpression::ctor(p_1, *__args, {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_3620(
    __args: *mut SourcePosition,
    __args_2: StructFlags,
    __args_3: *mut Identifier,
    __args_4: *mut vector_Declaration_ptr,
    __args_5: *mut vector_StructFieldExpression,
) -> unique_ptr_StructDeclaration {
    rt::temp!(t_2, vector_Declaration_ptr);
    rt::temp!(t_3, vector_StructFieldExpression);
    rt::temp!(t_4, vector_Declaration_ptr);
    rt::temp!(t_5, vector_StructFieldExpression);
    unique_ptr_StructDeclaration::new_34f2(rt::new_at(
        rt::operator_new(size_of::<StructDeclaration>()) as *mut StructDeclaration,
        StructDeclaration::new(
            *__args,
            __args_2,
            __args_3,
            {
                *t_4.p() = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(__args_4);
                t_4.live()
            },
            {
                *t_5.p() = vector_StructFieldExpression::new_vector_StructFieldExpression_ref(__args_5);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_StructExpression_d459(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut vector_NameAndExpression,
) -> unique_ptr_StructExpression {
    rt::temp!(t_2, vector_NameAndExpression);
    rt::temp!(t_3, vector_NameAndExpression);
    unique_ptr_StructExpression::new_9c38(rt::new_at(
        rt::operator_new(size_of::<StructExpression>()) as *mut StructExpression,
        StructExpression::new(*__args, __args_2, {
            *t_3.p() = vector_NameAndExpression::new_vector_NameAndExpression_ref(__args_3);
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_Symbol_a787(__args: initializer_list_Rule) -> unique_ptr_Symbol {
    unique_ptr_Symbol::new_default_delete_Symbol_0({
        let p_1 = rt::operator_new(size_of::<Symbol>()) as *mut Symbol;
        Symbol::ctor(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_719e(
    __args: *mut SourcePosition,
    __args_2: *mut CallExpression,
) -> unique_ptr_TailCallStatement {
    unique_ptr_TailCallStatement::new_ab77(rt::new_at(
        rt::operator_new(size_of::<TailCallStatement>()) as *mut TailCallStatement,
        TailCallStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_6104(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: bool,
    __args_4: *mut Identifier,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut bool,
    __args_8: *mut bool,
    __args_9: *mut optional_string,
    __args_10: *mut optional_Statement_ptr,
) -> unique_ptr_TorqueBuiltinDeclaration {
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, optional_string);
    unique_ptr_TorqueBuiltinDeclaration::new_9f00({
        let p_1 = rt::operator_new(size_of::<TorqueBuiltinDeclaration>()) as *mut TorqueBuiltinDeclaration;
        TorqueBuiltinDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            *__args_7,
            *__args_8,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_3.p(), __args_9);
                t_3.live()
            },
            *__args_10,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_e5e0(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut optional_string,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut optional_Statement_ptr,
) -> unique_ptr_TorqueMacroDeclaration {
    rt::temp!(t_2, optional_string);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_TorqueMacroDeclaration::new_08b0({
        let p_1 = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;
        TorqueMacroDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_4);
                t_2.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_3.p(), __args_5);
                t_3.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(__args_7);
                t_4.live()
            },
            *__args_8,
            *__args_9,
            *__args_10,
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_fa8e(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut optional_string,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut *mut Statement,
) -> unique_ptr_TorqueMacroDeclaration {
    rt::temp!(t_2, optional_string);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_TorqueMacroDeclaration::new_08b0({
        let p_1 = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;
        TorqueMacroDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                optional_string::__Cr_ctor_optional_string_ref_aba3b(t_2.p(), __args_4);
                t_2.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_3.p(), __args_5);
                t_3.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(__args_7);
                t_4.live()
            },
            *__args_8,
            *__args_9,
            optional_Statement_ptr::new_Statement_ptr_0(*__args_10),
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_TryHandler_f706(
    __args: *mut SourcePosition,
    __args_2: TryHandler_HandlerKind,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut BlockStatement,
) -> unique_ptr_TryHandler {
    unique_ptr_TryHandler::new_default_delete_TryHandler_0({
        let p_1 = rt::operator_new(size_of::<TryHandler>()) as *mut TryHandler;
        TryHandler::ctor(p_1, *__args, __args_2, __args_3, __args_4, __args_5 as *mut Statement);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_TryHandler_6250(
    __args: *mut SourcePosition,
    __args_2: TryHandler_HandlerKind,
    __args_3: *mut Identifier,
    __args_4: *mut ParameterList,
    __args_5: *mut Statement,
) -> unique_ptr_TryHandler {
    unique_ptr_TryHandler::new_default_delete_TryHandler_0({
        let p_1 = rt::operator_new(size_of::<TryHandler>()) as *mut TryHandler;
        TryHandler::ctor(p_1, *__args, __args_2, __args_3, __args_4, __args_5);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_e74e(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut TryHandler,
) -> unique_ptr_TryLabelExpression {
    unique_ptr_TryLabelExpression::new_4d6f(rt::new_at(
        rt::operator_new(size_of::<TryLabelExpression>()) as *mut TryLabelExpression,
        TryLabelExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_13c8(
    __args: *mut SourcePosition,
    __args_2: *mut StatementExpression,
    __args_3: *mut TryHandler,
) -> unique_ptr_TryLabelExpression {
    unique_ptr_TryLabelExpression::new_4d6f(rt::new_at(
        rt::operator_new(size_of::<TryLabelExpression>()) as *mut TryLabelExpression,
        TryLabelExpression::new(*__args, __args_2 as *mut Expression, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_b9a7(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
) -> unique_ptr_TypeAliasDeclaration {
    unique_ptr_TypeAliasDeclaration::new_aeaa(rt::new_at(
        rt::operator_new(size_of::<TypeAliasDeclaration>()) as *mut TypeAliasDeclaration,
        TypeAliasDeclaration::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_TypeOracle_TypeOracle_0(__args: *mut TypeOracle) -> unique_ptr_TypeOracle {
    unique_ptr_TypeOracle::new_default_delete_TypeOracle_0_TypeOracle_ptr({
        let p_1 = rt::operator_new(size_of::<TypeOracle>()) as *mut TypeOracle;
        TypeOracle::ctor_TypeOracle_ref(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_a74c(
    __args: *mut SourcePosition,
    __args_2: *mut BasicTypeExpression,
    __args_3: *mut BasicTypeExpression,
) -> unique_ptr_UnionTypeExpression {
    unique_ptr_UnionTypeExpression::new_2125(rt::new_at(
        rt::operator_new(size_of::<UnionTypeExpression>()) as *mut UnionTypeExpression,
        UnionTypeExpression::new(*__args, __args_2 as *mut TypeExpression, __args_3 as *mut TypeExpression),
    ))
}

#[inline]
pub unsafe fn make_unique_1a6a(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut BasicTypeExpression,
) -> unique_ptr_UnionTypeExpression {
    unique_ptr_UnionTypeExpression::new_2125(rt::new_at(
        rt::operator_new(size_of::<UnionTypeExpression>()) as *mut UnionTypeExpression,
        UnionTypeExpression::new(*__args, __args_2, __args_3 as *mut TypeExpression),
    ))
}

#[inline]
pub unsafe fn make_unique_7d7f(
    __args: *mut SourcePosition,
    __args_2: *mut TypeExpression,
    __args_3: *mut TypeExpression,
) -> unique_ptr_UnionTypeExpression {
    unique_ptr_UnionTypeExpression::new_2125(rt::new_at(
        rt::operator_new(size_of::<UnionTypeExpression>()) as *mut UnionTypeExpression,
        UnionTypeExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_27db(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: nullopt_t,
    __args_5: *mut Expression,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_a220(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional_TypeExpression_ptr::new_nullopt_t(__args_4),
            optional_Expression_ptr::new_Expression_ptr_0(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_b55f(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: optional_TypeExpression_ptr,
    __args_5: optional_Expression_ptr,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_a220(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(*__args, __args_2, __args_3, __args_4, __args_5),
    ))
}

#[inline]
pub unsafe fn make_unique_8871(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: optional_TypeExpression_ptr,
    __args_5: *mut Expression,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_a220(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            optional_Expression_ptr::new_Expression_ptr_0(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_16bf(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: *mut TypeExpression,
    __args_5: *mut Expression,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_a220(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            optional_TypeExpression_ptr::new_TypeExpression_ptr_0(__args_4),
            optional_Expression_ptr::new_Expression_ptr_0(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_WhileStatement_5cdd(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Statement,
) -> unique_ptr_WhileStatement {
    unique_ptr_WhileStatement::new_default_delete_WhileStatement_0(rt::new_at(
        rt::operator_new(size_of::<WhileStatement>()) as *mut WhileStatement,
        WhileStatement::new(*__args, __args_2, __args_3),
    ))
}
