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

use crate::lib::__hash_table::{__hash_node, __hash_node_d4ca, __hash_node_destructor};
use crate::lib::__memory::allocator::{
    allocator, allocator_3a15, allocator_574c, allocator_9202, allocator_9929,
    allocator___hash_node_UnionType_void_ptr, allocator___tree_node_CppInclude_void_ptr,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_1e5d_31e5d, __Cr_unique_ptr_1e64_b1e64, __Cr_unique_ptr_2209_42209,
    __Cr_unique_ptr_2d5b_e2d5b, __Cr_unique_ptr_3252_73252, __Cr_unique_ptr_5f73_65f73, __Cr_unique_ptr_6821_16821,
    __Cr_unique_ptr_7e8e_37e8e, __Cr_unique_ptr_8dbc_18dbc, __Cr_unique_ptr_8f75_a8f75, __Cr_unique_ptr_978a_9978a,
    __Cr_unique_ptr_a1da_1a1da, __Cr_unique_ptr_a298_1a298, __Cr_unique_ptr_a451_2a451, __Cr_unique_ptr_b264_cb264,
    __Cr_unique_ptr_c8ee_3c8ee, __Cr_unique_ptr_cd7f_7cd7f, __Cr_unique_ptr_cf93_9cf93, unique_ptr_0b15,
    unique_ptr_0f00, unique_ptr_0fca, unique_ptr_19e2, unique_ptr_2438, unique_ptr_2608, unique_ptr_297a,
    unique_ptr_2e4f, unique_ptr_2ec0, unique_ptr_3e87, unique_ptr_3f40, unique_ptr_40bb, unique_ptr_43c3,
    unique_ptr_479e, unique_ptr_48ba, unique_ptr_4f2c, unique_ptr_5400, unique_ptr_5458, unique_ptr_5aab,
    unique_ptr_676c, unique_ptr_6a27, unique_ptr_6d15, unique_ptr_6d76, unique_ptr_6e55, unique_ptr_85cb,
    unique_ptr_88b4, unique_ptr_8d79, unique_ptr_91e8, unique_ptr_94b1, unique_ptr_959c, unique_ptr_985e,
    unique_ptr_AbstractType, unique_ptr_AbstractTypeDeclaration, unique_ptr_AggregateType, unique_ptr_AssertStatement,
    unique_ptr_AssignmentExpression, unique_ptr_AssumeTypeImpossibleExpression, unique_ptr_AstNode,
    unique_ptr_BasicTypeExpression, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructDeclaration, unique_ptr_BitFieldStructType, unique_ptr_BlockStatement,
    unique_ptr_Block_ptr_ptr_a2cc, unique_ptr_BreakStatement, unique_ptr_Builtin, unique_ptr_CallExpression,
    unique_ptr_CallMethodExpression, unique_ptr_ClassBody, unique_ptr_ClassDeclaration, unique_ptr_ClassType,
    unique_ptr_ConditionalExpression, unique_ptr_ConstDeclaration, unique_ptr_ContinueStatement,
    unique_ptr_CppIncludeDeclaration, unique_ptr_DebugStatement, unique_ptr_Declarable,
    unique_ptr_DereferenceExpression, unique_ptr_ElementAccessExpression, unique_ptr_ExpressionStatement,
    unique_ptr_ExternConstDeclaration, unique_ptr_ExternConstant, unique_ptr_ExternMacro,
    unique_ptr_ExternalBuiltinDeclaration, unique_ptr_ExternalMacroDeclaration, unique_ptr_ExternalRuntimeDeclaration,
    unique_ptr_FieldAccessExpression, unique_ptr_FloatingPointLiteralExpression, unique_ptr_ForLoopStatement,
    unique_ptr_FunctionTypeExpression, unique_ptr_GenericCallable, unique_ptr_GenericCallableDeclaration,
    unique_ptr_GenericType, unique_ptr_GenericTypeDeclaration, unique_ptr_GlobalContext, unique_ptr_GotoStatement,
    unique_ptr_Identifier, unique_ptr_IdentifierExpression, unique_ptr_IfStatement,
    unique_ptr_IncrementDecrementExpression, unique_ptr_InstanceTypeTree, unique_ptr_InstructionBase,
    unique_ptr_IntegerLiteralExpression, unique_ptr_Intrinsic, unique_ptr_IntrinsicCallExpression,
    unique_ptr_IntrinsicDeclaration, unique_ptr_JsonArray, unique_ptr_JsonObject, unique_ptr_LogicalAndExpression,
    unique_ptr_LogicalOrExpression, unique_ptr_Method, unique_ptr_Namespace, unique_ptr_NamespaceConstant,
    unique_ptr_NamespaceDeclaration, unique_ptr_NewExpression, unique_ptr_ParseResultHolderBase,
    unique_ptr_PrecomputedTypeExpression, unique_ptr_ReturnStatement, unique_ptr_Rule, unique_ptr_RuntimeFunction,
    unique_ptr_SpecializationDeclaration, unique_ptr_SpreadExpression, unique_ptr_StatementExpression,
    unique_ptr_StringLiteralExpression, unique_ptr_StructDeclaration, unique_ptr_StructExpression,
    unique_ptr_StructType, unique_ptr_Symbol, unique_ptr_TailCallStatement, unique_ptr_TopType,
    unique_ptr_TorqueBuiltinDeclaration, unique_ptr_TorqueMacro, unique_ptr_TorqueMacroDeclaration,
    unique_ptr_TryHandler, unique_ptr_TryLabelExpression, unique_ptr_Type, unique_ptr_TypeAlias,
    unique_ptr_TypeAliasDeclaration, unique_ptr_TypeOracle, unique_ptr_UnionTypeExpression,
    unique_ptr_VarDeclarationStatement, unique_ptr_WhileStatement, unique_ptr_a39c, unique_ptr_a644, unique_ptr_addd,
    unique_ptr_b209, unique_ptr_b2ad, unique_ptr_b64e, unique_ptr_b6ac, unique_ptr_bf15, unique_ptr_c752,
    unique_ptr_c88e, unique_ptr_cc69, unique_ptr_ccda, unique_ptr_d3c8, unique_ptr_d980, unique_ptr_dba7,
    unique_ptr_e2be, unique_ptr_e913, unique_ptr_eec5, unique_ptr_f4d1, unique_ptr_f517, unique_ptr_fa59,
    unique_ptr_ff13,
};
use crate::lib::__memory::unique_temporary_buffer::__temporary_buffer_deleter;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_const_Type_ptr_5ef6___tree_deleter, __tree_node_0a9b, __tree_node_327a,
    __tree_node_a8af, __tree_node_c194, __tree_node_c7d7, __tree_node_d861, __tree_node_destructor, __tree_node_e12c,
    __tree_node_ebfa,
};
use crate::lib::__utility::pair::{pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_ab2a};
use crate::lib::__vector::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, __Cr_vector_Expression_ptr_8aae8,
    __Cr_vector_Identifier_ptr_91199, __Cr_vector_Statement_ptr_8e4f4, vector_BitFieldDeclaration,
    vector_ClassFieldExpression, vector_Declaration_ptr, vector_NameAndExpression, vector_StructFieldExpression,
    vector_TypeExpression_ptr, vector_string,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::JsonObject;
use crate::lib::string::string;
use crate::opaque::{__value_type_SourceId_e699, __value_type_fn_Symbol, __value_type_string_5731};
use crate::src::base::flags::Flags;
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
use crate::src::torque::constants::AbstractTypeFlag;
use crate::src::torque::declarable::{
    Builtin, Builtin_vtable, Declarable, Declarable_vtable, ExternConstant, ExternConstant_vtable, ExternMacro,
    ExternMacro_vtable, GenericCallable, GenericCallable_vtable, GenericType, GenericType_vtable, Intrinsic,
    Intrinsic_vtable, Method, Method_vtable, Namespace, NamespaceConstant, NamespaceConstant_vtable, Namespace_vtable,
    RuntimeFunction, RuntimeFunction_vtable, TorqueMacro, TorqueMacro_vtable, TypeAlias, TypeAlias_vtable,
};
use crate::src::torque::earley_parser::{ParseResultHolderBase, ParseResultHolderBase_vtable, Rule, Symbol};
use crate::src::torque::global_context::{CppInclude, GlobalContext};
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocalValue};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{InstructionBase, InstructionBase_vtable};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AbstractType, AbstractType_vtable, AggregateType, AggregateType_vtable, BitFieldStructType,
    BitFieldStructType_vtable, BuiltinPointerType, ClassType, ClassType_vtable, StructType, StructType_vtable, TopType,
    TopType_vtable, Type, Type_vtable, UnionType,
};

impl __Cr_default_delete_b7b17<JsonObject> {
    #[inline]
    pub unsafe fn call_JsonObject_ptr(self, __ptr: *mut JsonObject) {
        if !__ptr.is_null() {
            JsonObject::__Cr_dtor_86b70(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<JsonArray> {
    #[inline]
    pub unsafe fn call_JsonArray_ptr(self, __ptr: *mut JsonArray) {
        if !__ptr.is_null() {
            JsonArray::__Cr_dtor_35e10(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<InstanceTypeTree> {
    #[inline]
    pub unsafe fn call_InstanceTypeTree_ptr(self, __ptr: *mut InstanceTypeTree) {
        if !__ptr.is_null() {
            InstanceTypeTree::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<AbstractType> {
    #[inline]
    pub unsafe fn call_AbstractType_ptr(self, __ptr: *mut AbstractType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AbstractTypeDeclaration> {
    #[inline]
    pub unsafe fn call_AbstractTypeDeclaration_ptr(self, __ptr: *mut AbstractTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AbstractTypeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AggregateType> {
    #[inline]
    pub unsafe fn call_AggregateType_ptr(self, __ptr: *mut AggregateType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AggregateType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AssertStatement> {
    #[inline]
    pub unsafe fn call_AssertStatement_ptr(self, __ptr: *mut AssertStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssertStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AssignmentExpression> {
    #[inline]
    pub unsafe fn call_AssignmentExpression_ptr(self, __ptr: *mut AssignmentExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssignmentExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AssumeTypeImpossibleExpression> {
    #[inline]
    pub unsafe fn call_AssumeTypeImpossibleExpression_ptr(self, __ptr: *mut AssumeTypeImpossibleExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AssumeTypeImpossibleExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<AstNode> {
    #[inline]
    pub unsafe fn call_AstNode_ptr(self, __ptr: *mut AstNode) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const AstNode_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BasicTypeExpression> {
    #[inline]
    pub unsafe fn call_BasicTypeExpression_ptr(self, __ptr: *mut BasicTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BasicTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Binding<LocalLabel>> {
    #[inline]
    pub unsafe fn call_Binding_LocalLabel_ptr(self, __ptr: *mut Binding<LocalLabel>) {
        if !__ptr.is_null() {
            Binding::<LocalLabel>::torque_dtor_930c6(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<Binding<LocalValue>> {
    #[inline]
    pub unsafe fn call_Binding_LocalValue_ptr(self, __ptr: *mut Binding<LocalValue>) {
        if !__ptr.is_null() {
            Binding::<LocalValue>::torque_dtor_0bcee(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<BitFieldStructDeclaration> {
    #[inline]
    pub unsafe fn call_BitFieldStructDeclaration_ptr(self, __ptr: *mut BitFieldStructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BitFieldStructType> {
    #[inline]
    pub unsafe fn call_BitFieldStructType_ptr(self, __ptr: *mut BitFieldStructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BitFieldStructType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BlockStatement> {
    #[inline]
    pub unsafe fn call_BlockStatement_ptr(self, __ptr: *mut BlockStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BlockStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<BreakStatement> {
    #[inline]
    pub unsafe fn call_BreakStatement_ptr(self, __ptr: *mut BreakStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const BreakStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Builtin> {
    #[inline]
    pub unsafe fn call_Builtin_ptr(self, __ptr: *mut Builtin) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Builtin_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CallExpression> {
    #[inline]
    pub unsafe fn call_CallExpression_ptr(self, __ptr: *mut CallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CallMethodExpression> {
    #[inline]
    pub unsafe fn call_CallMethodExpression_ptr(self, __ptr: *mut CallMethodExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CallMethodExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ClassBody> {
    #[inline]
    pub unsafe fn call_ClassBody_ptr(self, __ptr: *mut ClassBody) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassBody_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ClassDeclaration> {
    #[inline]
    pub unsafe fn call_ClassDeclaration_ptr(self, __ptr: *mut ClassDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ClassType> {
    #[inline]
    pub unsafe fn call_ClassType_ptr(self, __ptr: *mut ClassType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ClassType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConditionalExpression> {
    #[inline]
    pub unsafe fn call_ConditionalExpression_ptr(self, __ptr: *mut ConditionalExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConditionalExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ConstDeclaration> {
    #[inline]
    pub unsafe fn call_ConstDeclaration_ptr(self, __ptr: *mut ConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ConstDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ContinueStatement> {
    #[inline]
    pub unsafe fn call_ContinueStatement_ptr(self, __ptr: *mut ContinueStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ContinueStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<CppIncludeDeclaration> {
    #[inline]
    pub unsafe fn call_CppIncludeDeclaration_ptr(self, __ptr: *mut CppIncludeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const CppIncludeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DebugStatement> {
    #[inline]
    pub unsafe fn call_DebugStatement_ptr(self, __ptr: *mut DebugStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DebugStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Declarable> {
    #[inline]
    pub unsafe fn call_Declarable_ptr(self, __ptr: *mut Declarable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Declarable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<DereferenceExpression> {
    #[inline]
    pub unsafe fn call_DereferenceExpression_ptr(self, __ptr: *mut DereferenceExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const DereferenceExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ElementAccessExpression> {
    #[inline]
    pub unsafe fn call_ElementAccessExpression_ptr(self, __ptr: *mut ElementAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ElementAccessExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExpressionStatement> {
    #[inline]
    pub unsafe fn call_ExpressionStatement_ptr(self, __ptr: *mut ExpressionStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExpressionStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternConstDeclaration> {
    #[inline]
    pub unsafe fn call_ExternConstDeclaration_ptr(self, __ptr: *mut ExternConstDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternConstant> {
    #[inline]
    pub unsafe fn call_ExternConstant_ptr(self, __ptr: *mut ExternConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternConstant_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternMacro> {
    #[inline]
    pub unsafe fn call_ExternMacro_ptr(self, __ptr: *mut ExternMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternMacro_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternalBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call_ExternalBuiltinDeclaration_ptr(self, __ptr: *mut ExternalBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalBuiltinDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternalMacroDeclaration> {
    #[inline]
    pub unsafe fn call_ExternalMacroDeclaration_ptr(self, __ptr: *mut ExternalMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalMacroDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ExternalRuntimeDeclaration> {
    #[inline]
    pub unsafe fn call_ExternalRuntimeDeclaration_ptr(self, __ptr: *mut ExternalRuntimeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ExternalRuntimeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FieldAccessExpression> {
    #[inline]
    pub unsafe fn call_FieldAccessExpression_ptr(self, __ptr: *mut FieldAccessExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FieldAccessExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FloatingPointLiteralExpression> {
    #[inline]
    pub unsafe fn call_FloatingPointLiteralExpression_ptr(self, __ptr: *mut FloatingPointLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FloatingPointLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ForLoopStatement> {
    #[inline]
    pub unsafe fn call_ForLoopStatement_ptr(self, __ptr: *mut ForLoopStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ForLoopStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<FunctionTypeExpression> {
    #[inline]
    pub unsafe fn call_FunctionTypeExpression_ptr(self, __ptr: *mut FunctionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const FunctionTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GenericCallable> {
    #[inline]
    pub unsafe fn call_GenericCallable_ptr(self, __ptr: *mut GenericCallable) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallable_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GenericCallableDeclaration> {
    #[inline]
    pub unsafe fn call_GenericCallableDeclaration_ptr(self, __ptr: *mut GenericCallableDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericCallableDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GenericType> {
    #[inline]
    pub unsafe fn call_GenericType_ptr(self, __ptr: *mut GenericType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GenericTypeDeclaration> {
    #[inline]
    pub unsafe fn call_GenericTypeDeclaration_ptr(self, __ptr: *mut GenericTypeDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GenericTypeDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<GlobalContext> {
    #[inline]
    pub unsafe fn call_GlobalContext_ptr(self, __ptr: *mut GlobalContext) {
        if !__ptr.is_null() {
            GlobalContext::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<GotoStatement> {
    #[inline]
    pub unsafe fn call_GotoStatement_ptr(self, __ptr: *mut GotoStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const GotoStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Identifier> {
    #[inline]
    pub unsafe fn call_Identifier_ptr(self, __ptr: *mut Identifier) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Identifier_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IdentifierExpression> {
    #[inline]
    pub unsafe fn call_IdentifierExpression_ptr(self, __ptr: *mut IdentifierExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IdentifierExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IfStatement> {
    #[inline]
    pub unsafe fn call_IfStatement_ptr(self, __ptr: *mut IfStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IfStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IncrementDecrementExpression> {
    #[inline]
    pub unsafe fn call_IncrementDecrementExpression_ptr(self, __ptr: *mut IncrementDecrementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IncrementDecrementExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<InstructionBase> {
    #[inline]
    pub unsafe fn call_InstructionBase_ptr(self, __ptr: *mut InstructionBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const InstructionBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IntegerLiteralExpression> {
    #[inline]
    pub unsafe fn call_IntegerLiteralExpression_ptr(self, __ptr: *mut IntegerLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntegerLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Intrinsic> {
    #[inline]
    pub unsafe fn call_Intrinsic_ptr(self, __ptr: *mut Intrinsic) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Intrinsic_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IntrinsicCallExpression> {
    #[inline]
    pub unsafe fn call_IntrinsicCallExpression_ptr(self, __ptr: *mut IntrinsicCallExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicCallExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<IntrinsicDeclaration> {
    #[inline]
    pub unsafe fn call_IntrinsicDeclaration_ptr(self, __ptr: *mut IntrinsicDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const IntrinsicDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LogicalAndExpression> {
    #[inline]
    pub unsafe fn call_LogicalAndExpression_ptr(self, __ptr: *mut LogicalAndExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalAndExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<LogicalOrExpression> {
    #[inline]
    pub unsafe fn call_LogicalOrExpression_ptr(self, __ptr: *mut LogicalOrExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const LogicalOrExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Method> {
    #[inline]
    pub unsafe fn call_Method_ptr(self, __ptr: *mut Method) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Method_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Namespace> {
    #[inline]
    pub unsafe fn call_Namespace_ptr(self, __ptr: *mut Namespace) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Namespace_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NamespaceConstant> {
    #[inline]
    pub unsafe fn call_NamespaceConstant_ptr(self, __ptr: *mut NamespaceConstant) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceConstant_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NamespaceDeclaration> {
    #[inline]
    pub unsafe fn call_NamespaceDeclaration_ptr(self, __ptr: *mut NamespaceDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NamespaceDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<NewExpression> {
    #[inline]
    pub unsafe fn call_NewExpression_ptr(self, __ptr: *mut NewExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const NewExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ParseResultHolderBase> {
    #[inline]
    pub unsafe fn call_ParseResultHolderBase_ptr(self, __ptr: *mut ParseResultHolderBase) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ParseResultHolderBase_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<PrecomputedTypeExpression> {
    #[inline]
    pub unsafe fn call_PrecomputedTypeExpression_ptr(self, __ptr: *mut PrecomputedTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const PrecomputedTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<ReturnStatement> {
    #[inline]
    pub unsafe fn call_ReturnStatement_ptr(self, __ptr: *mut ReturnStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const ReturnStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Rule> {
    #[inline]
    pub unsafe fn call_Rule_ptr(self, __ptr: *mut Rule) {
        if !__ptr.is_null() {
            Rule::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<RuntimeFunction> {
    #[inline]
    pub unsafe fn call_RuntimeFunction_ptr(self, __ptr: *mut RuntimeFunction) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const RuntimeFunction_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SpecializationDeclaration> {
    #[inline]
    pub unsafe fn call_SpecializationDeclaration_ptr(self, __ptr: *mut SpecializationDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpecializationDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<SpreadExpression> {
    #[inline]
    pub unsafe fn call_SpreadExpression_ptr(self, __ptr: *mut SpreadExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const SpreadExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StatementExpression> {
    #[inline]
    pub unsafe fn call_StatementExpression_ptr(self, __ptr: *mut StatementExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StatementExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StringLiteralExpression> {
    #[inline]
    pub unsafe fn call_StringLiteralExpression_ptr(self, __ptr: *mut StringLiteralExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StringLiteralExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StructDeclaration> {
    #[inline]
    pub unsafe fn call_StructDeclaration_ptr(self, __ptr: *mut StructDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StructExpression> {
    #[inline]
    pub unsafe fn call_StructExpression_ptr(self, __ptr: *mut StructExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<StructType> {
    #[inline]
    pub unsafe fn call_StructType_ptr(self, __ptr: *mut StructType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const StructType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Symbol> {
    #[inline]
    pub unsafe fn call_Symbol_ptr(self, __ptr: *mut Symbol) {
        if !__ptr.is_null() {
            Symbol::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<TailCallStatement> {
    #[inline]
    pub unsafe fn call_TailCallStatement_ptr(self, __ptr: *mut TailCallStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TailCallStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TopType> {
    #[inline]
    pub unsafe fn call_TopType_ptr(self, __ptr: *mut TopType) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TopType_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TorqueBuiltinDeclaration> {
    #[inline]
    pub unsafe fn call_TorqueBuiltinDeclaration_ptr(self, __ptr: *mut TorqueBuiltinDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueBuiltinDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TorqueMacro> {
    #[inline]
    pub unsafe fn call_TorqueMacro_ptr(self, __ptr: *mut TorqueMacro) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacro_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TorqueMacroDeclaration> {
    #[inline]
    pub unsafe fn call_TorqueMacroDeclaration_ptr(self, __ptr: *mut TorqueMacroDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TorqueMacroDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TryHandler> {
    #[inline]
    pub unsafe fn call_TryHandler_ptr(self, __ptr: *mut TryHandler) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryHandler_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TryLabelExpression> {
    #[inline]
    pub unsafe fn call_TryLabelExpression_ptr(self, __ptr: *mut TryLabelExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TryLabelExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<Type> {
    #[inline]
    pub unsafe fn call_Type_ptr(self, __ptr: *mut Type) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const Type_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TypeAlias> {
    #[inline]
    pub unsafe fn call_TypeAlias_ptr(self, __ptr: *mut TypeAlias) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAlias_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TypeAliasDeclaration> {
    #[inline]
    pub unsafe fn call_TypeAliasDeclaration_ptr(self, __ptr: *mut TypeAliasDeclaration) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const TypeAliasDeclaration_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<TypeOracle> {
    #[inline]
    pub unsafe fn call_TypeOracle_ptr(self, __ptr: *mut TypeOracle) {
        if !__ptr.is_null() {
            TypeOracle::dtor(__ptr);
            rt::operator_delete(__ptr as *mut rt::c_void);
        }
    }
}

impl __Cr_default_delete_b7b17<UnionTypeExpression> {
    #[inline]
    pub unsafe fn call_UnionTypeExpression_ptr(self, __ptr: *mut UnionTypeExpression) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const UnionTypeExpression_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<VarDeclarationStatement> {
    #[inline]
    pub unsafe fn call_VarDeclarationStatement_ptr(self, __ptr: *mut VarDeclarationStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const VarDeclarationStatement_vtable)).delete)(__ptr);
        }
    }
}

impl __Cr_default_delete_b7b17<WhileStatement> {
    #[inline]
    pub unsafe fn call_WhileStatement_ptr(self, __ptr: *mut WhileStatement) {
        if !__ptr.is_null() {
            ((**(__ptr as *const *const WhileStatement_vtable)).delete)(__ptr);
        }
    }
}

impl rt::Destroy for unique_ptr_b6ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b6ac) { unique_ptr_b6ac::__Cr_dtor_7edc1(this) }
}

impl rt::Destroy for unique_ptr_40bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_40bb) { unique_ptr_40bb::__Cr_dtor_b5634(this) }
}

impl rt::Destroy for unique_ptr_6e55 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6e55) { unique_ptr_6e55::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_fa59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_fa59) { unique_ptr_fa59::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_c752 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c752) { unique_ptr_c752::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_0f00 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0f00) { unique_ptr_0f00::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_a644 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a644) { unique_ptr_a644::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_ccda {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ccda) { unique_ptr_ccda::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_91e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_91e8) { unique_ptr_91e8::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for __Cr_unique_ptr_1e5d_31e5d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_1e5d_31e5d) { __Cr_unique_ptr_1e5d_31e5d::__Cr_dtor_f3667(this) }
}

impl rt::Destroy for unique_ptr_dba7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_dba7) { unique_ptr_dba7::__Cr_dtor_f3667(this) }
}

impl rt::Destroy for unique_ptr_b2ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b2ad) { unique_ptr_b2ad::__Cr_dtor_f3667(this) }
}

impl rt::Destroy for unique_ptr_2438 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2438) { unique_ptr_2438::__Cr_dtor_ac9fe(this) }
}

impl rt::Destroy for unique_ptr_297a {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_297a) { unique_ptr_297a::__Cr_dtor_f3667(this) }
}

impl rt::Destroy for unique_ptr_5458 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5458) { unique_ptr_5458::__Cr_dtor_d8a2f(this) }
}

impl rt::Destroy for unique_ptr_48ba {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_48ba) { unique_ptr_48ba::__Cr_dtor_d8a2f(this) }
}

impl rt::Destroy for unique_ptr_479e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_479e) { unique_ptr_479e::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for unique_ptr_e2be {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e2be) { unique_ptr_e2be::__Cr_dtor_aed67(this) }
}

impl rt::Destroy for __Cr_unique_ptr_c8ee_3c8ee {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_c8ee_3c8ee) { __Cr_unique_ptr_c8ee_3c8ee::__Cr_dtor_ce9f0(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8f75_a8f75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8f75_a8f75) { __Cr_unique_ptr_8f75_a8f75::__Cr_dtor_a509f(this) }
}

impl rt::Destroy for unique_ptr_0b15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0b15) { unique_ptr_0b15::__Cr_dtor_abd83(this) }
}

impl rt::Destroy for unique_ptr_85cb {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_85cb) { unique_ptr_85cb::__Cr_dtor_0da17(this) }
}

impl rt::Destroy for unique_ptr_676c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_676c) { unique_ptr_676c::__Cr_dtor_abd83(this) }
}

impl rt::Destroy for unique_ptr_cc69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_cc69) { unique_ptr_cc69::__Cr_dtor_4e908(this) }
}

impl rt::Destroy for unique_ptr_b209 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b209) { unique_ptr_b209::__Cr_dtor_43a83(this) }
}

impl rt::Destroy for unique_ptr_3e87 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3e87) { unique_ptr_3e87::__Cr_dtor_06759(this) }
}

impl rt::Destroy for unique_ptr_5400 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5400) { unique_ptr_5400::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for unique_ptr_b64e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_b64e) { unique_ptr_b64e::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for unique_ptr_43c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_43c3) { unique_ptr_43c3::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for unique_ptr_2ec0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2ec0) { unique_ptr_2ec0::__Cr_dtor_8ef83(this) }
}

impl rt::Destroy for __Cr_unique_ptr_5f73_65f73 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_5f73_65f73) { __Cr_unique_ptr_5f73_65f73::__Cr_dtor_3a7bc(this) }
}

impl rt::Destroy for unique_ptr_bf15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_bf15) { unique_ptr_bf15::__Cr_dtor_c7629(this) }
}

impl rt::Destroy for unique_ptr_985e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_985e) { unique_ptr_985e::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a1da_1a1da {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a1da_1a1da) { __Cr_unique_ptr_a1da_1a1da::__Cr_dtor_f0c8e(this) }
}

impl rt::Destroy for unique_ptr_94b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_94b1) { unique_ptr_94b1::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for unique_ptr_f4d1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f4d1) { unique_ptr_f4d1::__Cr_dtor_70e0b(this) }
}

impl rt::Destroy for __Cr_unique_ptr_8dbc_18dbc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_8dbc_18dbc) { __Cr_unique_ptr_8dbc_18dbc::__Cr_dtor_aafa1(this) }
}

impl rt::Destroy for unique_ptr_88b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_88b4) { unique_ptr_88b4::__Cr_dtor_648e1(this) }
}

impl rt::Destroy for __Cr_unique_ptr_cd7f_7cd7f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_cd7f_7cd7f) { __Cr_unique_ptr_cd7f_7cd7f::__Cr_dtor_f628a(this) }
}

impl rt::Destroy for unique_ptr_959c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_959c) { unique_ptr_959c::__Cr_dtor_06759(this) }
}

impl rt::Destroy for unique_ptr_d980 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d980) { unique_ptr_d980::__Cr_dtor_43a83(this) }
}

impl rt::Destroy for unique_ptr_2e4f {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2e4f) { unique_ptr_2e4f::__Cr_dtor_c5ce7(this) }
}

impl rt::Destroy for unique_ptr_6a27 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6a27) { unique_ptr_6a27::__Cr_dtor_8a05d(this) }
}

impl rt::Destroy for unique_ptr_6d76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d76) { unique_ptr_6d76::__Cr_dtor_8a05d(this) }
}

impl rt::Destroy for unique_ptr_e913 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_e913) { unique_ptr_e913::__Cr_dtor_ff3a4(this) }
}

impl rt::Destroy for unique_ptr_5aab {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_5aab) { unique_ptr_5aab::__Cr_dtor_8820d(this) }
}

impl rt::Destroy for __Cr_unique_ptr_3252_73252 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_3252_73252) { __Cr_unique_ptr_3252_73252::__Cr_dtor_abd83(this) }
}

impl rt::Destroy for unique_ptr_eec5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_eec5) { unique_ptr_eec5::__Cr_dtor_abd88(this) }
}

impl rt::Destroy for unique_ptr_addd {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_addd) { unique_ptr_addd::__Cr_dtor_abd83(this) }
}

impl rt::Destroy for unique_ptr_JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JsonObject) { unique_ptr_JsonObject::__Cr_dtor_ab84e(this) }
}

impl rt::Destroy for unique_ptr_JsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_JsonArray) { unique_ptr_JsonArray::__Cr_dtor_4069f(this) }
}

impl rt::Destroy for unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstanceTypeTree) { unique_ptr_InstanceTypeTree::__Cr_dtor_4ced2(this) }
}

impl rt::Destroy for unique_ptr_AbstractType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AbstractType) { unique_ptr_AbstractType::__Cr_dtor_9710c(this) }
}

impl rt::Destroy for unique_ptr_AbstractTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AbstractTypeDeclaration) {
        unique_ptr_AbstractTypeDeclaration::__Cr_dtor_c10b9(this)
    }
}

impl rt::Destroy for unique_ptr_AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AggregateType) { unique_ptr_AggregateType::__Cr_dtor_cb5f9(this) }
}

impl rt::Destroy for unique_ptr_AssertStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssertStatement) { unique_ptr_AssertStatement::__Cr_dtor_09b24(this) }
}

impl rt::Destroy for unique_ptr_AssignmentExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssignmentExpression) {
        unique_ptr_AssignmentExpression::__Cr_dtor_cb37e(this)
    }
}

impl rt::Destroy for unique_ptr_AssumeTypeImpossibleExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AssumeTypeImpossibleExpression) {
        unique_ptr_AssumeTypeImpossibleExpression::__Cr_dtor_b538f(this)
    }
}

impl rt::Destroy for unique_ptr_AstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_AstNode) { unique_ptr_AstNode::__Cr_dtor_64aae(this) }
}

impl rt::Destroy for unique_ptr_BasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BasicTypeExpression) {
        unique_ptr_BasicTypeExpression::__Cr_dtor_0792f(this)
    }
}

impl rt::Destroy for unique_ptr_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        unique_ptr_Binding_LocalLabel::__Cr_dtor_873c6(this)
    }
}

impl rt::Destroy for unique_ptr_Binding_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Binding_LocalValue) {
        let _hidden = rt::hide_thrown();
        unique_ptr_Binding_LocalValue::__Cr_dtor_67756(this)
    }
}

impl rt::Destroy for unique_ptr_BitFieldStructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BitFieldStructDeclaration) {
        unique_ptr_BitFieldStructDeclaration::__Cr_dtor_c9bc4(this)
    }
}

impl rt::Destroy for unique_ptr_BitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BitFieldStructType) { unique_ptr_BitFieldStructType::__Cr_dtor_8fe19(this) }
}

impl rt::Destroy for unique_ptr_Block_ptr_ptr_a2cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Block_ptr_ptr_a2cc) { unique_ptr_Block_ptr_ptr_a2cc::__Cr_dtor_c98e5(this) }
}

impl rt::Destroy for unique_ptr_BlockStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BlockStatement) { unique_ptr_BlockStatement::__Cr_dtor_20ede(this) }
}

impl rt::Destroy for unique_ptr_BreakStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_BreakStatement) { unique_ptr_BreakStatement::__Cr_dtor_5b2a0(this) }
}

impl rt::Destroy for unique_ptr_Builtin {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Builtin) { unique_ptr_Builtin::__Cr_dtor_08244(this) }
}

impl rt::Destroy for unique_ptr_CallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallExpression) { unique_ptr_CallExpression::__Cr_dtor_59b0d(this) }
}

impl rt::Destroy for unique_ptr_CallMethodExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CallMethodExpression) {
        unique_ptr_CallMethodExpression::__Cr_dtor_39535(this)
    }
}

impl rt::Destroy for unique_ptr_ClassBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassBody) { unique_ptr_ClassBody::__Cr_dtor_eea74(this) }
}

impl rt::Destroy for unique_ptr_ClassDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassDeclaration) { unique_ptr_ClassDeclaration::__Cr_dtor_d925d(this) }
}

impl rt::Destroy for unique_ptr_ClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ClassType) { unique_ptr_ClassType::__Cr_dtor_8d56f(this) }
}

impl rt::Destroy for unique_ptr_ConditionalExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConditionalExpression) {
        unique_ptr_ConditionalExpression::__Cr_dtor_00dad(this)
    }
}

impl rt::Destroy for unique_ptr_ConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ConstDeclaration) { unique_ptr_ConstDeclaration::__Cr_dtor_dde0d(this) }
}

impl rt::Destroy for unique_ptr_ContinueStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ContinueStatement) { unique_ptr_ContinueStatement::__Cr_dtor_6caaa(this) }
}

impl rt::Destroy for unique_ptr_CppIncludeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_CppIncludeDeclaration) {
        unique_ptr_CppIncludeDeclaration::__Cr_dtor_58438(this)
    }
}

impl rt::Destroy for unique_ptr_DebugStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DebugStatement) { unique_ptr_DebugStatement::__Cr_dtor_7e929(this) }
}

impl rt::Destroy for unique_ptr_Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Declarable) { unique_ptr_Declarable::__Cr_dtor_e7143(this) }
}

impl rt::Destroy for unique_ptr_DereferenceExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_DereferenceExpression) {
        unique_ptr_DereferenceExpression::__Cr_dtor_bd47b(this)
    }
}

impl rt::Destroy for unique_ptr_ElementAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ElementAccessExpression) {
        unique_ptr_ElementAccessExpression::__Cr_dtor_a72b5(this)
    }
}

impl rt::Destroy for unique_ptr_ExpressionStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExpressionStatement) {
        unique_ptr_ExpressionStatement::__Cr_dtor_97a20(this)
    }
}

impl rt::Destroy for unique_ptr_ExternConstDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternConstDeclaration) {
        unique_ptr_ExternConstDeclaration::__Cr_dtor_6fca8(this)
    }
}

impl rt::Destroy for unique_ptr_ExternConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternConstant) { unique_ptr_ExternConstant::__Cr_dtor_d88bf(this) }
}

impl rt::Destroy for unique_ptr_ExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternMacro) { unique_ptr_ExternMacro::__Cr_dtor_247e2(this) }
}

impl rt::Destroy for unique_ptr_ExternalBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalBuiltinDeclaration) {
        unique_ptr_ExternalBuiltinDeclaration::__Cr_dtor_2ff3b(this)
    }
}

impl rt::Destroy for unique_ptr_ExternalMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalMacroDeclaration) {
        unique_ptr_ExternalMacroDeclaration::__Cr_dtor_30d9c(this)
    }
}

impl rt::Destroy for unique_ptr_ExternalRuntimeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ExternalRuntimeDeclaration) {
        unique_ptr_ExternalRuntimeDeclaration::__Cr_dtor_c8659(this)
    }
}

impl rt::Destroy for unique_ptr_FieldAccessExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FieldAccessExpression) {
        unique_ptr_FieldAccessExpression::__Cr_dtor_913a9(this)
    }
}

impl rt::Destroy for unique_ptr_FloatingPointLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FloatingPointLiteralExpression) {
        unique_ptr_FloatingPointLiteralExpression::__Cr_dtor_ba952(this)
    }
}

impl rt::Destroy for unique_ptr_ForLoopStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ForLoopStatement) { unique_ptr_ForLoopStatement::__Cr_dtor_afa4d(this) }
}

impl rt::Destroy for unique_ptr_FunctionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_FunctionTypeExpression) {
        unique_ptr_FunctionTypeExpression::__Cr_dtor_33b77(this)
    }
}

impl rt::Destroy for unique_ptr_GenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericCallable) { unique_ptr_GenericCallable::__Cr_dtor_a347e(this) }
}

impl rt::Destroy for unique_ptr_GenericCallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericCallableDeclaration) {
        unique_ptr_GenericCallableDeclaration::__Cr_dtor_c6010(this)
    }
}

impl rt::Destroy for unique_ptr_GenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericType) { unique_ptr_GenericType::__Cr_dtor_c537c(this) }
}

impl rt::Destroy for unique_ptr_GenericTypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GenericTypeDeclaration) {
        unique_ptr_GenericTypeDeclaration::__Cr_dtor_ae7c9(this)
    }
}

impl rt::Destroy for unique_ptr_GlobalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GlobalContext) { unique_ptr_GlobalContext::__Cr_dtor_3d15d(this) }
}

impl rt::Destroy for unique_ptr_GotoStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_GotoStatement) { unique_ptr_GotoStatement::__Cr_dtor_3f115(this) }
}

impl rt::Destroy for unique_ptr_Identifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Identifier) { unique_ptr_Identifier::__Cr_dtor_7e7e6(this) }
}

impl rt::Destroy for unique_ptr_IdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IdentifierExpression) {
        unique_ptr_IdentifierExpression::__Cr_dtor_6733f(this)
    }
}

impl rt::Destroy for unique_ptr_IfStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IfStatement) { unique_ptr_IfStatement::__Cr_dtor_6f8af(this) }
}

impl rt::Destroy for unique_ptr_IncrementDecrementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IncrementDecrementExpression) {
        unique_ptr_IncrementDecrementExpression::__Cr_dtor_efa97(this)
    }
}

impl rt::Destroy for unique_ptr_InstructionBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_InstructionBase) { unique_ptr_InstructionBase::__Cr_dtor_b8b29(this) }
}

impl rt::Destroy for unique_ptr_IntegerLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntegerLiteralExpression) {
        unique_ptr_IntegerLiteralExpression::__Cr_dtor_68f60(this)
    }
}

impl rt::Destroy for unique_ptr_Intrinsic {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Intrinsic) { unique_ptr_Intrinsic::__Cr_dtor_fff62(this) }
}

impl rt::Destroy for unique_ptr_IntrinsicCallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntrinsicCallExpression) {
        unique_ptr_IntrinsicCallExpression::__Cr_dtor_ef748(this)
    }
}

impl rt::Destroy for unique_ptr_IntrinsicDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_IntrinsicDeclaration) {
        unique_ptr_IntrinsicDeclaration::__Cr_dtor_3a12c(this)
    }
}

impl rt::Destroy for unique_ptr_LogicalAndExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogicalAndExpression) {
        unique_ptr_LogicalAndExpression::__Cr_dtor_d8552(this)
    }
}

impl rt::Destroy for unique_ptr_LogicalOrExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_LogicalOrExpression) {
        unique_ptr_LogicalOrExpression::__Cr_dtor_3c1b9(this)
    }
}

impl rt::Destroy for unique_ptr_Method {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Method) { unique_ptr_Method::__Cr_dtor_0d6e1(this) }
}

impl rt::Destroy for unique_ptr_Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Namespace) { unique_ptr_Namespace::__Cr_dtor_73387(this) }
}

impl rt::Destroy for unique_ptr_NamespaceConstant {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NamespaceConstant) { unique_ptr_NamespaceConstant::__Cr_dtor_3e40d(this) }
}

impl rt::Destroy for unique_ptr_NamespaceDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NamespaceDeclaration) {
        unique_ptr_NamespaceDeclaration::__Cr_dtor_bc7b0(this)
    }
}

impl rt::Destroy for unique_ptr_NewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_NewExpression) { unique_ptr_NewExpression::__Cr_dtor_47ce5(this) }
}

impl rt::Destroy for unique_ptr_ParseResultHolderBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ParseResultHolderBase) {
        unique_ptr_ParseResultHolderBase::__Cr_dtor_51096(this)
    }
}

impl rt::Destroy for unique_ptr_PrecomputedTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_PrecomputedTypeExpression) {
        unique_ptr_PrecomputedTypeExpression::__Cr_dtor_7978f(this)
    }
}

impl rt::Destroy for unique_ptr_ReturnStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ReturnStatement) { unique_ptr_ReturnStatement::__Cr_dtor_da41e(this) }
}

impl rt::Destroy for unique_ptr_Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Rule) { unique_ptr_Rule::__Cr_dtor_d67f4(this) }
}

impl rt::Destroy for unique_ptr_RuntimeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_RuntimeFunction) { unique_ptr_RuntimeFunction::__Cr_dtor_5a195(this) }
}

impl rt::Destroy for unique_ptr_SpecializationDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpecializationDeclaration) {
        unique_ptr_SpecializationDeclaration::__Cr_dtor_a7a49(this)
    }
}

impl rt::Destroy for unique_ptr_SpreadExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_SpreadExpression) { unique_ptr_SpreadExpression::__Cr_dtor_f55de(this) }
}

impl rt::Destroy for unique_ptr_StatementExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StatementExpression) {
        unique_ptr_StatementExpression::__Cr_dtor_b8ebb(this)
    }
}

impl rt::Destroy for unique_ptr_StringLiteralExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StringLiteralExpression) {
        unique_ptr_StringLiteralExpression::__Cr_dtor_3e825(this)
    }
}

impl rt::Destroy for unique_ptr_StructDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructDeclaration) { unique_ptr_StructDeclaration::__Cr_dtor_bfc43(this) }
}

impl rt::Destroy for unique_ptr_StructExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructExpression) { unique_ptr_StructExpression::__Cr_dtor_7c826(this) }
}

impl rt::Destroy for unique_ptr_StructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_StructType) { unique_ptr_StructType::__Cr_dtor_03819(this) }
}

impl rt::Destroy for unique_ptr_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Symbol) { unique_ptr_Symbol::__Cr_dtor_06e74(this) }
}

impl rt::Destroy for unique_ptr_TailCallStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TailCallStatement) { unique_ptr_TailCallStatement::__Cr_dtor_a6064(this) }
}

impl rt::Destroy for unique_ptr_TopType {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TopType) { unique_ptr_TopType::__Cr_dtor_17cbe(this) }
}

impl rt::Destroy for unique_ptr_TorqueBuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueBuiltinDeclaration) {
        unique_ptr_TorqueBuiltinDeclaration::__Cr_dtor_b0b78(this)
    }
}

impl rt::Destroy for unique_ptr_TorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueMacro) { unique_ptr_TorqueMacro::__Cr_dtor_8142b(this) }
}

impl rt::Destroy for unique_ptr_TorqueMacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TorqueMacroDeclaration) {
        unique_ptr_TorqueMacroDeclaration::__Cr_dtor_47d47(this)
    }
}

impl rt::Destroy for unique_ptr_TryHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TryHandler) { unique_ptr_TryHandler::__Cr_dtor_abd09(this) }
}

impl rt::Destroy for unique_ptr_TryLabelExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TryLabelExpression) { unique_ptr_TryLabelExpression::__Cr_dtor_8642d(this) }
}

impl rt::Destroy for unique_ptr_Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_Type) { unique_ptr_Type::__Cr_dtor_5ef86(this) }
}

impl rt::Destroy for unique_ptr_TypeAlias {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeAlias) { unique_ptr_TypeAlias::__Cr_dtor_4f7dd(this) }
}

impl rt::Destroy for unique_ptr_TypeAliasDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeAliasDeclaration) {
        unique_ptr_TypeAliasDeclaration::__Cr_dtor_b7bd3(this)
    }
}

impl rt::Destroy for unique_ptr_TypeOracle {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_TypeOracle) { unique_ptr_TypeOracle::__Cr_dtor_616cd(this) }
}

impl rt::Destroy for unique_ptr_UnionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_UnionTypeExpression) {
        unique_ptr_UnionTypeExpression::__Cr_dtor_532fb(this)
    }
}

impl rt::Destroy for unique_ptr_VarDeclarationStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_VarDeclarationStatement) {
        unique_ptr_VarDeclarationStatement::__Cr_dtor_75798(this)
    }
}

impl rt::Destroy for unique_ptr_WhileStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_WhileStatement) { unique_ptr_WhileStatement::__Cr_dtor_13ab6(this) }
}

impl unique_ptr_AstNode {
    #[inline]
    pub unsafe fn new_df00(__u: *mut unique_ptr_AssumeTypeImpossibleExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_AssumeTypeImpossibleExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<AssumeTypeImpossibleExpression>(
            *unique_ptr_AssumeTypeImpossibleExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_BreakStatement_e206(__u: *mut unique_ptr_BreakStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_BreakStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<BreakStatement>(*unique_ptr_BreakStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_a369(__u: *mut unique_ptr_ConditionalExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ConditionalExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ConditionalExpression>(
            *unique_ptr_ConditionalExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ConstDeclaration_3c81(__u: *mut unique_ptr_ConstDeclaration) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ConstDeclaration::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ConstDeclaration>(*unique_ptr_ConstDeclaration::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_003a(__u: *mut unique_ptr_ContinueStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ContinueStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ContinueStatement>(*unique_ptr_ContinueStatement::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_DebugStatement_8136(__u: *mut unique_ptr_DebugStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_DebugStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<DebugStatement>(*unique_ptr_DebugStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_7a5f(__u: *mut unique_ptr_DereferenceExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_DereferenceExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<DereferenceExpression>(
            *unique_ptr_DereferenceExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_2f70(__u: *mut unique_ptr_ElementAccessExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ElementAccessExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ElementAccessExpression>(
            *unique_ptr_ElementAccessExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_762e(__u: *mut unique_ptr_ExpressionStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ExpressionStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ExpressionStatement>(
            *unique_ptr_ExpressionStatement::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5835(__u: *mut unique_ptr_FieldAccessExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_FieldAccessExpression::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<FieldAccessExpression>(
            *unique_ptr_FieldAccessExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_1714(__u: *mut unique_ptr_FloatingPointLiteralExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_FloatingPointLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<FloatingPointLiteralExpression>(
            *unique_ptr_FloatingPointLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_e11c(__u: *mut unique_ptr_IncrementDecrementExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_IncrementDecrementExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<IncrementDecrementExpression>(
            *unique_ptr_IncrementDecrementExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_75da(__u: *mut unique_ptr_IntegerLiteralExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_IntegerLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<IntegerLiteralExpression>(
            *unique_ptr_IntegerLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_5668(__u: *mut unique_ptr_LogicalAndExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_LogicalAndExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<LogicalAndExpression>(
            *unique_ptr_LogicalAndExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_beff(__u: *mut unique_ptr_LogicalOrExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_LogicalOrExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<LogicalOrExpression>(
            *unique_ptr_LogicalOrExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_1efc(__u: *mut unique_ptr_PrecomputedTypeExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_PrecomputedTypeExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<PrecomputedTypeExpression>(
            *unique_ptr_PrecomputedTypeExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_ReturnStatement_87f0(__u: *mut unique_ptr_ReturnStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_ReturnStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<ReturnStatement>(*unique_ptr_ReturnStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn new_SpreadExpression_bd1f(__u: *mut unique_ptr_SpreadExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_SpreadExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<SpreadExpression>(*unique_ptr_SpreadExpression::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_7821(__u: *mut unique_ptr_StatementExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_StatementExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<StatementExpression>(
            *unique_ptr_StatementExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_3c84(__u: *mut unique_ptr_StringLiteralExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_StringLiteralExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<StringLiteralExpression>(
            *unique_ptr_StringLiteralExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_fe7a(__u: *mut unique_ptr_TailCallStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TailCallStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<TailCallStatement>(*unique_ptr_TailCallStatement::get_deleter(
            __u,
        ));
        this
    }

    #[inline]
    pub unsafe fn new_ca9a(__u: *mut unique_ptr_TryLabelExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TryLabelExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<TryLabelExpression>(
            *unique_ptr_TryLabelExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_d6e2(__u: *mut unique_ptr_TypeAliasDeclaration) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_TypeAliasDeclaration::release(__u)).base.base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<TypeAliasDeclaration>(
            *unique_ptr_TypeAliasDeclaration::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_2807(__u: *mut unique_ptr_UnionTypeExpression) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_UnionTypeExpression::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<UnionTypeExpression>(
            *unique_ptr_UnionTypeExpression::get_deleter(__u),
        );
        this
    }

    #[inline]
    pub unsafe fn new_WhileStatement_8cfd(__u: *mut unique_ptr_WhileStatement) -> Self {
        let this = Self {
            __ptr_: &raw mut (*unique_ptr_WhileStatement::release(__u)).base.base,
            _of: std::marker::PhantomData,
        };
        _ = __Cr_default_delete_b7b17::<AstNode>::new::<WhileStatement>(*unique_ptr_WhileStatement::get_deleter(__u));
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_64aae(this: *mut Self) { Self::reset_AstNode_ptr(this, std::ptr::null_mut::<AstNode>()); }

    #[inline]
    pub unsafe fn reset_AstNode_ptr(this: *mut Self, __p: *mut AstNode) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AstNode> { _empty: 0, _of: std::marker::PhantomData }.call_AstNode_ptr(tmp);
        }
    }
}

impl unique_ptr_40bb {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_40bb_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_ExternMacro_ptr_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        (*this).__deleter_ = *Self::get_deleter(__u);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b5634(this: *mut Self) {
        Self::reset_ExternMacro_ptr_ptr(this, std::ptr::null_mut::<*const ExternMacro>());
    }

    #[inline]
    pub unsafe fn reset_ExternMacro_ptr_ptr(this: *mut Self, __p: *mut *const ExternMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __temporary_buffer_deleter::<*const ExternMacro>::call_ExternMacro_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_JsonObject {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_JsonObject_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_JsonObject_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab84e(this: *mut Self) {
        Self::reset_JsonObject_ptr(this, std::ptr::null_mut::<JsonObject>());
    }

    #[inline]
    pub unsafe fn reset_JsonObject_ptr(this: *mut Self, __p: *mut JsonObject) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JsonObject> { _empty: 0, _of: std::marker::PhantomData }
                .call_JsonObject_ptr(tmp);
        }
    }
}

impl unique_ptr_JsonArray {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_JsonArray_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_JsonArray_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4069f(this: *mut Self) {
        Self::reset_JsonArray_ptr(this, std::ptr::null_mut::<JsonArray>());
    }

    #[inline]
    pub unsafe fn reset_JsonArray_ptr(this: *mut Self, __p: *mut JsonArray) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<JsonArray> { _empty: 0, _of: std::marker::PhantomData }.call_JsonArray_ptr(tmp);
        }
    }
}

impl unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_InstanceTypeTree_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_InstanceTypeTree_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4ced2(this: *mut Self) {
        Self::reset_InstanceTypeTree_ptr(this, std::ptr::null_mut::<InstanceTypeTree>());
    }

    #[inline]
    pub unsafe fn reset_InstanceTypeTree_ptr(this: *mut Self, __p: *mut InstanceTypeTree) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InstanceTypeTree> { _empty: 0, _of: std::marker::PhantomData }
                .call_InstanceTypeTree_ptr(tmp);
        }
    }
}

impl unique_ptr_GlobalContext {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_GlobalContext_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_GlobalContext_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d15d(this: *mut Self) {
        Self::reset_GlobalContext_ptr(this, std::ptr::null_mut::<GlobalContext>());
    }

    #[inline]
    pub unsafe fn reset_GlobalContext_ptr(this: *mut Self, __p: *mut GlobalContext) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GlobalContext> { _empty: 0, _of: std::marker::PhantomData }
                .call_GlobalContext_ptr(tmp);
        }
    }
}

impl unique_ptr_InstructionBase {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_InstructionBase_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_InstructionBase_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b8b29(this: *mut Self) {
        Self::reset_InstructionBase_ptr(this, std::ptr::null_mut::<InstructionBase>());
    }

    #[inline]
    pub unsafe fn reset_InstructionBase_ptr(this: *mut Self, __p: *mut InstructionBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<InstructionBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_InstructionBase_ptr(tmp);
        }
    }
}

impl unique_ptr_TypeOracle {
    #[inline]
    pub unsafe fn op_assign_unique_ptr_TypeOracle_ref(this: *mut Self, __u: *mut Self) -> *mut Self {
        Self::reset_TypeOracle_ptr(this, Self::release(__u)); // NOLINT(misc-uniqueptr-reset-release)
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_616cd(this: *mut Self) {
        Self::reset_TypeOracle_ptr(this, std::ptr::null_mut::<TypeOracle>());
    }

    #[inline]
    pub unsafe fn reset_TypeOracle_ptr(this: *mut Self, __p: *mut TypeOracle) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TypeOracle> { _empty: 0, _of: std::marker::PhantomData }
                .call_TypeOracle_ptr(tmp);
        }
    }
}

impl unique_ptr_2438 {
    #[inline]
    pub unsafe fn __Cr_dtor_ac9fe(this: *mut Self) {
        Self::reset___hash_node_d4ca_ptr(this, std::ptr::null_mut::<__hash_node_d4ca>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_d4ca_ptr(this: *mut Self, __p: *mut __hash_node_d4ca) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator<__hash_node_d4ca>>::call___hash_node_d4ca_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_c8ee_3c8ee {
    #[inline]
    pub unsafe fn __Cr_dtor_ce9f0(this: *mut Self) {
        Self::reset___hash_node_BuiltinPointerType_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__hash_node<BuiltinPointerType, BuiltinPointerType>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___hash_node_BuiltinPointerType_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __hash_node<BuiltinPointerType, BuiltinPointerType>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator_9202>::call___hash_node_BuiltinPointerType_void_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_8f75_a8f75 {
    #[inline]
    pub unsafe fn __Cr_dtor_a509f(this: *mut Self) {
        Self::reset___hash_node_UnionType_void_ptr_ptr(this, std::ptr::null_mut::<__hash_node<UnionType, UnionType>>());
    }

    #[inline]
    pub unsafe fn reset___hash_node_UnionType_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __hash_node<UnionType, UnionType>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __hash_node_destructor::<allocator___hash_node_UnionType_void_ptr>::call___hash_node_UnionType_void_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_85cb {
    #[inline]
    pub unsafe fn __Cr_dtor_0da17(this: *mut Self) {
        Self::reset___tree_node_const_Type_ptr_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<*const Type, *const Type>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_const_Type_ptr_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<*const Type, *const Type>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_const_Type_ptr_5ef6___tree_deleter::__Cr_call_T_dc951(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_cc69 {
    #[inline]
    pub unsafe fn __Cr_dtor_4e908(this: *mut Self) {
        Self::reset___tree_node___value_type_fn_Symbol_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node___value_type_fn_Symbol_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_574c>::call___tree_node___value_type_fn_Symbol_void_ptr_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2ec0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8ef83(this: *mut Self) {
        Self::reset___tree_node_e12c_ptr(this, std::ptr::null_mut::<__tree_node_e12c>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_e12c_ptr(this: *mut Self, __p: *mut __tree_node_e12c) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_e12c>>::call___tree_node_e12c_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_5f73_65f73 {
    #[inline]
    pub unsafe fn __Cr_dtor_3a7bc(this: *mut Self) {
        Self::reset___tree_node_ef39_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_ef39_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_9929>::call___tree_node_ef39_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_bf15 {
    #[inline]
    pub unsafe fn __Cr_dtor_c7629(this: *mut Self) {
        Self::reset___tree_node_0a9b_ptr(this, std::ptr::null_mut::<__tree_node_0a9b>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_0a9b_ptr(this: *mut Self, __p: *mut __tree_node_0a9b) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_0a9b>>::call___tree_node_0a9b_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_a1da_1a1da {
    #[inline]
    pub unsafe fn __Cr_dtor_f0c8e(this: *mut Self) {
        Self::reset___tree_node_c194_ptr(this, std::ptr::null_mut::<__tree_node_c194>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_c194_ptr(this: *mut Self, __p: *mut __tree_node_c194) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_c194>>::call___tree_node_c194_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_8dbc_18dbc {
    #[inline]
    pub unsafe fn __Cr_dtor_aafa1(this: *mut Self) {
        Self::reset___tree_node_a8af_ptr(this, std::ptr::null_mut::<__tree_node_a8af>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_a8af_ptr(this: *mut Self, __p: *mut __tree_node_a8af) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_a8af>>::call___tree_node_a8af_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_88b4 {
    #[inline]
    pub unsafe fn __Cr_dtor_648e1(this: *mut Self) {
        Self::reset___tree_node_d861_ptr(this, std::ptr::null_mut::<__tree_node_d861>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_d861_ptr(this: *mut Self, __p: *mut __tree_node_d861) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_d861>>::call___tree_node_d861_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl __Cr_unique_ptr_cd7f_7cd7f {
    #[inline]
    pub unsafe fn __Cr_dtor_f628a(this: *mut Self) {
        Self::reset___tree_node_c7d7_ptr(this, std::ptr::null_mut::<__tree_node_c7d7>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_c7d7_ptr(this: *mut Self, __p: *mut __tree_node_c7d7) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_c7d7>>::call___tree_node_c7d7_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_2e4f {
    #[inline]
    pub unsafe fn __Cr_dtor_c5ce7(this: *mut Self) {
        Self::reset___tree_node_ebfa_ptr(this, std::ptr::null_mut::<__tree_node_ebfa>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_ebfa_ptr(this: *mut Self, __p: *mut __tree_node_ebfa) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_ebfa>>::call___tree_node_ebfa_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_e913 {
    #[inline]
    pub unsafe fn __Cr_dtor_ff3a4(this: *mut Self) {
        Self::reset___tree_node_327a_ptr(this, std::ptr::null_mut::<__tree_node_327a>());
    }

    #[inline]
    pub unsafe fn reset___tree_node_327a_ptr(this: *mut Self, __p: *mut __tree_node_327a) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator<__tree_node_327a>>::call___tree_node_327a_ptr(
                &raw mut (*this).__deleter_,
                tmp,
            );
        }
    }
}

impl unique_ptr_5aab {
    #[inline]
    pub unsafe fn __Cr_dtor_8820d(this: *mut Self) {
        Self::reset___tree_node_4225_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_4225_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator_3a15>::call___tree_node_4225_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_eec5 {
    #[inline]
    pub unsafe fn __Cr_dtor_abd88(this: *mut Self) {
        Self::reset___tree_node_CppInclude_void_ptr_ptr(
            this,
            std::ptr::null_mut::<__Cr___tree_node_c55ed<CppInclude, CppInclude>>(),
        );
    }

    #[inline]
    pub unsafe fn reset___tree_node_CppInclude_void_ptr_ptr(
        this: *mut Self,
        __p: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    ) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __tree_node_destructor::<allocator___tree_node_CppInclude_void_ptr>::call___tree_node_CppInclude_void_ptr_ptr(&raw mut (*this).__deleter_, tmp);
        }
    }
}

impl unique_ptr_AbstractType {
    #[inline]
    pub unsafe fn __Cr_dtor_9710c(this: *mut Self) {
        Self::reset_AbstractType_ptr(this, std::ptr::null_mut::<AbstractType>());
    }

    #[inline]
    pub unsafe fn reset_AbstractType_ptr(this: *mut Self, __p: *mut AbstractType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AbstractType> { _empty: 0, _of: std::marker::PhantomData }
                .call_AbstractType_ptr(tmp);
        }
    }
}

impl unique_ptr_AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_c10b9(this: *mut Self) {
        Self::reset_AbstractTypeDeclaration_ptr(this, std::ptr::null_mut::<AbstractTypeDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_AbstractTypeDeclaration_ptr(this: *mut Self, __p: *mut AbstractTypeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AbstractTypeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_AbstractTypeDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn __Cr_dtor_cb5f9(this: *mut Self) {
        Self::reset_AggregateType_ptr(this, std::ptr::null_mut::<AggregateType>());
    }

    #[inline]
    pub unsafe fn reset_AggregateType_ptr(this: *mut Self, __p: *mut AggregateType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AggregateType> { _empty: 0, _of: std::marker::PhantomData }
                .call_AggregateType_ptr(tmp);
        }
    }
}

impl unique_ptr_AssertStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_09b24(this: *mut Self) {
        Self::reset_AssertStatement_ptr(this, std::ptr::null_mut::<AssertStatement>());
    }

    #[inline]
    pub unsafe fn reset_AssertStatement_ptr(this: *mut Self, __p: *mut AssertStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AssertStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssertStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_AssignmentExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_cb37e(this: *mut Self) {
        Self::reset_AssignmentExpression_ptr(this, std::ptr::null_mut::<AssignmentExpression>());
    }

    #[inline]
    pub unsafe fn reset_AssignmentExpression_ptr(this: *mut Self, __p: *mut AssignmentExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AssignmentExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssignmentExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_b538f(this: *mut Self) {
        Self::reset_AssumeTypeImpossibleExpression_ptr(this, std::ptr::null_mut::<AssumeTypeImpossibleExpression>());
    }

    #[inline]
    pub unsafe fn reset_AssumeTypeImpossibleExpression_ptr(this: *mut Self, __p: *mut AssumeTypeImpossibleExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<AssumeTypeImpossibleExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_AssumeTypeImpossibleExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_BasicTypeExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_0792f(this: *mut Self) {
        Self::reset_BasicTypeExpression_ptr(this, std::ptr::null_mut::<BasicTypeExpression>());
    }

    #[inline]
    pub unsafe fn reset_BasicTypeExpression_ptr(this: *mut Self, __p: *mut BasicTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BasicTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_BasicTypeExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_873c6(this: *mut Self) {
        Self::reset_Binding_LocalLabel_ptr(this, std::ptr::null_mut::<Binding<LocalLabel>>());
    }

    #[inline]
    pub unsafe fn reset_Binding_LocalLabel_ptr(this: *mut Self, __p: *mut Binding<LocalLabel>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Binding<LocalLabel>> { _empty: 0, _of: std::marker::PhantomData }
                .call_Binding_LocalLabel_ptr(tmp);
        }
    }
}

impl unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn __Cr_dtor_67756(this: *mut Self) {
        Self::reset_Binding_LocalValue_ptr(this, std::ptr::null_mut::<Binding<LocalValue>>());
    }

    #[inline]
    pub unsafe fn reset_Binding_LocalValue_ptr(this: *mut Self, __p: *mut Binding<LocalValue>) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Binding<LocalValue>> { _empty: 0, _of: std::marker::PhantomData }
                .call_Binding_LocalValue_ptr(tmp);
        }
    }
}

impl unique_ptr_BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_c9bc4(this: *mut Self) {
        Self::reset_BitFieldStructDeclaration_ptr(this, std::ptr::null_mut::<BitFieldStructDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_BitFieldStructDeclaration_ptr(this: *mut Self, __p: *mut BitFieldStructDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BitFieldStructDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_BitFieldStructDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn __Cr_dtor_8fe19(this: *mut Self) {
        Self::reset_BitFieldStructType_ptr(this, std::ptr::null_mut::<BitFieldStructType>());
    }

    #[inline]
    pub unsafe fn reset_BitFieldStructType_ptr(this: *mut Self, __p: *mut BitFieldStructType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BitFieldStructType> { _empty: 0, _of: std::marker::PhantomData }
                .call_BitFieldStructType_ptr(tmp);
        }
    }
}

impl unique_ptr_BlockStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_20ede(this: *mut Self) {
        Self::reset_BlockStatement_ptr(this, std::ptr::null_mut::<BlockStatement>());
    }

    #[inline]
    pub unsafe fn reset_BlockStatement_ptr(this: *mut Self, __p: *mut BlockStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BlockStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_BlockStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_BreakStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_5b2a0(this: *mut Self) {
        Self::reset_BreakStatement_ptr(this, std::ptr::null_mut::<BreakStatement>());
    }

    #[inline]
    pub unsafe fn reset_BreakStatement_ptr(this: *mut Self, __p: *mut BreakStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<BreakStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_BreakStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_Builtin {
    #[inline]
    pub unsafe fn __Cr_dtor_08244(this: *mut Self) { Self::reset_Builtin_ptr(this, std::ptr::null_mut::<Builtin>()); }

    #[inline]
    pub unsafe fn reset_Builtin_ptr(this: *mut Self, __p: *mut Builtin) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Builtin> { _empty: 0, _of: std::marker::PhantomData }.call_Builtin_ptr(tmp);
        }
    }
}

impl unique_ptr_CallExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_59b0d(this: *mut Self) {
        Self::reset_CallExpression_ptr(this, std::ptr::null_mut::<CallExpression>());
    }

    #[inline]
    pub unsafe fn reset_CallExpression_ptr(this: *mut Self, __p: *mut CallExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_CallMethodExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_39535(this: *mut Self) {
        Self::reset_CallMethodExpression_ptr(this, std::ptr::null_mut::<CallMethodExpression>());
    }

    #[inline]
    pub unsafe fn reset_CallMethodExpression_ptr(this: *mut Self, __p: *mut CallMethodExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CallMethodExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_CallMethodExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ClassBody {
    #[inline]
    pub unsafe fn __Cr_dtor_eea74(this: *mut Self) {
        Self::reset_ClassBody_ptr(this, std::ptr::null_mut::<ClassBody>());
    }

    #[inline]
    pub unsafe fn reset_ClassBody_ptr(this: *mut Self, __p: *mut ClassBody) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ClassBody> { _empty: 0, _of: std::marker::PhantomData }.call_ClassBody_ptr(tmp);
        }
    }
}

impl unique_ptr_ClassDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_d925d(this: *mut Self) {
        Self::reset_ClassDeclaration_ptr(this, std::ptr::null_mut::<ClassDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ClassDeclaration_ptr(this: *mut Self, __p: *mut ClassDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ClassDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ClassDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_ClassType {
    #[inline]
    pub unsafe fn __Cr_dtor_8d56f(this: *mut Self) {
        Self::reset_ClassType_ptr(this, std::ptr::null_mut::<ClassType>());
    }

    #[inline]
    pub unsafe fn reset_ClassType_ptr(this: *mut Self, __p: *mut ClassType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ClassType> { _empty: 0, _of: std::marker::PhantomData }.call_ClassType_ptr(tmp);
        }
    }
}

impl unique_ptr_ConditionalExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_00dad(this: *mut Self) {
        Self::reset_ConditionalExpression_ptr(this, std::ptr::null_mut::<ConditionalExpression>());
    }

    #[inline]
    pub unsafe fn reset_ConditionalExpression_ptr(this: *mut Self, __p: *mut ConditionalExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConditionalExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConditionalExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ConstDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_dde0d(this: *mut Self) {
        Self::reset_ConstDeclaration_ptr(this, std::ptr::null_mut::<ConstDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ConstDeclaration_ptr(this: *mut Self, __p: *mut ConstDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ConstDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ConstDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_ContinueStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_6caaa(this: *mut Self) {
        Self::reset_ContinueStatement_ptr(this, std::ptr::null_mut::<ContinueStatement>());
    }

    #[inline]
    pub unsafe fn reset_ContinueStatement_ptr(this: *mut Self, __p: *mut ContinueStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ContinueStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_ContinueStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_CppIncludeDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_58438(this: *mut Self) {
        Self::reset_CppIncludeDeclaration_ptr(this, std::ptr::null_mut::<CppIncludeDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_CppIncludeDeclaration_ptr(this: *mut Self, __p: *mut CppIncludeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<CppIncludeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_CppIncludeDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_DebugStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_7e929(this: *mut Self) {
        Self::reset_DebugStatement_ptr(this, std::ptr::null_mut::<DebugStatement>());
    }

    #[inline]
    pub unsafe fn reset_DebugStatement_ptr(this: *mut Self, __p: *mut DebugStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DebugStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_DebugStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_Declarable {
    #[inline]
    pub unsafe fn __Cr_dtor_e7143(this: *mut Self) {
        Self::reset_Declarable_ptr(this, std::ptr::null_mut::<Declarable>());
    }

    #[inline]
    pub unsafe fn reset_Declarable_ptr(this: *mut Self, __p: *mut Declarable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Declarable> { _empty: 0, _of: std::marker::PhantomData }
                .call_Declarable_ptr(tmp);
        }
    }
}

impl unique_ptr_DereferenceExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_bd47b(this: *mut Self) {
        Self::reset_DereferenceExpression_ptr(this, std::ptr::null_mut::<DereferenceExpression>());
    }

    #[inline]
    pub unsafe fn reset_DereferenceExpression_ptr(this: *mut Self, __p: *mut DereferenceExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<DereferenceExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_DereferenceExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ElementAccessExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_a72b5(this: *mut Self) {
        Self::reset_ElementAccessExpression_ptr(this, std::ptr::null_mut::<ElementAccessExpression>());
    }

    #[inline]
    pub unsafe fn reset_ElementAccessExpression_ptr(this: *mut Self, __p: *mut ElementAccessExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ElementAccessExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_ElementAccessExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ExpressionStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_97a20(this: *mut Self) {
        Self::reset_ExpressionStatement_ptr(this, std::ptr::null_mut::<ExpressionStatement>());
    }

    #[inline]
    pub unsafe fn reset_ExpressionStatement_ptr(this: *mut Self, __p: *mut ExpressionStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExpressionStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExpressionStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternConstDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_6fca8(this: *mut Self) {
        Self::reset_ExternConstDeclaration_ptr(this, std::ptr::null_mut::<ExternConstDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ExternConstDeclaration_ptr(this: *mut Self, __p: *mut ExternConstDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternConstDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternConstDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternConstant {
    #[inline]
    pub unsafe fn __Cr_dtor_d88bf(this: *mut Self) {
        Self::reset_ExternConstant_ptr(this, std::ptr::null_mut::<ExternConstant>());
    }

    #[inline]
    pub unsafe fn reset_ExternConstant_ptr(this: *mut Self, __p: *mut ExternConstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternConstant> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternConstant_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternMacro {
    #[inline]
    pub unsafe fn __Cr_dtor_247e2(this: *mut Self) {
        Self::reset_ExternMacro_ptr(this, std::ptr::null_mut::<ExternMacro>());
    }

    #[inline]
    pub unsafe fn reset_ExternMacro_ptr(this: *mut Self, __p: *mut ExternMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternMacro> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternMacro_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_2ff3b(this: *mut Self) {
        Self::reset_ExternalBuiltinDeclaration_ptr(this, std::ptr::null_mut::<ExternalBuiltinDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ExternalBuiltinDeclaration_ptr(this: *mut Self, __p: *mut ExternalBuiltinDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternalBuiltinDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalBuiltinDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_30d9c(this: *mut Self) {
        Self::reset_ExternalMacroDeclaration_ptr(this, std::ptr::null_mut::<ExternalMacroDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ExternalMacroDeclaration_ptr(this: *mut Self, __p: *mut ExternalMacroDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternalMacroDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalMacroDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_c8659(this: *mut Self) {
        Self::reset_ExternalRuntimeDeclaration_ptr(this, std::ptr::null_mut::<ExternalRuntimeDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_ExternalRuntimeDeclaration_ptr(this: *mut Self, __p: *mut ExternalRuntimeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ExternalRuntimeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_ExternalRuntimeDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_FieldAccessExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_913a9(this: *mut Self) {
        Self::reset_FieldAccessExpression_ptr(this, std::ptr::null_mut::<FieldAccessExpression>());
    }

    #[inline]
    pub unsafe fn reset_FieldAccessExpression_ptr(this: *mut Self, __p: *mut FieldAccessExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FieldAccessExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_FieldAccessExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_ba952(this: *mut Self) {
        Self::reset_FloatingPointLiteralExpression_ptr(this, std::ptr::null_mut::<FloatingPointLiteralExpression>());
    }

    #[inline]
    pub unsafe fn reset_FloatingPointLiteralExpression_ptr(this: *mut Self, __p: *mut FloatingPointLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FloatingPointLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_FloatingPointLiteralExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ForLoopStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_afa4d(this: *mut Self) {
        Self::reset_ForLoopStatement_ptr(this, std::ptr::null_mut::<ForLoopStatement>());
    }

    #[inline]
    pub unsafe fn reset_ForLoopStatement_ptr(this: *mut Self, __p: *mut ForLoopStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ForLoopStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_ForLoopStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_FunctionTypeExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_33b77(this: *mut Self) {
        Self::reset_FunctionTypeExpression_ptr(this, std::ptr::null_mut::<FunctionTypeExpression>());
    }

    #[inline]
    pub unsafe fn reset_FunctionTypeExpression_ptr(this: *mut Self, __p: *mut FunctionTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<FunctionTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_FunctionTypeExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_GenericCallable {
    #[inline]
    pub unsafe fn __Cr_dtor_a347e(this: *mut Self) {
        Self::reset_GenericCallable_ptr(this, std::ptr::null_mut::<GenericCallable>());
    }

    #[inline]
    pub unsafe fn reset_GenericCallable_ptr(this: *mut Self, __p: *mut GenericCallable) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GenericCallable> { _empty: 0, _of: std::marker::PhantomData }
                .call_GenericCallable_ptr(tmp);
        }
    }
}

impl unique_ptr_GenericCallableDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_c6010(this: *mut Self) {
        Self::reset_GenericCallableDeclaration_ptr(this, std::ptr::null_mut::<GenericCallableDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_GenericCallableDeclaration_ptr(this: *mut Self, __p: *mut GenericCallableDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GenericCallableDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_GenericCallableDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_GenericType {
    #[inline]
    pub unsafe fn __Cr_dtor_c537c(this: *mut Self) {
        Self::reset_GenericType_ptr(this, std::ptr::null_mut::<GenericType>());
    }

    #[inline]
    pub unsafe fn reset_GenericType_ptr(this: *mut Self, __p: *mut GenericType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GenericType> { _empty: 0, _of: std::marker::PhantomData }
                .call_GenericType_ptr(tmp);
        }
    }
}

impl unique_ptr_GenericTypeDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_ae7c9(this: *mut Self) {
        Self::reset_GenericTypeDeclaration_ptr(this, std::ptr::null_mut::<GenericTypeDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_GenericTypeDeclaration_ptr(this: *mut Self, __p: *mut GenericTypeDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GenericTypeDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_GenericTypeDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_GotoStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_3f115(this: *mut Self) {
        Self::reset_GotoStatement_ptr(this, std::ptr::null_mut::<GotoStatement>());
    }

    #[inline]
    pub unsafe fn reset_GotoStatement_ptr(this: *mut Self, __p: *mut GotoStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<GotoStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_GotoStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_Identifier {
    #[inline]
    pub unsafe fn __Cr_dtor_7e7e6(this: *mut Self) {
        Self::reset_Identifier_ptr(this, std::ptr::null_mut::<Identifier>());
    }

    #[inline]
    pub unsafe fn reset_Identifier_ptr(this: *mut Self, __p: *mut Identifier) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Identifier> { _empty: 0, _of: std::marker::PhantomData }
                .call_Identifier_ptr(tmp);
        }
    }
}

impl unique_ptr_IdentifierExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_6733f(this: *mut Self) {
        Self::reset_IdentifierExpression_ptr(this, std::ptr::null_mut::<IdentifierExpression>());
    }

    #[inline]
    pub unsafe fn reset_IdentifierExpression_ptr(this: *mut Self, __p: *mut IdentifierExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IdentifierExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_IdentifierExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_IfStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_6f8af(this: *mut Self) {
        Self::reset_IfStatement_ptr(this, std::ptr::null_mut::<IfStatement>());
    }

    #[inline]
    pub unsafe fn reset_IfStatement_ptr(this: *mut Self, __p: *mut IfStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IfStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_IfStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_IncrementDecrementExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_efa97(this: *mut Self) {
        Self::reset_IncrementDecrementExpression_ptr(this, std::ptr::null_mut::<IncrementDecrementExpression>());
    }

    #[inline]
    pub unsafe fn reset_IncrementDecrementExpression_ptr(this: *mut Self, __p: *mut IncrementDecrementExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IncrementDecrementExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_IncrementDecrementExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_IntegerLiteralExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_68f60(this: *mut Self) {
        Self::reset_IntegerLiteralExpression_ptr(this, std::ptr::null_mut::<IntegerLiteralExpression>());
    }

    #[inline]
    pub unsafe fn reset_IntegerLiteralExpression_ptr(this: *mut Self, __p: *mut IntegerLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IntegerLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_IntegerLiteralExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_Intrinsic {
    #[inline]
    pub unsafe fn __Cr_dtor_fff62(this: *mut Self) {
        Self::reset_Intrinsic_ptr(this, std::ptr::null_mut::<Intrinsic>());
    }

    #[inline]
    pub unsafe fn reset_Intrinsic_ptr(this: *mut Self, __p: *mut Intrinsic) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Intrinsic> { _empty: 0, _of: std::marker::PhantomData }.call_Intrinsic_ptr(tmp);
        }
    }
}

impl unique_ptr_IntrinsicCallExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_ef748(this: *mut Self) {
        Self::reset_IntrinsicCallExpression_ptr(this, std::ptr::null_mut::<IntrinsicCallExpression>());
    }

    #[inline]
    pub unsafe fn reset_IntrinsicCallExpression_ptr(this: *mut Self, __p: *mut IntrinsicCallExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IntrinsicCallExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_IntrinsicCallExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_IntrinsicDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_3a12c(this: *mut Self) {
        Self::reset_IntrinsicDeclaration_ptr(this, std::ptr::null_mut::<IntrinsicDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_IntrinsicDeclaration_ptr(this: *mut Self, __p: *mut IntrinsicDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<IntrinsicDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_IntrinsicDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_LogicalAndExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_d8552(this: *mut Self) {
        Self::reset_LogicalAndExpression_ptr(this, std::ptr::null_mut::<LogicalAndExpression>());
    }

    #[inline]
    pub unsafe fn reset_LogicalAndExpression_ptr(this: *mut Self, __p: *mut LogicalAndExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LogicalAndExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_LogicalAndExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_LogicalOrExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_3c1b9(this: *mut Self) {
        Self::reset_LogicalOrExpression_ptr(this, std::ptr::null_mut::<LogicalOrExpression>());
    }

    #[inline]
    pub unsafe fn reset_LogicalOrExpression_ptr(this: *mut Self, __p: *mut LogicalOrExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<LogicalOrExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_LogicalOrExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_Method {
    #[inline]
    pub unsafe fn __Cr_dtor_0d6e1(this: *mut Self) { Self::reset_Method_ptr(this, std::ptr::null_mut::<Method>()); }

    #[inline]
    pub unsafe fn reset_Method_ptr(this: *mut Self, __p: *mut Method) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Method> { _empty: 0, _of: std::marker::PhantomData }.call_Method_ptr(tmp);
        }
    }
}

impl unique_ptr_Namespace {
    #[inline]
    pub unsafe fn __Cr_dtor_73387(this: *mut Self) {
        Self::reset_Namespace_ptr(this, std::ptr::null_mut::<Namespace>());
    }

    #[inline]
    pub unsafe fn reset_Namespace_ptr(this: *mut Self, __p: *mut Namespace) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Namespace> { _empty: 0, _of: std::marker::PhantomData }.call_Namespace_ptr(tmp);
        }
    }
}

impl unique_ptr_NamespaceConstant {
    #[inline]
    pub unsafe fn __Cr_dtor_3e40d(this: *mut Self) {
        Self::reset_NamespaceConstant_ptr(this, std::ptr::null_mut::<NamespaceConstant>());
    }

    #[inline]
    pub unsafe fn reset_NamespaceConstant_ptr(this: *mut Self, __p: *mut NamespaceConstant) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NamespaceConstant> { _empty: 0, _of: std::marker::PhantomData }
                .call_NamespaceConstant_ptr(tmp);
        }
    }
}

impl unique_ptr_NamespaceDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_bc7b0(this: *mut Self) {
        Self::reset_NamespaceDeclaration_ptr(this, std::ptr::null_mut::<NamespaceDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_NamespaceDeclaration_ptr(this: *mut Self, __p: *mut NamespaceDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NamespaceDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_NamespaceDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_NewExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_47ce5(this: *mut Self) {
        Self::reset_NewExpression_ptr(this, std::ptr::null_mut::<NewExpression>());
    }

    #[inline]
    pub unsafe fn reset_NewExpression_ptr(this: *mut Self, __p: *mut NewExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<NewExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_NewExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ParseResultHolderBase {
    #[inline]
    pub unsafe fn __Cr_dtor_51096(this: *mut Self) {
        Self::reset_ParseResultHolderBase_ptr(this, std::ptr::null_mut::<ParseResultHolderBase>());
    }

    #[inline]
    pub unsafe fn reset_ParseResultHolderBase_ptr(this: *mut Self, __p: *mut ParseResultHolderBase) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ParseResultHolderBase> { _empty: 0, _of: std::marker::PhantomData }
                .call_ParseResultHolderBase_ptr(tmp);
        }
    }
}

impl unique_ptr_PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_7978f(this: *mut Self) {
        Self::reset_PrecomputedTypeExpression_ptr(this, std::ptr::null_mut::<PrecomputedTypeExpression>());
    }

    #[inline]
    pub unsafe fn reset_PrecomputedTypeExpression_ptr(this: *mut Self, __p: *mut PrecomputedTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<PrecomputedTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_PrecomputedTypeExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_ReturnStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_da41e(this: *mut Self) {
        Self::reset_ReturnStatement_ptr(this, std::ptr::null_mut::<ReturnStatement>());
    }

    #[inline]
    pub unsafe fn reset_ReturnStatement_ptr(this: *mut Self, __p: *mut ReturnStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<ReturnStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_ReturnStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_Rule {
    #[inline]
    pub unsafe fn __Cr_dtor_d67f4(this: *mut Self) { Self::reset_Rule_ptr(this, std::ptr::null_mut::<Rule>()); }

    #[inline]
    pub unsafe fn reset_Rule_ptr(this: *mut Self, __p: *mut Rule) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Rule> { _empty: 0, _of: std::marker::PhantomData }.call_Rule_ptr(tmp);
        }
    }
}

impl unique_ptr_RuntimeFunction {
    #[inline]
    pub unsafe fn __Cr_dtor_5a195(this: *mut Self) {
        Self::reset_RuntimeFunction_ptr(this, std::ptr::null_mut::<RuntimeFunction>());
    }

    #[inline]
    pub unsafe fn reset_RuntimeFunction_ptr(this: *mut Self, __p: *mut RuntimeFunction) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<RuntimeFunction> { _empty: 0, _of: std::marker::PhantomData }
                .call_RuntimeFunction_ptr(tmp);
        }
    }
}

impl unique_ptr_SpecializationDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_a7a49(this: *mut Self) {
        Self::reset_SpecializationDeclaration_ptr(this, std::ptr::null_mut::<SpecializationDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_SpecializationDeclaration_ptr(this: *mut Self, __p: *mut SpecializationDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SpecializationDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_SpecializationDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_SpreadExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_f55de(this: *mut Self) {
        Self::reset_SpreadExpression_ptr(this, std::ptr::null_mut::<SpreadExpression>());
    }

    #[inline]
    pub unsafe fn reset_SpreadExpression_ptr(this: *mut Self, __p: *mut SpreadExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<SpreadExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_SpreadExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_StatementExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_b8ebb(this: *mut Self) {
        Self::reset_StatementExpression_ptr(this, std::ptr::null_mut::<StatementExpression>());
    }

    #[inline]
    pub unsafe fn reset_StatementExpression_ptr(this: *mut Self, __p: *mut StatementExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StatementExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_StatementExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_StringLiteralExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_3e825(this: *mut Self) {
        Self::reset_StringLiteralExpression_ptr(this, std::ptr::null_mut::<StringLiteralExpression>());
    }

    #[inline]
    pub unsafe fn reset_StringLiteralExpression_ptr(this: *mut Self, __p: *mut StringLiteralExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StringLiteralExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_StringLiteralExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_StructDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_bfc43(this: *mut Self) {
        Self::reset_StructDeclaration_ptr(this, std::ptr::null_mut::<StructDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_StructDeclaration_ptr(this: *mut Self, __p: *mut StructDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StructDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_StructDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_StructExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_7c826(this: *mut Self) {
        Self::reset_StructExpression_ptr(this, std::ptr::null_mut::<StructExpression>());
    }

    #[inline]
    pub unsafe fn reset_StructExpression_ptr(this: *mut Self, __p: *mut StructExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StructExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_StructExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_StructType {
    #[inline]
    pub unsafe fn __Cr_dtor_03819(this: *mut Self) {
        Self::reset_StructType_ptr(this, std::ptr::null_mut::<StructType>());
    }

    #[inline]
    pub unsafe fn reset_StructType_ptr(this: *mut Self, __p: *mut StructType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<StructType> { _empty: 0, _of: std::marker::PhantomData }
                .call_StructType_ptr(tmp);
        }
    }
}

impl unique_ptr_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_06e74(this: *mut Self) { Self::reset_Symbol_ptr(this, std::ptr::null_mut::<Symbol>()); }

    #[inline]
    pub unsafe fn reset_Symbol_ptr(this: *mut Self, __p: *mut Symbol) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Symbol> { _empty: 0, _of: std::marker::PhantomData }.call_Symbol_ptr(tmp);
        }
    }
}

impl unique_ptr_TailCallStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_a6064(this: *mut Self) {
        Self::reset_TailCallStatement_ptr(this, std::ptr::null_mut::<TailCallStatement>());
    }

    #[inline]
    pub unsafe fn reset_TailCallStatement_ptr(this: *mut Self, __p: *mut TailCallStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TailCallStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_TailCallStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_TopType {
    #[inline]
    pub unsafe fn __Cr_dtor_17cbe(this: *mut Self) { Self::reset_TopType_ptr(this, std::ptr::null_mut::<TopType>()); }

    #[inline]
    pub unsafe fn reset_TopType_ptr(this: *mut Self, __p: *mut TopType) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TopType> { _empty: 0, _of: std::marker::PhantomData }.call_TopType_ptr(tmp);
        }
    }
}

impl unique_ptr_TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_b0b78(this: *mut Self) {
        Self::reset_TorqueBuiltinDeclaration_ptr(this, std::ptr::null_mut::<TorqueBuiltinDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_TorqueBuiltinDeclaration_ptr(this: *mut Self, __p: *mut TorqueBuiltinDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TorqueBuiltinDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_TorqueBuiltinDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_TorqueMacro {
    #[inline]
    pub unsafe fn __Cr_dtor_8142b(this: *mut Self) {
        Self::reset_TorqueMacro_ptr(this, std::ptr::null_mut::<TorqueMacro>());
    }

    #[inline]
    pub unsafe fn reset_TorqueMacro_ptr(this: *mut Self, __p: *mut TorqueMacro) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TorqueMacro> { _empty: 0, _of: std::marker::PhantomData }
                .call_TorqueMacro_ptr(tmp);
        }
    }
}

impl unique_ptr_TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_47d47(this: *mut Self) {
        Self::reset_TorqueMacroDeclaration_ptr(this, std::ptr::null_mut::<TorqueMacroDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_TorqueMacroDeclaration_ptr(this: *mut Self, __p: *mut TorqueMacroDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TorqueMacroDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_TorqueMacroDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_TryHandler {
    #[inline]
    pub unsafe fn __Cr_dtor_abd09(this: *mut Self) {
        Self::reset_TryHandler_ptr(this, std::ptr::null_mut::<TryHandler>());
    }

    #[inline]
    pub unsafe fn reset_TryHandler_ptr(this: *mut Self, __p: *mut TryHandler) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TryHandler> { _empty: 0, _of: std::marker::PhantomData }
                .call_TryHandler_ptr(tmp);
        }
    }
}

impl unique_ptr_TryLabelExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_8642d(this: *mut Self) {
        Self::reset_TryLabelExpression_ptr(this, std::ptr::null_mut::<TryLabelExpression>());
    }

    #[inline]
    pub unsafe fn reset_TryLabelExpression_ptr(this: *mut Self, __p: *mut TryLabelExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TryLabelExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_TryLabelExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_Type {
    #[inline]
    pub unsafe fn __Cr_dtor_5ef86(this: *mut Self) { Self::reset_Type_ptr(this, std::ptr::null_mut::<Type>()); }

    #[inline]
    pub unsafe fn reset_Type_ptr(this: *mut Self, __p: *mut Type) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<Type> { _empty: 0, _of: std::marker::PhantomData }.call_Type_ptr(tmp);
        }
    }
}

impl unique_ptr_TypeAlias {
    #[inline]
    pub unsafe fn __Cr_dtor_4f7dd(this: *mut Self) {
        Self::reset_TypeAlias_ptr(this, std::ptr::null_mut::<TypeAlias>());
    }

    #[inline]
    pub unsafe fn reset_TypeAlias_ptr(this: *mut Self, __p: *mut TypeAlias) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TypeAlias> { _empty: 0, _of: std::marker::PhantomData }.call_TypeAlias_ptr(tmp);
        }
    }
}

impl unique_ptr_TypeAliasDeclaration {
    #[inline]
    pub unsafe fn __Cr_dtor_b7bd3(this: *mut Self) {
        Self::reset_TypeAliasDeclaration_ptr(this, std::ptr::null_mut::<TypeAliasDeclaration>());
    }

    #[inline]
    pub unsafe fn reset_TypeAliasDeclaration_ptr(this: *mut Self, __p: *mut TypeAliasDeclaration) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<TypeAliasDeclaration> { _empty: 0, _of: std::marker::PhantomData }
                .call_TypeAliasDeclaration_ptr(tmp);
        }
    }
}

impl unique_ptr_UnionTypeExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_532fb(this: *mut Self) {
        Self::reset_UnionTypeExpression_ptr(this, std::ptr::null_mut::<UnionTypeExpression>());
    }

    #[inline]
    pub unsafe fn reset_UnionTypeExpression_ptr(this: *mut Self, __p: *mut UnionTypeExpression) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<UnionTypeExpression> { _empty: 0, _of: std::marker::PhantomData }
                .call_UnionTypeExpression_ptr(tmp);
        }
    }
}

impl unique_ptr_VarDeclarationStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_75798(this: *mut Self) {
        Self::reset_VarDeclarationStatement_ptr(this, std::ptr::null_mut::<VarDeclarationStatement>());
    }

    #[inline]
    pub unsafe fn reset_VarDeclarationStatement_ptr(this: *mut Self, __p: *mut VarDeclarationStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<VarDeclarationStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_VarDeclarationStatement_ptr(tmp);
        }
    }
}

impl unique_ptr_WhileStatement {
    #[inline]
    pub unsafe fn __Cr_dtor_13ab6(this: *mut Self) {
        Self::reset_WhileStatement_ptr(this, std::ptr::null_mut::<WhileStatement>());
    }

    #[inline]
    pub unsafe fn reset_WhileStatement_ptr(this: *mut Self, __p: *mut WhileStatement) {
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = __p;
        if !tmp.is_null() {
            __Cr_default_delete_b7b17::<WhileStatement> { _empty: 0, _of: std::marker::PhantomData }
                .call_WhileStatement_ptr(tmp);
        }
    }
}

impl rt::Destroy for __Cr_unique_ptr_2d5b_e2d5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_2d5b_e2d5b) { __Cr_unique_ptr_2d5b_e2d5b::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_a39c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_a39c) { unique_ptr_a39c::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_c88e {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_c88e) { unique_ptr_c88e::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a451_2a451 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a451_2a451) { __Cr_unique_ptr_a451_2a451::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_3f40 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_3f40) { unique_ptr_3f40::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_6d15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_6d15) { unique_ptr_6d15::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_0fca {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_0fca) { unique_ptr_0fca::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_b264_cb264 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_b264_cb264) { __Cr_unique_ptr_b264_cb264::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_6821_16821 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_6821_16821) { __Cr_unique_ptr_6821_16821::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_2608 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_2608) { unique_ptr_2608::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_7e8e_37e8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_7e8e_37e8e) { __Cr_unique_ptr_7e8e_37e8e::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_d3c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_d3c8) { unique_ptr_d3c8::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_1e64_b1e64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_1e64_b1e64) { __Cr_unique_ptr_1e64_b1e64::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_ff13 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_ff13) { unique_ptr_ff13::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_2209_42209 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_2209_42209) { __Cr_unique_ptr_2209_42209::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_8d79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_8d79) { unique_ptr_8d79::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_4f2c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_4f2c) { unique_ptr_4f2c::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_19e2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_19e2) { unique_ptr_19e2::__Cr_dtor_68471(this) }
}

impl rt::Destroy for unique_ptr_f517 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_ptr_f517) { unique_ptr_f517::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_a298_1a298 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_a298_1a298) { __Cr_unique_ptr_a298_1a298::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_978a_9978a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_978a_9978a) { __Cr_unique_ptr_978a_9978a::__Cr_dtor_68471(this) }
}

impl rt::Destroy for __Cr_unique_ptr_cf93_9cf93 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_unique_ptr_cf93_9cf93) { __Cr_unique_ptr_cf93_9cf93::__Cr_dtor_68471(this) }
}

#[inline]
pub unsafe fn make_unique_JsonObject_JsonObject_0(__args: *mut JsonObject) -> unique_ptr_JsonObject {
    unique_ptr_JsonObject::new_165({
        let p_1 = rt::operator_new(size_of::<JsonObject>()) as *mut JsonObject;

        JsonObject::ctor_T(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_JsonArray_JsonArray_0(__args: *mut JsonArray) -> unique_ptr_JsonArray {
    unique_ptr_JsonArray::new_165(rt::new_at(
        rt::operator_new(size_of::<JsonArray>()) as *mut JsonArray,
        JsonArray::__Cr_new_T_8c437(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_InstanceTypeTree_6d68(__args: *const ClassType) -> unique_ptr_InstanceTypeTree {
    unique_ptr_InstanceTypeTree::new_165(rt::new_at(
        rt::operator_new(size_of::<InstanceTypeTree>()) as *mut InstanceTypeTree,
        InstanceTypeTree::new(__args),
    ))
}

#[inline]
pub unsafe fn make_unique_5907(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<i32, i32>,
    __args_4: __Cr_optional_15d95<*mut TypeExpression>,
    __args_5: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(p_1, *__args, __args_2, __args_3, __args_4, {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                t_2.p(),
                __args_5,
            );
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_7e9a(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<i32, i32>,
    __args_4: *mut TypeExpression,
    __args_5: *mut string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(__args_4),
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
                    t_2.p(),
                    __args_5,
                );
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
    __args_4: __Cr_optional_15d95<*mut TypeExpression>,
    __args_5: nullopt_t,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            Flags::<i32, i32>::base_new_T_a7beb(__args_3),
            __args_4,
            {
                *t_2.p() =
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(__args_5);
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
    __args_4: __Cr_optional_15d95<*mut TypeExpression>,
    __args_5: *mut string,
) -> unique_ptr_AbstractTypeDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            Flags::<i32, i32>::base_new_T_a7beb(__args_3),
            __args_4,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
                    t_2.p(),
                    __args_5,
                );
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
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            Flags::<i32, i32>::base_new_T_a7beb(__args_3),
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(__args_4),
            {
                *t_2.p() =
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(__args_5);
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
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AbstractTypeDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<AbstractTypeDeclaration>()) as *mut AbstractTypeDeclaration;

        AbstractTypeDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            Flags::<i32, i32>::base_new_T_a7beb(__args_3),
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(__args_4),
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
                    t_2.p(),
                    __args_5,
                );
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
    unique_ptr_AssertStatement::new_165({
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
    __args_3: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_4: *mut *mut Expression,
) -> unique_ptr_AssignmentExpression {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_AssignmentExpression::new_165({
        let p_1 = rt::operator_new(size_of::<AssignmentExpression>()) as *mut AssignmentExpression;

        AssignmentExpression::ctor_optional_string(
            p_1,
            *__args,
            __args_2,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_2.p(),
                    __args_3,
                );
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
    unique_ptr_AssignmentExpression::new_165({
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
    unique_ptr_AssumeTypeImpossibleExpression::new_165(rt::new_at(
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
    unique_ptr_BasicTypeExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<BasicTypeExpression>()) as *mut BasicTypeExpression,
        BasicTypeExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_T_8c437(__args_2);
                t_4.live()
            },
            *__args_3,
            {
                *t_5.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_4);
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
    unique_ptr_BasicTypeExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<BasicTypeExpression>()) as *mut BasicTypeExpression,
        BasicTypeExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_841e(
    __args: *mut BindingsManager<LocalLabel>,
    __args_2: *const Identifier,
    __args_3: *mut LocalLabel,
) -> unique_ptr_Binding_LocalLabel {
    unique_ptr_Binding_LocalLabel::new_165({
        let p_1 = rt::operator_new(size_of::<Binding<LocalLabel>>()) as *mut Binding<LocalLabel>;

        Binding::<LocalLabel>::ctor_LocalLabel_Identifier_ptr(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_310f(
    __args: *mut BindingsManager<LocalValue>,
    __args_2: *const Identifier,
    __args_3: *mut LocalValue,
) -> unique_ptr_Binding_LocalValue {
    unique_ptr_Binding_LocalValue::new_165({
        let p_1 = rt::operator_new(size_of::<Binding<LocalValue>>()) as *mut Binding<LocalValue>;

        Binding::<LocalValue>::ctor_LocalValue_Identifier_ptr(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_3448(
    __args: *mut BindingsManager<LocalValue>,
    __args_2: *mut string,
    __args_3: *mut LocalValue,
) -> unique_ptr_Binding_LocalValue {
    unique_ptr_Binding_LocalValue::new_165({
        let p_1 = rt::operator_new(size_of::<Binding<LocalValue>>()) as *mut Binding<LocalValue>;

        Binding::<LocalValue>::ctor_LocalValue(p_1, __args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_81b9(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut TypeExpression,
    __args_4: *mut vector_BitFieldDeclaration,
    __args_5: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
) -> unique_ptr_BitFieldStructDeclaration {
    rt::temp!(t_3, vector_BitFieldDeclaration);
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_BitFieldStructDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<BitFieldStructDeclaration>()) as *mut BitFieldStructDeclaration;

        BitFieldStructDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_BitFieldDeclaration::__Cr_new_T_8c437(__args_4);
                t_3.live()
            },
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_2.p(),
                    __args_5,
                );
                t_2.live()
            },
        );
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_BlockStatement_5921(__args: *mut SourcePosition) -> unique_ptr_BlockStatement {
    rt::temp!(t_2, __Cr_vector_Statement_ptr_8e4f4);
    rt::temp!(t_3, __Cr_vector_Statement_ptr_8e4f4);
    unique_ptr_BlockStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, false, {
            *t_3.p() = __Cr_vector_Statement_ptr_8e4f4::new();
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_BlockStatement_7b77(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut __Cr_vector_Statement_ptr_8e4f4,
) -> unique_ptr_BlockStatement {
    rt::temp!(t_2, __Cr_vector_Statement_ptr_8e4f4);
    rt::temp!(t_3, __Cr_vector_Statement_ptr_8e4f4);
    unique_ptr_BlockStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<BlockStatement>()) as *mut BlockStatement,
        BlockStatement::new(*__args, __args_2, {
            *t_3.p() = __Cr_vector_Statement_ptr_8e4f4::__Cr_new_T_8c437(__args_3);
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_BreakStatement_760b(__args: *mut SourcePosition) -> unique_ptr_BreakStatement {
    unique_ptr_BreakStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<BreakStatement>()) as *mut BreakStatement,
        BreakStatement::new(*__args),
    ))
}

#[inline]
pub unsafe fn make_unique_CallExpression_2d9c(
    __args: *mut SourcePosition,
    __args_2: *mut IdentifierExpression,
    __args_3: *mut __Cr_vector_Expression_ptr_8aae8,
    __args_4: *mut __Cr_vector_Identifier_ptr_91199,
) -> unique_ptr_CallExpression {
    rt::temp!(t_2, __Cr_vector_Expression_ptr_8aae8);
    rt::temp!(t_3, __Cr_vector_Identifier_ptr_91199);
    rt::temp!(t_4, __Cr_vector_Expression_ptr_8aae8);
    rt::temp!(t_5, __Cr_vector_Identifier_ptr_91199);
    unique_ptr_CallExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<CallExpression>()) as *mut CallExpression,
        CallExpression::new(
            *__args,
            __args_2,
            {
                *t_4.p() = __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(__args_3);
                t_4.live()
            },
            {
                *t_5.p() = __Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(__args_4);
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
    __args_4: *mut __Cr_vector_Expression_ptr_8aae8,
    __args_5: *mut __Cr_vector_Identifier_ptr_91199,
) -> unique_ptr_CallMethodExpression {
    rt::temp!(t_2, __Cr_vector_Expression_ptr_8aae8);
    rt::temp!(t_3, __Cr_vector_Identifier_ptr_91199);
    rt::temp!(t_4, __Cr_vector_Expression_ptr_8aae8);
    rt::temp!(t_5, __Cr_vector_Identifier_ptr_91199);
    unique_ptr_CallMethodExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<CallMethodExpression>()) as *mut CallMethodExpression,
        CallMethodExpression::new(
            *__args,
            __args_2,
            __args_3,
            {
                *t_4.p() = __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(__args_4);
                t_4.live()
            },
            {
                *t_5.p() = __Cr_vector_Identifier_ptr_91199::__Cr_new_T_8c437(__args_5);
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
    unique_ptr_ClassBody::new_165(rt::new_at(
        rt::operator_new(size_of::<ClassBody>()) as *mut ClassBody,
        ClassBody::new(
            *__args,
            {
                *t_4.p() = vector_Declaration_ptr::__Cr_new_T_8c437(__args_2);
                t_4.live()
            },
            {
                *t_5.p() = vector_ClassFieldExpression::__Cr_new_T_8c437(__args_3);
                t_5.live()
            },
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_ClassDeclaration_e44f(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: Flags<i32, i32>,
    __args_4: *mut TypeExpression,
    __args_5: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_6: *mut vector_Declaration_ptr,
    __args_7: *mut vector_ClassFieldExpression,
    __args_8: *mut InstanceTypeConstraints,
) -> unique_ptr_ClassDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    rt::temp!(t_3, vector_Declaration_ptr);
    rt::temp!(t_4, vector_ClassFieldExpression);
    unique_ptr_ClassDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<ClassDeclaration>()) as *mut ClassDeclaration;

        ClassDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            __args_4,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_2.p(),
                    __args_5,
                );
                t_2.live()
            },
            {
                *t_3.p() = vector_Declaration_ptr::__Cr_new_T_8c437(__args_6);
                t_3.live()
            },
            {
                *t_4.p() = vector_ClassFieldExpression::__Cr_new_T_8c437(__args_7);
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
    unique_ptr_ConditionalExpression::new_165(rt::new_at(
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
    unique_ptr_ConstDeclaration::new_165(rt::new_at(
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
    unique_ptr_ConstDeclaration::new_165(rt::new_at(
        rt::operator_new(size_of::<ConstDeclaration>()) as *mut ConstDeclaration,
        ConstDeclaration::new(*__args, __args_2, __args_3, __args_4 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_e8c1(__args: *mut SourcePosition) -> unique_ptr_ContinueStatement {
    unique_ptr_ContinueStatement::new_165(rt::new_at(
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
    unique_ptr_CppIncludeDeclaration::new_165({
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
    unique_ptr_DebugStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<DebugStatement>()) as *mut DebugStatement,
        DebugStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_8048(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_DereferenceExpression {
    unique_ptr_DereferenceExpression::new_165(rt::new_at(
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
    unique_ptr_ElementAccessExpression::new_165(rt::new_at(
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
    unique_ptr_ElementAccessExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<ElementAccessExpression>()) as *mut ElementAccessExpression,
        ElementAccessExpression::new(*__args, __args_2, __args_3 as *mut Expression),
    ))
}

#[inline]
pub unsafe fn make_unique_0050(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_ExpressionStatement {
    unique_ptr_ExpressionStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<ExpressionStatement>()) as *mut ExpressionStatement,
        ExpressionStatement::new(*__args, __args_2),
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
    unique_ptr_ExternConstDeclaration::new_165({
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
    unique_ptr_ExternConstDeclaration::new_165({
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
    unique_ptr_ExternalBuiltinDeclaration::new_165({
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
    __args_5: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_6: *mut ParameterList,
    __args_7: *mut *mut TypeExpression,
    __args_8: *mut LabelAndTypesVector,
) -> unique_ptr_ExternalMacroDeclaration {
    rt::temp!(t_2, string);
    rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    rt::temp!(t_4, ParameterList);
    rt::temp!(t_5, LabelAndTypesVector);
    unique_ptr_ExternalMacroDeclaration::new_165({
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
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_3.p(),
                    __args_5,
                );
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_4.p(), __args_6);
                t_4.live()
            },
            *__args_7,
            {
                *t_5.p() = LabelAndTypesVector::__Cr_new_T_8c437(__args_8);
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
    unique_ptr_ExternalRuntimeDeclaration::new_165({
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
    unique_ptr_FieldAccessExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<FieldAccessExpression>()) as *mut FieldAccessExpression,
        FieldAccessExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_fd87(
    __args: *mut SourcePosition,
    __args_2: f64,
) -> unique_ptr_FloatingPointLiteralExpression {
    unique_ptr_FloatingPointLiteralExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<FloatingPointLiteralExpression>()) as *mut FloatingPointLiteralExpression,
        FloatingPointLiteralExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_ForLoopStatement_4921(
    __args: *mut SourcePosition,
    __args_2: __Cr_optional_15d95<*mut Statement>,
    __args_3: __Cr_optional_15d95<*mut Expression>,
    __args_4: __Cr_optional_15d95<*mut Statement>,
    __args_5: *mut Statement,
) -> unique_ptr_ForLoopStatement {
    unique_ptr_ForLoopStatement::new_165({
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
    unique_ptr_FunctionTypeExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<FunctionTypeExpression>()) as *mut FunctionTypeExpression,
        FunctionTypeExpression::new(
            *__args,
            {
                *t_3.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_2);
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
    unique_ptr_GenericCallableDeclaration::new_165(rt::new_at(
        rt::operator_new(size_of::<GenericCallableDeclaration>()) as *mut GenericCallableDeclaration,
        GenericCallableDeclaration::new(
            *__args,
            {
                *t_3.p() = GenericParameters::__Cr_new_T_8c437(__args_2);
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
    unique_ptr_GenericTypeDeclaration::new_165(rt::new_at(
        rt::operator_new(size_of::<GenericTypeDeclaration>()) as *mut GenericTypeDeclaration,
        GenericTypeDeclaration::new(
            *__args,
            {
                *t_3.p() = GenericParameters::__Cr_new_T_8c437(__args_2);
                t_3.live()
            },
            *__args_3,
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_GlobalContext_GlobalContext_0(__args: *mut GlobalContext) -> unique_ptr_GlobalContext {
    unique_ptr_GlobalContext::new_165({
        let p_1 = rt::operator_new(size_of::<GlobalContext>()) as *mut GlobalContext;

        GlobalContext::ctor_GlobalContext_ref(p_1, __args);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_GotoStatement_a93b(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut __Cr_vector_Expression_ptr_8aae8,
) -> unique_ptr_GotoStatement {
    unique_ptr_GotoStatement::new_165({
        let p_1 = rt::operator_new(size_of::<GotoStatement>()) as *mut GotoStatement;

        GotoStatement::ctor(p_1, *__args, __args_2, __args_3);
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Identifier_c12c(__args: *mut SourcePosition, __args_2: *const i8) -> unique_ptr_Identifier {
    rt::temp!(t_2, string);
    unique_ptr_Identifier::new_165({
        let p_1 = rt::operator_new(size_of::<Identifier>()) as *mut Identifier;

        Identifier::ctor(p_1, *__args, {
            string::ctor_0(t_2.p(), __args_2, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Identifier_8a2e(__args: *mut SourcePosition, __args_2: *mut string) -> unique_ptr_Identifier {
    rt::temp!(t_2, string);
    unique_ptr_Identifier::new_165({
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
    unique_ptr_IdentifierExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_T_8c437(__args_2);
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
    unique_ptr_IdentifierExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new_vector_string(
            *__args,
            {
                *t_4.p() = vector_string::__Cr_new_T_8c437(__args_2);
                t_4.live()
            },
            *__args_3,
            {
                *t_5.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_4);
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
    unique_ptr_IdentifierExpression::new_165(rt::new_at(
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
    unique_ptr_IdentifierExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IdentifierExpression>()) as *mut IdentifierExpression,
        IdentifierExpression::new(*__args, __args_2, {
            *t_3.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_3);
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
    __args_5: __Cr_optional_15d95<*mut Statement>,
) -> unique_ptr_IfStatement {
    unique_ptr_IfStatement::new_165(rt::new_at(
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
    unique_ptr_IncrementDecrementExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IncrementDecrementExpression>()) as *mut IncrementDecrementExpression,
        IncrementDecrementExpression::new(*__args, __args_2, __args_3, __args_4),
    ))
}

#[inline]
pub unsafe fn make_unique_6ede(
    __args: *mut SourcePosition,
    __args_2: IntegerLiteral,
) -> unique_ptr_IntegerLiteralExpression {
    unique_ptr_IntegerLiteralExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IntegerLiteralExpression>()) as *mut IntegerLiteralExpression,
        IntegerLiteralExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_323f(
    __args: *mut SourcePosition,
    __args_2: *mut Identifier,
    __args_3: *mut vector_TypeExpression_ptr,
    __args_4: *mut __Cr_vector_Expression_ptr_8aae8,
) -> unique_ptr_IntrinsicCallExpression {
    rt::temp!(t_2, vector_TypeExpression_ptr);
    rt::temp!(t_3, __Cr_vector_Expression_ptr_8aae8);
    rt::temp!(t_4, vector_TypeExpression_ptr);
    rt::temp!(t_5, __Cr_vector_Expression_ptr_8aae8);
    unique_ptr_IntrinsicCallExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<IntrinsicCallExpression>()) as *mut IntrinsicCallExpression,
        IntrinsicCallExpression::new(
            *__args,
            __args_2,
            {
                *t_4.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_3);
                t_4.live()
            },
            {
                *t_5.p() = __Cr_vector_Expression_ptr_8aae8::__Cr_new_T_8c437(__args_4);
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
    unique_ptr_IntrinsicDeclaration::new_165({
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
    unique_ptr_LogicalAndExpression::new_165(rt::new_at(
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
    unique_ptr_LogicalOrExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<LogicalOrExpression>()) as *mut LogicalOrExpression,
        LogicalOrExpression::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_Namespace_i8_ptr_ref_0(__args: *const i8) -> unique_ptr_Namespace {
    rt::temp!(t_2, string);
    unique_ptr_Namespace::new_165({
        let p_1 = rt::operator_new(size_of::<Namespace>()) as *mut Namespace;

        Namespace::ctor(p_1, {
            string::ctor_0(t_2.p(), __args, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        p_1
    })
}

#[inline]
pub unsafe fn make_unique_Namespace_string_ref_0(__args: *const string) -> unique_ptr_Namespace {
    unique_ptr_Namespace::new_165({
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
    unique_ptr_NamespaceDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<NamespaceDeclaration>()) as *mut NamespaceDeclaration;

        NamespaceDeclaration::ctor(
            p_1,
            *__args,
            {
                string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_2);
                t_2.live()
            },
            {
                *t_3.p() = vector_Declaration_ptr::__Cr_new_T_8c437(__args_3);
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
    unique_ptr_NewExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<NewExpression>()) as *mut NewExpression,
        NewExpression::new(
            *__args,
            __args_2,
            {
                *t_3.p() = vector_NameAndExpression::__Cr_new_T_8c437(__args_3);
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
    unique_ptr_PrecomputedTypeExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_34d7(
    __args: *mut SourcePosition,
    __args_2: *mut ClassType,
) -> unique_ptr_PrecomputedTypeExpression {
    unique_ptr_PrecomputedTypeExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<PrecomputedTypeExpression>()) as *mut PrecomputedTypeExpression,
        PrecomputedTypeExpression::new(*__args, __args_2 as *const Type),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_fa73(
    __args: *mut SourcePosition,
    __args_2: __Cr_optional_15d95<*mut Expression>,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_8769(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(*__args, __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(__args_2)),
    ))
}

#[inline]
pub unsafe fn make_unique_ReturnStatement_a467(
    __args: *mut SourcePosition,
    __args_2: *mut IntrinsicCallExpression,
) -> unique_ptr_ReturnStatement {
    unique_ptr_ReturnStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<ReturnStatement>()) as *mut ReturnStatement,
        ReturnStatement::new(
            *__args,
            __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_e4cf7::<IntrinsicCallExpression>(__args_2),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_Rule_Rule_ref_0(__args: *const Rule) -> unique_ptr_Rule {
    unique_ptr_Rule::new_165({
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
    unique_ptr_SpecializationDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_4);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::__Cr_new_T_8c437(__args_7);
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
    unique_ptr_SpecializationDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<SpecializationDeclaration>()) as *mut SpecializationDeclaration;

        SpecializationDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                *t_3.p() = vector_TypeExpression_ptr::__Cr_new_T_8c437(__args_4);
                t_3.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), __args_5);
                t_2.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::__Cr_new_T_8c437(__args_7);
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
    unique_ptr_SpreadExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<SpreadExpression>()) as *mut SpreadExpression,
        SpreadExpression::new(*__args, __args_2),
    ))
}

#[inline]
pub unsafe fn make_unique_061d(
    __args: *mut SourcePosition,
    __args_2: *mut BlockStatement,
) -> unique_ptr_StatementExpression {
    unique_ptr_StatementExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<StatementExpression>()) as *mut StatementExpression,
        StatementExpression::new(*__args, __args_2 as *mut Statement),
    ))
}

#[inline]
pub unsafe fn make_unique_67cb(
    __args: *mut SourcePosition,
    __args_2: *mut Statement,
) -> unique_ptr_StatementExpression {
    unique_ptr_StatementExpression::new_165(rt::new_at(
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
    unique_ptr_StringLiteralExpression::new_165({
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
    __args_2: Flags<i32, i32>,
    __args_3: *mut Identifier,
    __args_4: *mut vector_Declaration_ptr,
    __args_5: *mut vector_StructFieldExpression,
) -> unique_ptr_StructDeclaration {
    rt::temp!(t_2, vector_Declaration_ptr);
    rt::temp!(t_3, vector_StructFieldExpression);
    rt::temp!(t_4, vector_Declaration_ptr);
    rt::temp!(t_5, vector_StructFieldExpression);
    unique_ptr_StructDeclaration::new_165(rt::new_at(
        rt::operator_new(size_of::<StructDeclaration>()) as *mut StructDeclaration,
        StructDeclaration::new(
            *__args,
            __args_2,
            __args_3,
            {
                *t_4.p() = vector_Declaration_ptr::__Cr_new_T_8c437(__args_4);
                t_4.live()
            },
            {
                *t_5.p() = vector_StructFieldExpression::__Cr_new_T_8c437(__args_5);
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
    unique_ptr_StructExpression::new_165(rt::new_at(
        rt::operator_new(size_of::<StructExpression>()) as *mut StructExpression,
        StructExpression::new(*__args, __args_2, {
            *t_3.p() = vector_NameAndExpression::__Cr_new_T_8c437(__args_3);
            t_3.live()
        }),
    ))
}

#[inline]
pub unsafe fn make_unique_Symbol_a787(__args: initializer_list<Rule>) -> unique_ptr_Symbol {
    unique_ptr_Symbol::new_165({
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
    unique_ptr_TailCallStatement::new_165(rt::new_at(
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
    __args_9: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_10: *mut __Cr_optional_15d95<*mut Statement>,
) -> unique_ptr_TorqueBuiltinDeclaration {
    rt::temp!(t_2, ParameterList);
    rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    unique_ptr_TorqueBuiltinDeclaration::new_165({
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
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_3.p(),
                    __args_9,
                );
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
    __args_4: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut __Cr_optional_15d95<*mut Statement>,
) -> unique_ptr_TorqueMacroDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_TorqueMacroDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_2.p(),
                    __args_4,
                );
                t_2.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_3.p(), __args_5);
                t_3.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::__Cr_new_T_8c437(__args_7);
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
    __args_4: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __args_5: *mut ParameterList,
    __args_6: *mut *mut TypeExpression,
    __args_7: *mut LabelAndTypesVector,
    __args_8: *mut bool,
    __args_9: *mut bool,
    __args_10: *mut *mut Statement,
) -> unique_ptr_TorqueMacroDeclaration {
    rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
    rt::temp!(t_3, ParameterList);
    rt::temp!(t_4, LabelAndTypesVector);
    unique_ptr_TorqueMacroDeclaration::new_165({
        let p_1 = rt::operator_new(size_of::<TorqueMacroDeclaration>()) as *mut TorqueMacroDeclaration;

        TorqueMacroDeclaration::ctor(
            p_1,
            *__args,
            __args_2,
            __args_3,
            {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_aba3b(
                    t_2.p(),
                    __args_4,
                );
                t_2.live()
            },
            {
                ParameterList::torque_ctor_ParameterList_ref_52ac9(t_3.p(), __args_5);
                t_3.live()
            },
            *__args_6,
            {
                *t_4.p() = LabelAndTypesVector::__Cr_new_T_8c437(__args_7);
                t_4.live()
            },
            *__args_8,
            *__args_9,
            __Cr_optional_15d95::<*mut Statement>::__Cr_new_T_389_124fd(*__args_10),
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
    unique_ptr_TryHandler::new_165({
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
    unique_ptr_TryHandler::new_165({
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
    unique_ptr_TryLabelExpression::new_165(rt::new_at(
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
    unique_ptr_TryLabelExpression::new_165(rt::new_at(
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
    unique_ptr_TypeAliasDeclaration::new_165(rt::new_at(
        rt::operator_new(size_of::<TypeAliasDeclaration>()) as *mut TypeAliasDeclaration,
        TypeAliasDeclaration::new(*__args, __args_2, __args_3),
    ))
}

#[inline]
pub unsafe fn make_unique_TypeOracle_TypeOracle_0(__args: *mut TypeOracle) -> unique_ptr_TypeOracle {
    unique_ptr_TypeOracle::new_165({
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
    unique_ptr_UnionTypeExpression::new_165(rt::new_at(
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
    unique_ptr_UnionTypeExpression::new_165(rt::new_at(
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
    unique_ptr_UnionTypeExpression::new_165(rt::new_at(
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
    unique_ptr_VarDeclarationStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_nullopt_t_f4201(__args_4),
            __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_b55f(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: __Cr_optional_15d95<*mut TypeExpression>,
    __args_5: __Cr_optional_15d95<*mut Expression>,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(*__args, __args_2, __args_3, __args_4, __args_5),
    ))
}

#[inline]
pub unsafe fn make_unique_8871(
    __args: *mut SourcePosition,
    __args_2: bool,
    __args_3: *mut Identifier,
    __args_4: __Cr_optional_15d95<*mut TypeExpression>,
    __args_5: *mut Expression,
) -> unique_ptr_VarDeclarationStatement {
    unique_ptr_VarDeclarationStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            __args_4,
            __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(__args_5),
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
    unique_ptr_VarDeclarationStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<VarDeclarationStatement>()) as *mut VarDeclarationStatement,
        VarDeclarationStatement::new(
            *__args,
            __args_2,
            __args_3,
            __Cr_optional_15d95::<*mut TypeExpression>::__Cr_new_T_389_124fd(__args_4),
            __Cr_optional_15d95::<*mut Expression>::__Cr_new_T_389_124fd(__args_5),
        ),
    ))
}

#[inline]
pub unsafe fn make_unique_WhileStatement_5cdd(
    __args: *mut SourcePosition,
    __args_2: *mut Expression,
    __args_3: *mut Statement,
) -> unique_ptr_WhileStatement {
    unique_ptr_WhileStatement::new_165(rt::new_at(
        rt::operator_new(size_of::<WhileStatement>()) as *mut WhileStatement,
        WhileStatement::new(*__args, __args_2, __args_3),
    ))
}
