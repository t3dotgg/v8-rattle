// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ast.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_t};
use crate::lib::__optional::optional::{optional_i32, optional_string};
use crate::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::src::base::logging::{CmpEQImpl_bool_bool, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::constants::{AbstractTypeFlag, FieldSynchronization, IsConstexprName, abstract_type_flag};
use crate::src::torque::copies::lib::__functional::function::__Cr_function_fn_083e4;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_0050, make_unique_02b6, make_unique_061d, make_unique_119a, make_unique_13c8, make_unique_16bf,
    make_unique_1a6a, make_unique_1f7a, make_unique_237d, make_unique_2731, make_unique_27db, make_unique_323f,
    make_unique_34d7, make_unique_3550, make_unique_3620, make_unique_3b3b, make_unique_3cf5, make_unique_40a9,
    make_unique_4137, make_unique_43bf, make_unique_4406, make_unique_499a, make_unique_4f5e, make_unique_5907,
    make_unique_6104, make_unique_636c, make_unique_67cb, make_unique_6dea, make_unique_6ede, make_unique_719e,
    make_unique_7a77, make_unique_7aac, make_unique_7d7f, make_unique_7e9a, make_unique_8048, make_unique_81b4,
    make_unique_81b9, make_unique_83e4, make_unique_8871, make_unique_8bfc, make_unique_96fe,
    make_unique_AssertStatement_ba7d, make_unique_BlockStatement_5921, make_unique_BlockStatement_7b77,
    make_unique_BreakStatement_760b, make_unique_CallExpression_2d9c, make_unique_ClassBody_94bb,
    make_unique_ClassDeclaration_e44f, make_unique_ConstDeclaration_0ea3, make_unique_ConstDeclaration_ed5f,
    make_unique_DebugStatement_9caf, make_unique_ForLoopStatement_4921, make_unique_GotoStatement_a93b,
    make_unique_Identifier_8a2e, make_unique_Identifier_c12c, make_unique_IfStatement_3c5a,
    make_unique_NewExpression_f784, make_unique_ReturnStatement_8769, make_unique_ReturnStatement_a467,
    make_unique_ReturnStatement_fa73, make_unique_SpreadExpression_d48f, make_unique_StructExpression_d459,
    make_unique_TryHandler_6250, make_unique_TryHandler_f706, make_unique_WhileStatement_5cdd, make_unique_a26a,
    make_unique_a6aa, make_unique_a74c, make_unique_b1a3, make_unique_b386, make_unique_b55f, make_unique_b8e4,
    make_unique_b9a7, make_unique_bcd5, make_unique_bfbe, make_unique_c2da, make_unique_c50c, make_unique_c946,
    make_unique_ca99, make_unique_d0dd, make_unique_d219, make_unique_e08e, make_unique_e5e0, make_unique_e74e,
    make_unique_e8c1, make_unique_ecfe, make_unique_f05a, make_unique_fa8e, make_unique_fbaf, make_unique_fd87,
    unique_ptr_AbstractTypeDeclaration, unique_ptr_AssertStatement, unique_ptr_AssignmentExpression,
    unique_ptr_AssumeTypeImpossibleExpression, unique_ptr_AstNode, unique_ptr_BasicTypeExpression,
    unique_ptr_BitFieldStructDeclaration, unique_ptr_BlockStatement, unique_ptr_BreakStatement,
    unique_ptr_CallExpression, unique_ptr_CallMethodExpression, unique_ptr_ClassBody, unique_ptr_ClassDeclaration,
    unique_ptr_ConditionalExpression, unique_ptr_ConstDeclaration, unique_ptr_ContinueStatement,
    unique_ptr_CppIncludeDeclaration, unique_ptr_DebugStatement, unique_ptr_DereferenceExpression,
    unique_ptr_ElementAccessExpression, unique_ptr_ExpressionStatement, unique_ptr_ExternConstDeclaration,
    unique_ptr_ExternalBuiltinDeclaration, unique_ptr_ExternalMacroDeclaration, unique_ptr_ExternalRuntimeDeclaration,
    unique_ptr_FieldAccessExpression, unique_ptr_FloatingPointLiteralExpression, unique_ptr_ForLoopStatement,
    unique_ptr_FunctionTypeExpression, unique_ptr_GenericCallableDeclaration, unique_ptr_GenericTypeDeclaration,
    unique_ptr_GotoStatement, unique_ptr_Identifier, unique_ptr_IdentifierExpression, unique_ptr_IfStatement,
    unique_ptr_IncrementDecrementExpression, unique_ptr_IntegerLiteralExpression, unique_ptr_IntrinsicCallExpression,
    unique_ptr_IntrinsicDeclaration, unique_ptr_LogicalAndExpression, unique_ptr_LogicalOrExpression,
    unique_ptr_NamespaceDeclaration, unique_ptr_NewExpression, unique_ptr_PrecomputedTypeExpression,
    unique_ptr_ReturnStatement, unique_ptr_SpecializationDeclaration, unique_ptr_SpreadExpression,
    unique_ptr_StatementExpression, unique_ptr_StringLiteralExpression, unique_ptr_StructDeclaration,
    unique_ptr_StructExpression, unique_ptr_TailCallStatement, unique_ptr_TorqueBuiltinDeclaration,
    unique_ptr_TorqueMacroDeclaration, unique_ptr_TryHandler, unique_ptr_TryLabelExpression,
    unique_ptr_TypeAliasDeclaration, unique_ptr_UnionTypeExpression, unique_ptr_VarDeclarationStatement,
    unique_ptr_WhileStatement,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_AnnotationParameter, optional_ClassFieldIndexInfo, optional_Expression_ptr, optional_Identifier_ptr,
    optional_Statement_ptr, optional_TypeExpression_ptr, optional_VarDeclarationStatement_ptr,
};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters, LabelAndTypesVector, vector_BitFieldDeclaration, vector_ClassFieldExpression,
    vector_ConditionalAnnotation, vector_Declaration_ptr, vector_Entry, vector_EnumDescription, vector_Expression_ptr,
    vector_Identifier_ptr, vector_NameAndExpression, vector_NameAndTypeExpression, vector_Statement_ptr,
    vector_StructFieldExpression, vector_TypeExpression_ptr, vector_TypeswitchCase, vector_unique_ptr_AstNode,
};
use crate::src::torque::copies::lib::map::map_SourceId_set_SourceId;
use crate::src::torque::copies::lib::set::set_SourceId;
use crate::src::torque::copies::src::base::contextual::{ContextualVariable_CurrentAst_Ast, ContextualVariable_e4cb};
use crate::src::torque::copies::src::base::flags::{
    AbstractTypeFlags, ClassFlags, StructFlags, op_and_AbstractTypeFlags_ref_AbstractTypeFlag,
};
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{ClassType, Type};
use crate::src::torque::utils::{
    MessageBuilder, torque_Error_i8_array_ref_i8_array_ref_80_1c13a, torque_Error_i8_array_ref_i8_array_ref_80_7b998,
    torque_Error_i8_array_ref_i8_array_ref_80_a81d1, torque_Error_i8_array_ref_i8_array_ref_80_fb028,
};

pub static AstNode_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque7AstNodeE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode_vtable {
    pub destroy: unsafe fn(*mut AstNode),
    pub delete: unsafe fn(*mut AstNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode {
    pub vptr: *const rt::Table,
    pub kind: AstNode_Kind,
    pub pos: SourcePosition,
}

impl rt::Destroy for AstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstNode) { AstNode::dtor(this) }
}

pub static AstNode_VTABLE: rt::Const<(rt::VTable<AstNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AstNode_TYPE_INFO.p(),
    slots: AstNode_vtable {
        destroy: AstNode::dtor,
        delete: |p0| unsafe {
            AstNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub type AstNode_Kind = i32;
pub mod ast_node_kind {
    pub const kCallExpression: i32 = 0;
    pub const kCallMethodExpression: i32 = 1;
    pub const kIntrinsicCallExpression: i32 = 2;
    pub const kStructExpression: i32 = 3;
    pub const kLogicalOrExpression: i32 = 4;
    pub const kLogicalAndExpression: i32 = 5;
    pub const kSpreadExpression: i32 = 6;
    pub const kConditionalExpression: i32 = 7;
    pub const kIdentifierExpression: i32 = 8;
    pub const kStringLiteralExpression: i32 = 9;
    pub const kIntegerLiteralExpression: i32 = 10;
    pub const kFloatingPointLiteralExpression: i32 = 11;
    pub const kFieldAccessExpression: i32 = 12;
    pub const kElementAccessExpression: i32 = 13;
    pub const kDereferenceExpression: i32 = 14;
    pub const kAssignmentExpression: i32 = 15;
    pub const kIncrementDecrementExpression: i32 = 16;
    pub const kNewExpression: i32 = 17;
    pub const kAssumeTypeImpossibleExpression: i32 = 18;
    pub const kStatementExpression: i32 = 19;
    pub const kTryLabelExpression: i32 = 20;
    pub const kBasicTypeExpression: i32 = 21;
    pub const kFunctionTypeExpression: i32 = 22;
    pub const kPrecomputedTypeExpression: i32 = 23;
    pub const kUnionTypeExpression: i32 = 24;
    pub const kBlockStatement: i32 = 25;
    pub const kExpressionStatement: i32 = 26;
    pub const kIfStatement: i32 = 27;
    pub const kWhileStatement: i32 = 28;
    pub const kTypeswitchStatement: i32 = 29;
    pub const kForLoopStatement: i32 = 30;
    pub const kBreakStatement: i32 = 31;
    pub const kContinueStatement: i32 = 32;
    pub const kReturnStatement: i32 = 33;
    pub const kDebugStatement: i32 = 34;
    pub const kAssertStatement: i32 = 35;
    pub const kTailCallStatement: i32 = 36;
    pub const kVarDeclarationStatement: i32 = 37;
    pub const kGotoStatement: i32 = 38;
    pub const kAbstractTypeDeclaration: i32 = 39;
    pub const kTypeAliasDeclaration: i32 = 40;
    pub const kBitFieldStructDeclaration: i32 = 41;
    pub const kClassDeclaration: i32 = 42;
    pub const kStructDeclaration: i32 = 43;
    pub const kGenericCallableDeclaration: i32 = 44;
    pub const kGenericTypeDeclaration: i32 = 45;
    pub const kSpecializationDeclaration: i32 = 46;
    pub const kExternConstDeclaration: i32 = 47;
    pub const kNamespaceDeclaration: i32 = 48;
    pub const kConstDeclaration: i32 = 49;
    pub const kCppIncludeDeclaration: i32 = 50;
    pub const kTorqueMacroDeclaration: i32 = 51;
    pub const kTorqueBuiltinDeclaration: i32 = 52;
    pub const kExternalMacroDeclaration: i32 = 53;
    pub const kExternalBuiltinDeclaration: i32 = 54;
    pub const kExternalRuntimeDeclaration: i32 = 55;
    pub const kIntrinsicDeclaration: i32 = 56;
    pub const kIdentifier: i32 = 57;
    pub const kTryHandler: i32 = 58;
    pub const kClassBody: i32 = 59;
}

impl AstNode {
    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        Self { vptr: &raw const AstNode_VTABLE.0.0.slots as *const rt::Table, kind, pos }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeClassCheck {
    pub _empty: u8,
}

pub static Expression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10ExpressionE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: AstNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression_vtable {
    pub destroy: unsafe fn(*mut Expression),
    pub delete: unsafe fn(*mut Expression),
    pub VisitAllSubExpressions: unsafe fn(*mut Expression, *mut __Cr_function_fn_083e4),
}

impl rt::Destroy for Expression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expression) { Expression::dtor(this) }
}

pub static Expression_VTABLE: rt::Const<(rt::VTable<Expression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Expression_vtable {
        destroy: Expression::dtor,
        delete: |p0| unsafe {
            Expression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitAllSubExpressions: Expression::VisitAllSubExpressions,
    },
},));

impl Expression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNode::dtor(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const Expression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {}
}

pub static LocationExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18LocationExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationExpression {
    pub base: Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationExpression_vtable {
    pub destroy: unsafe fn(*mut LocationExpression),
    pub delete: unsafe fn(*mut LocationExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut LocationExpression, *mut __Cr_function_fn_083e4),
}

impl rt::Destroy for LocationExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationExpression) { LocationExpression::dtor(this) }
}

pub static LocationExpression_VTABLE: rt::Const<(rt::VTable<LocationExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LocationExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LocationExpression_vtable {
            destroy: LocationExpression::dtor,
            delete: |p0| unsafe {
                LocationExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: |p0, p1| unsafe { Expression::VisitAllSubExpressions(p0 as *mut Expression, p1) },
        },
    },));

impl LocationExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        let mut this = Self { base: Expression::new(kind, pos) };
        this.base.base.vptr = &raw const LocationExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !AstNodeClassCheck::IsInstanceOf_LocationExpression(node) {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }
}

pub static TypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque14TypeExpressionE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpression {
    pub base: AstNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpression_vtable {
    pub destroy: unsafe fn(*mut TypeExpression),
    pub delete: unsafe fn(*mut TypeExpression),
}

impl rt::Destroy for TypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeExpression) { TypeExpression::dtor(this) }
}

pub static TypeExpression_VTABLE: rt::Const<(rt::VTable<TypeExpression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeExpression_vtable {
        destroy: TypeExpression::dtor,
        delete: |p0| unsafe {
            TypeExpression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNode::dtor(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const TypeExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static Declaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque11DeclarationE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration_vtable {
    pub destroy: unsafe fn(*mut Declaration),
    pub delete: unsafe fn(*mut Declaration),
}

impl rt::Destroy for Declaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declaration) { Declaration::dtor(this) }
}

pub static Declaration_VTABLE: rt::Const<(rt::VTable<Declaration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Declaration_vtable {
        destroy: Declaration::dtor,
        delete: |p0| unsafe {
            Declaration::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Declaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNode::dtor(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const Declaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static Statement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9StatementE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: AstNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement_vtable {
    pub destroy: unsafe fn(*mut Statement),
    pub delete: unsafe fn(*mut Statement),
}

impl rt::Destroy for Statement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Statement) { Statement::dtor(this) }
}

pub static Statement_VTABLE: rt::Const<(rt::VTable<Statement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Statement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Statement_vtable {
        destroy: Statement::dtor,
        delete: |p0| unsafe {
            Statement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Statement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNode::dtor(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNode_Kind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const Statement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static NamespaceDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20NamespaceDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceDeclaration {
    pub base: Declaration,
    pub declarations: vector_Declaration_ptr,
    pub name: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceDeclaration_vtable {
    pub destroy: unsafe fn(*mut NamespaceDeclaration),
    pub delete: unsafe fn(*mut NamespaceDeclaration),
}

pub static NamespaceDeclaration_VTABLE: rt::Const<(rt::VTable<NamespaceDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NamespaceDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceDeclaration_vtable {
            destroy: NamespaceDeclaration::dtor,
            delete: |p0| unsafe {
                NamespaceDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl NamespaceDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const NamespaceDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).name);
        vector_Declaration_ptr::dtor(&raw mut (*this).declarations);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kNamespaceDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut string,
        declarations: *mut vector_Declaration_ptr,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const NamespaceDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).declarations = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(declarations);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescription {
    pub pos: SourcePosition,
    pub name: string,
    pub constexpr_generates: string,
    pub is_open: bool,
    pub entries: vector_Entry,
}

impl rt::Destroy for EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumDescription) { EnumDescription::dtor(this) }
}

impl EnumDescription {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).constexpr_generates, &raw mut (*p1).constexpr_generates);
        (*this).is_open = (*p1).is_open;
        (*this).entries = vector_Entry::new_vector_Entry_ref(&raw mut (*p1).entries);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Entry::dtor(&raw mut (*this).entries);
        string::dtor(&raw mut (*this).constexpr_generates);
        string::dtor(&raw mut (*this).name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescription_Entry {
    pub name: string,
    pub alias_entry: string,
}

impl EnumDescription_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).alias_entry, &raw mut (*p1).alias_entry);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).alias_entry);
        string::dtor(&raw mut (*this).name);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, name: *mut string, alias_entry: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).alias_entry, alias_entry);
    }
}

impl EnumDescription {
    #[inline]
    pub unsafe fn ctor_SourcePosition(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut string,
        constexpr_generates: *mut string,
        is_open: bool,
        entries: *mut vector_Entry,
    ) {
        (*this).pos = pos;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, name);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).constexpr_generates, constexpr_generates);
        (*this).is_open = is_open;
        (*this).entries = vector_Entry::new_vector_Entry_ref(entries);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ast {
    pub declarations_: vector_Declaration_ptr,
    pub nodes_: vector_unique_ptr_AstNode,
    pub declared_imports_: map_SourceId_set_SourceId,
    pub enum_descriptions_: vector_EnumDescription,
}

impl rt::Destroy for Ast {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ast) { Ast::dtor(this) }
}

impl Ast {
    #[inline]
    pub unsafe fn ctor_Ast_ref(this: *mut Self, p1: *mut Self) {
        (*this).declarations_ = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(&raw mut (*p1).declarations_);
        (*this).nodes_ = vector_unique_ptr_AstNode::new_vector_unique_ptr_AstNode_ref(&raw mut (*p1).nodes_);
        map_SourceId_set_SourceId::ctor_map_SourceId_set_SourceId_ref(
            &raw mut (*this).declared_imports_,
            &raw mut (*p1).declared_imports_,
        );
        (*this).enum_descriptions_ =
            vector_EnumDescription::new_vector_EnumDescription_ref(&raw mut (*p1).enum_descriptions_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_EnumDescription::dtor(&raw mut (*this).enum_descriptions_);
        map_SourceId_set_SourceId::dtor(&raw mut (*this).declared_imports_);
        vector_unique_ptr_AstNode::dtor(&raw mut (*this).nodes_);
        vector_Declaration_ptr::dtor(&raw mut (*this).declarations_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).declarations_ = vector_Declaration_ptr::new();
        (*this).nodes_ = vector_unique_ptr_AstNode::new();
        map_SourceId_set_SourceId::ctor(&raw mut (*this).declared_imports_);
        (*this).enum_descriptions_ = vector_EnumDescription::new();
    }

    #[inline]
    pub unsafe fn declarations(this: *mut Self) -> *mut vector_Declaration_ptr { &raw mut (*this).declarations_ }

    #[inline]
    pub unsafe fn AddNode_AbstractTypeDeclaration(
        this: *mut Self,
        mut node: unique_ptr_AbstractTypeDeclaration,
    ) -> *mut AbstractTypeDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut AbstractTypeDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_e409(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_AssertStatement(
        this: *mut Self,
        mut node: unique_ptr_AssertStatement,
    ) -> *mut AssertStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut AssertStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_AssertStatement_2e96(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_AssignmentExpression(
        this: *mut Self,
        mut node: unique_ptr_AssignmentExpression,
    ) -> *mut AssignmentExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut AssignmentExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_caba(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_AssumeTypeImpossibleExpression(
        this: *mut Self,
        mut node: unique_ptr_AssumeTypeImpossibleExpression,
    ) -> *mut AssumeTypeImpossibleExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut AssumeTypeImpossibleExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_df00(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_BasicTypeExpression(
        this: *mut Self,
        mut node: unique_ptr_BasicTypeExpression,
    ) -> *mut BasicTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut BasicTypeExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ec0a(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_BitFieldStructDeclaration(
        this: *mut Self,
        mut node: unique_ptr_BitFieldStructDeclaration,
    ) -> *mut BitFieldStructDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut BitFieldStructDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_e141(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_BlockStatement(this: *mut Self, mut node: unique_ptr_BlockStatement) -> *mut BlockStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut BlockStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_BlockStatement_224d(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_BreakStatement(this: *mut Self, mut node: unique_ptr_BreakStatement) -> *mut BreakStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut BreakStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_BreakStatement_e206(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_CallExpression(this: *mut Self, mut node: unique_ptr_CallExpression) -> *mut CallExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut CallExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_CallExpression_73ef(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_CallMethodExpression(
        this: *mut Self,
        mut node: unique_ptr_CallMethodExpression,
    ) -> *mut CallMethodExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut CallMethodExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_1120(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ClassBody(this: *mut Self, mut node: unique_ptr_ClassBody) -> *mut ClassBody {
        let _node = rt::guard(&raw mut node);
        let result: *mut ClassBody = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ClassBody_971a(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ClassDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ClassDeclaration,
    ) -> *mut ClassDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ClassDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ClassDeclaration_c001(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ConditionalExpression(
        this: *mut Self,
        mut node: unique_ptr_ConditionalExpression,
    ) -> *mut ConditionalExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConditionalExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_a369(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ConstDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ConstDeclaration,
    ) -> *mut ConstDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConstDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ConstDeclaration_3c81(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ContinueStatement(
        this: *mut Self,
        mut node: unique_ptr_ContinueStatement,
    ) -> *mut ContinueStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ContinueStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_003a(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_CppIncludeDeclaration(
        this: *mut Self,
        mut node: unique_ptr_CppIncludeDeclaration,
    ) -> *mut CppIncludeDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut CppIncludeDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_7388(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_DebugStatement(this: *mut Self, mut node: unique_ptr_DebugStatement) -> *mut DebugStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut DebugStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_DebugStatement_8136(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_DereferenceExpression(
        this: *mut Self,
        mut node: unique_ptr_DereferenceExpression,
    ) -> *mut DereferenceExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut DereferenceExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_7a5f(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ElementAccessExpression(
        this: *mut Self,
        mut node: unique_ptr_ElementAccessExpression,
    ) -> *mut ElementAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ElementAccessExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_2f70(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ExpressionStatement(
        this: *mut Self,
        mut node: unique_ptr_ExpressionStatement,
    ) -> *mut ExpressionStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExpressionStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_762e(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ExternConstDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ExternConstDeclaration,
    ) -> *mut ExternConstDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExternConstDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_8d70(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ExternalBuiltinDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ExternalBuiltinDeclaration,
    ) -> *mut ExternalBuiltinDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExternalBuiltinDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_2573(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ExternalMacroDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ExternalMacroDeclaration,
    ) -> *mut ExternalMacroDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExternalMacroDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_4d9d(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ExternalRuntimeDeclaration(
        this: *mut Self,
        mut node: unique_ptr_ExternalRuntimeDeclaration,
    ) -> *mut ExternalRuntimeDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExternalRuntimeDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_497f(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_FieldAccessExpression(
        this: *mut Self,
        mut node: unique_ptr_FieldAccessExpression,
    ) -> *mut FieldAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FieldAccessExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_5835(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_FloatingPointLiteralExpression(
        this: *mut Self,
        mut node: unique_ptr_FloatingPointLiteralExpression,
    ) -> *mut FloatingPointLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FloatingPointLiteralExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_1714(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ForLoopStatement(
        this: *mut Self,
        mut node: unique_ptr_ForLoopStatement,
    ) -> *mut ForLoopStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ForLoopStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ForLoopStatement_34bd(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_FunctionTypeExpression(
        this: *mut Self,
        mut node: unique_ptr_FunctionTypeExpression,
    ) -> *mut FunctionTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FunctionTypeExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_5eb9(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_GenericCallableDeclaration(
        this: *mut Self,
        mut node: unique_ptr_GenericCallableDeclaration,
    ) -> *mut GenericCallableDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut GenericCallableDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_682e(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_GenericTypeDeclaration(
        this: *mut Self,
        mut node: unique_ptr_GenericTypeDeclaration,
    ) -> *mut GenericTypeDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut GenericTypeDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_2a16(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_GotoStatement(this: *mut Self, mut node: unique_ptr_GotoStatement) -> *mut GotoStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut GotoStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_GotoStatement_28da(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_Identifier(this: *mut Self, mut node: unique_ptr_Identifier) -> *mut Identifier {
        let _node = rt::guard(&raw mut node);
        let result: *mut Identifier = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_Identifier_a289(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IdentifierExpression(
        this: *mut Self,
        mut node: unique_ptr_IdentifierExpression,
    ) -> *mut IdentifierExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IdentifierExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_4b32(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IfStatement(this: *mut Self, mut node: unique_ptr_IfStatement) -> *mut IfStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut IfStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_IfStatement_1812(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IncrementDecrementExpression(
        this: *mut Self,
        mut node: unique_ptr_IncrementDecrementExpression,
    ) -> *mut IncrementDecrementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IncrementDecrementExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_e11c(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IntegerLiteralExpression(
        this: *mut Self,
        mut node: unique_ptr_IntegerLiteralExpression,
    ) -> *mut IntegerLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IntegerLiteralExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_75da(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IntrinsicCallExpression(
        this: *mut Self,
        mut node: unique_ptr_IntrinsicCallExpression,
    ) -> *mut IntrinsicCallExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IntrinsicCallExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_1643(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_IntrinsicDeclaration(
        this: *mut Self,
        mut node: unique_ptr_IntrinsicDeclaration,
    ) -> *mut IntrinsicDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut IntrinsicDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_c1c2(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_LogicalAndExpression(
        this: *mut Self,
        mut node: unique_ptr_LogicalAndExpression,
    ) -> *mut LogicalAndExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalAndExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_5668(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_LogicalOrExpression(
        this: *mut Self,
        mut node: unique_ptr_LogicalOrExpression,
    ) -> *mut LogicalOrExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalOrExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_beff(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_NamespaceDeclaration(
        this: *mut Self,
        mut node: unique_ptr_NamespaceDeclaration,
    ) -> *mut NamespaceDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut NamespaceDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_2843(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_NewExpression(this: *mut Self, mut node: unique_ptr_NewExpression) -> *mut NewExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut NewExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_NewExpression_d524(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_PrecomputedTypeExpression(
        this: *mut Self,
        mut node: unique_ptr_PrecomputedTypeExpression,
    ) -> *mut PrecomputedTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut PrecomputedTypeExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_1efc(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_ReturnStatement(
        this: *mut Self,
        mut node: unique_ptr_ReturnStatement,
    ) -> *mut ReturnStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ReturnStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ReturnStatement_87f0(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_SpecializationDeclaration(
        this: *mut Self,
        mut node: unique_ptr_SpecializationDeclaration,
    ) -> *mut SpecializationDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut SpecializationDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_decc(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_SpreadExpression(
        this: *mut Self,
        mut node: unique_ptr_SpreadExpression,
    ) -> *mut SpreadExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut SpreadExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_SpreadExpression_bd1f(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_StatementExpression(
        this: *mut Self,
        mut node: unique_ptr_StatementExpression,
    ) -> *mut StatementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StatementExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_7821(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_StringLiteralExpression(
        this: *mut Self,
        mut node: unique_ptr_StringLiteralExpression,
    ) -> *mut StringLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StringLiteralExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_3c84(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_StructDeclaration(
        this: *mut Self,
        mut node: unique_ptr_StructDeclaration,
    ) -> *mut StructDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut StructDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_eecd(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_StructExpression(
        this: *mut Self,
        mut node: unique_ptr_StructExpression,
    ) -> *mut StructExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StructExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_StructExpression_6cb8(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TailCallStatement(
        this: *mut Self,
        mut node: unique_ptr_TailCallStatement,
    ) -> *mut TailCallStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut TailCallStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_fe7a(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TorqueBuiltinDeclaration(
        this: *mut Self,
        mut node: unique_ptr_TorqueBuiltinDeclaration,
    ) -> *mut TorqueBuiltinDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut TorqueBuiltinDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_9bf8(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TorqueMacroDeclaration(
        this: *mut Self,
        mut node: unique_ptr_TorqueMacroDeclaration,
    ) -> *mut TorqueMacroDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut TorqueMacroDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_7fa2(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TryHandler(this: *mut Self, mut node: unique_ptr_TryHandler) -> *mut TryHandler {
        let _node = rt::guard(&raw mut node);
        let result: *mut TryHandler = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_TryHandler_a2e3(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TryLabelExpression(
        this: *mut Self,
        mut node: unique_ptr_TryLabelExpression,
    ) -> *mut TryLabelExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut TryLabelExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_ca9a(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_TypeAliasDeclaration(
        this: *mut Self,
        mut node: unique_ptr_TypeAliasDeclaration,
    ) -> *mut TypeAliasDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut TypeAliasDeclaration = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_d6e2(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_UnionTypeExpression(
        this: *mut Self,
        mut node: unique_ptr_UnionTypeExpression,
    ) -> *mut UnionTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut UnionTypeExpression = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_2807(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_VarDeclarationStatement(
        this: *mut Self,
        mut node: unique_ptr_VarDeclarationStatement,
    ) -> *mut VarDeclarationStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut VarDeclarationStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_f062(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn AddNode_WhileStatement(this: *mut Self, mut node: unique_ptr_WhileStatement) -> *mut WhileStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut WhileStatement = node.get();
        vector_unique_ptr_AstNode::push_back(
            &raw mut (*this).nodes_,
            &mut rt::scoped(unique_ptr_AstNode::new_WhileStatement_8cfd(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn DeclareImportForCurrentFile(this: *mut Self, import_id: SourceId) {
        set_SourceId::__Cr_insert_SourceId_ref_5ea2a(
            map_SourceId_set_SourceId::op_index(
                &raw mut (*this).declared_imports_,
                &raw const (*ContextualVariable_e4cb::Get()).source,
            ),
            &raw const import_id,
        );
    }

    #[inline]
    pub unsafe fn AddEnumDescription(this: *mut Self, description: *mut EnumDescription) {
        let mut name = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut name, &raw const (*description).name);
        let _name = rt::guard(&raw mut name);
        vector_EnumDescription::push_back(&raw mut (*this).enum_descriptions_, description);
    }

    #[inline]
    pub unsafe fn EnumDescriptions(this: *mut Self) -> *mut vector_EnumDescription {
        &raw mut (*this).enum_descriptions_
    }
}

pub static kThisParameterName: rt::Const<*const i8> = rt::Const::new(c"this".as_ptr());

pub static Identifier_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10IdentifierE", AstNode_TYPE_INFO.p()));

// A Identifier is a string with a SourcePosition attached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: AstNode,
    pub value: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier_vtable {
    pub destroy: unsafe fn(*mut Identifier),
    pub delete: unsafe fn(*mut Identifier),
}

pub static Identifier_VTABLE: rt::Const<(rt::VTable<Identifier_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: Identifier_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: Identifier_vtable {
        destroy: Identifier::dtor,
        delete: |p0| unsafe {
            Identifier::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Identifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Identifier_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).value);
        AstNode::dtor(this as *mut AstNode);
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kIdentifier;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pos: SourcePosition, identifier: *mut string) {
        *(this as *mut AstNode) = AstNode::new(Self::kKind, pos);
        (*this).base.vptr = &raw const Identifier_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value, identifier);
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, id: *mut Identifier) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(os, &raw const (*id).value)
}

pub static IdentifierExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IdentifierExpressionE",
        LocationExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpression {
    pub base: LocationExpression,
    pub namespace_qualification: vector_string,
    pub name: *mut Identifier,
    pub generic_arguments: vector_TypeExpression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpression_vtable {
    pub destroy: unsafe fn(*mut IdentifierExpression),
    pub delete: unsafe fn(*mut IdentifierExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut IdentifierExpression, *mut __Cr_function_fn_083e4),
}

impl rt::Destroy for IdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentifierExpression) { IdentifierExpression::dtor(this) }
}

pub static IdentifierExpression_VTABLE: rt::Const<(rt::VTable<IdentifierExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IdentifierExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IdentifierExpression_vtable {
            destroy: IdentifierExpression::dtor,
            delete: |p0| unsafe {
                IdentifierExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: IdentifierExpression::VisitAllSubExpressions,
        },
    },));

impl IdentifierExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const IdentifierExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeExpression_ptr::dtor(&raw mut (*this).generic_arguments);
        vector_string::__Cr_dtor_81355(&raw mut (*this).namespace_qualification);
        LocationExpression::dtor(this as *mut LocationExpression);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIdentifierExpression;

    #[inline]
    pub unsafe fn new_vector_string(
        pos: SourcePosition,
        namespace_qualification: *mut vector_string,
        name: *mut Identifier,
        args: *mut vector_TypeExpression_ptr,
    ) -> Self {
        let mut this = Self {
            base: LocationExpression::new(Self::kKind, pos),
            namespace_qualification: vector_string::__Cr_new_vector_string_ref_06d32(namespace_qualification),
            name,
            generic_arguments: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(args),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IdentifierExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier, args: *mut vector_TypeExpression_ptr) -> Self {
        Self::new_vector_string(
            pos,
            &mut rt::scoped(vector_string::__Cr_new_47bef()).0,
            name,
            &mut rt::scoped(vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(args)).0,
        )
    }

    #[inline]
    pub unsafe fn IsThis(this: *const Self) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(&raw const (*(*this).name).value, *kThisParameterName.p())
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static IntrinsicCallExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23IntrinsicCallExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpression {
    pub base: Expression,
    pub name: *mut Identifier,
    pub generic_arguments: vector_TypeExpression_ptr,
    pub arguments: vector_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpression_vtable {
    pub destroy: unsafe fn(*mut IntrinsicCallExpression),
    pub delete: unsafe fn(*mut IntrinsicCallExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut IntrinsicCallExpression, *mut __Cr_function_fn_083e4),
}

pub static IntrinsicCallExpression_VTABLE: rt::Const<(rt::VTable<IntrinsicCallExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IntrinsicCallExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntrinsicCallExpression_vtable {
            destroy: IntrinsicCallExpression::dtor,
            delete: |p0| unsafe {
                IntrinsicCallExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: IntrinsicCallExpression::VisitAllSubExpressions,
        },
    },));

impl IntrinsicCallExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const IntrinsicCallExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_Expression_ptr::dtor(&raw mut (*this).arguments);
        vector_TypeExpression_ptr::dtor(&raw mut (*this).generic_arguments);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIntrinsicCallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        generic_arguments: *mut vector_TypeExpression_ptr,
        arguments: *mut vector_Expression_ptr,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::kKind, pos),
            name,
            generic_arguments: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(generic_arguments),
            arguments: vector_Expression_ptr::new_vector_Expression_ptr_ref(arguments),
        };
        this.base.base.vptr = &raw const IntrinsicCallExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        for argument in rt::values(
            vector_Expression_ptr::begin(&raw mut (*this).arguments).__i_,
            vector_Expression_ptr::end(&raw mut (*this).arguments).__i_,
        ) {
            ((**(argument as *const *const Expression_vtable)).VisitAllSubExpressions)(
                argument,
                &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
            );
        }
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static CallMethodExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20CallMethodExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpression {
    pub base: Expression,
    pub target: *mut Expression,
    pub method: *mut IdentifierExpression,
    pub arguments: vector_Expression_ptr,
    pub labels: vector_Identifier_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpression_vtable {
    pub destroy: unsafe fn(*mut CallMethodExpression),
    pub delete: unsafe fn(*mut CallMethodExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut CallMethodExpression, *mut __Cr_function_fn_083e4),
}

pub static CallMethodExpression_VTABLE: rt::Const<(rt::VTable<CallMethodExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallMethodExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallMethodExpression_vtable {
            destroy: CallMethodExpression::dtor,
            delete: |p0| unsafe {
                CallMethodExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: CallMethodExpression::VisitAllSubExpressions,
        },
    },));

impl CallMethodExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallMethodExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_Identifier_ptr::dtor(&raw mut (*this).labels);
        vector_Expression_ptr::dtor(&raw mut (*this).arguments);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kCallMethodExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        target: *mut Expression,
        method: *mut IdentifierExpression,
        arguments: *mut vector_Expression_ptr,
        labels: *mut vector_Identifier_ptr,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::kKind, pos),
            target,
            method,
            arguments: vector_Expression_ptr::new_vector_Expression_ptr_ref(arguments),
            labels: vector_Identifier_ptr::new_vector_Identifier_ptr_ref(labels),
        };
        this.base.base.vptr = &raw const CallMethodExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).target as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).target,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        IdentifierExpression::VisitAllSubExpressions(
            (*this).method,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        for argument in rt::values(
            vector_Expression_ptr::begin(&raw mut (*this).arguments).__i_,
            vector_Expression_ptr::end(&raw mut (*this).arguments).__i_,
        ) {
            ((**(argument as *const *const Expression_vtable)).VisitAllSubExpressions)(
                argument,
                &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
            );
        }
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static CallExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14CallExpressionE", Expression_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    pub callee: *mut IdentifierExpression,
    pub arguments: vector_Expression_ptr,
    pub labels: vector_Identifier_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression_vtable {
    pub destroy: unsafe fn(*mut CallExpression),
    pub delete: unsafe fn(*mut CallExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut CallExpression, *mut __Cr_function_fn_083e4),
}

pub static CallExpression_VTABLE: rt::Const<(rt::VTable<CallExpression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CallExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CallExpression_vtable {
        destroy: CallExpression::dtor,
        delete: |p0| unsafe {
            CallExpression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitAllSubExpressions: CallExpression::VisitAllSubExpressions,
    },
},));

impl CallExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_Identifier_ptr::dtor(&raw mut (*this).labels);
        vector_Expression_ptr::dtor(&raw mut (*this).arguments);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kCallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        callee: *mut IdentifierExpression,
        arguments: *mut vector_Expression_ptr,
        labels: *mut vector_Identifier_ptr,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::kKind, pos),
            callee,
            arguments: vector_Expression_ptr::new_vector_Expression_ptr_ref(arguments),
            labels: vector_Identifier_ptr::new_vector_Identifier_ptr_ref(labels),
        };
        this.base.base.vptr = &raw const CallExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        IdentifierExpression::VisitAllSubExpressions(
            (*this).callee,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        for argument in rt::values(
            vector_Expression_ptr::begin(&raw mut (*this).arguments).__i_,
            vector_Expression_ptr::end(&raw mut (*this).arguments).__i_,
        ) {
            ((**(argument as *const *const Expression_vtable)).VisitAllSubExpressions)(
                argument,
                &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
            );
        }
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndExpression {
    pub name: *mut Identifier,
    pub expression: *mut Expression,
}

pub static StructExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16StructExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructExpression {
    pub base: Expression,
    pub type_: *mut TypeExpression,
    pub initializers: vector_NameAndExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructExpression_vtable {
    pub destroy: unsafe fn(*mut StructExpression),
    pub delete: unsafe fn(*mut StructExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut StructExpression, *mut __Cr_function_fn_083e4),
}

pub static StructExpression_VTABLE: rt::Const<(rt::VTable<StructExpression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: StructExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StructExpression_vtable {
        destroy: StructExpression::dtor,
        delete: |p0| unsafe {
            StructExpression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitAllSubExpressions: StructExpression::VisitAllSubExpressions,
    },
},));

impl StructExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const StructExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_NameAndExpression::dtor(&raw mut (*this).initializers);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kStructExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut vector_NameAndExpression,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::kKind, pos),
            type_,
            initializers: vector_NameAndExpression::new_vector_NameAndExpression_ref(initializers),
        };
        this.base.base.vptr = &raw const StructExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        for initializer in rt::each(
            vector_NameAndExpression::begin(&raw mut (*this).initializers).__i_,
            vector_NameAndExpression::end(&raw mut (*this).initializers).__i_,
        ) {
            ((**((*initializer).expression as *const *const Expression_vtable)).VisitAllSubExpressions)(
                (*initializer).expression,
                &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
            );
        }
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static LogicalOrExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19LogicalOrExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpression_vtable {
    pub destroy: unsafe fn(*mut LogicalOrExpression),
    pub delete: unsafe fn(*mut LogicalOrExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut LogicalOrExpression, *mut __Cr_function_fn_083e4),
}

pub static LogicalOrExpression_VTABLE: rt::Const<(rt::VTable<LogicalOrExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LogicalOrExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LogicalOrExpression_vtable {
            destroy: LogicalOrExpression::dtor,
            delete: |p0| unsafe {
                LogicalOrExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: LogicalOrExpression::VisitAllSubExpressions,
        },
    },));

impl LogicalOrExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kLogicalOrExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), left, right };
        this.base.base.vptr = &raw const LogicalOrExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).left as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).left,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).right as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).right,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static LogicalAndExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20LogicalAndExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpression_vtable {
    pub destroy: unsafe fn(*mut LogicalAndExpression),
    pub delete: unsafe fn(*mut LogicalAndExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut LogicalAndExpression, *mut __Cr_function_fn_083e4),
}

pub static LogicalAndExpression_VTABLE: rt::Const<(rt::VTable<LogicalAndExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LogicalAndExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LogicalAndExpression_vtable {
            destroy: LogicalAndExpression::dtor,
            delete: |p0| unsafe {
                LogicalAndExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: LogicalAndExpression::VisitAllSubExpressions,
        },
    },));

impl LogicalAndExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kLogicalAndExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), left, right };
        this.base.base.vptr = &raw const LogicalAndExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).left as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).left,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).right as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).right,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static SpreadExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16SpreadExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpression {
    pub base: Expression,
    pub spreadee: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpression_vtable {
    pub destroy: unsafe fn(*mut SpreadExpression),
    pub delete: unsafe fn(*mut SpreadExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut SpreadExpression, *mut __Cr_function_fn_083e4),
}

pub static SpreadExpression_VTABLE: rt::Const<(rt::VTable<SpreadExpression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: SpreadExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: SpreadExpression_vtable {
        destroy: SpreadExpression::dtor,
        delete: |p0| unsafe {
            SpreadExpression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitAllSubExpressions: SpreadExpression::VisitAllSubExpressions,
    },
},));

impl SpreadExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kSpreadExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, spreadee: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), spreadee };
        this.base.base.vptr = &raw const SpreadExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).spreadee as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).spreadee,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static ConditionalExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21ConditionalExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub condition: *mut Expression,
    pub if_true: *mut Expression,
    pub if_false: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression_vtable {
    pub destroy: unsafe fn(*mut ConditionalExpression),
    pub delete: unsafe fn(*mut ConditionalExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut ConditionalExpression, *mut __Cr_function_fn_083e4),
}

pub static ConditionalExpression_VTABLE: rt::Const<(rt::VTable<ConditionalExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ConditionalExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ConditionalExpression_vtable {
            destroy: ConditionalExpression::dtor,
            delete: |p0| unsafe {
                ConditionalExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: ConditionalExpression::VisitAllSubExpressions,
        },
    },));

impl ConditionalExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kConditionalExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        condition: *mut Expression,
        if_true: *mut Expression,
        if_false: *mut Expression,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), condition, if_true, if_false };
        this.base.base.vptr = &raw const ConditionalExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).condition as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).condition,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).if_true as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).if_true,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).if_false as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).if_false,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static StringLiteralExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23StringLiteralExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpression {
    pub base: Expression,
    pub literal: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpression_vtable {
    pub destroy: unsafe fn(*mut StringLiteralExpression),
    pub delete: unsafe fn(*mut StringLiteralExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut StringLiteralExpression, *mut __Cr_function_fn_083e4),
}

pub static StringLiteralExpression_VTABLE: rt::Const<(rt::VTable<StringLiteralExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StringLiteralExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StringLiteralExpression_vtable {
            destroy: StringLiteralExpression::dtor,
            delete: |p0| unsafe {
                StringLiteralExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: StringLiteralExpression::VisitAllSubExpressions,
        },
    },));

impl StringLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const StringLiteralExpression_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).literal);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kStringLiteralExpression;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pos: SourcePosition, literal: *mut string) {
        *(this as *mut Expression) = Expression::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const StringLiteralExpression_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).literal, literal);
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static IntegerLiteralExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24IntegerLiteralExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpression {
    pub base: Expression,
    pub value: IntegerLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpression_vtable {
    pub destroy: unsafe fn(*mut IntegerLiteralExpression),
    pub delete: unsafe fn(*mut IntegerLiteralExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut IntegerLiteralExpression, *mut __Cr_function_fn_083e4),
}

pub static IntegerLiteralExpression_VTABLE: rt::Const<(rt::VTable<IntegerLiteralExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IntegerLiteralExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntegerLiteralExpression_vtable {
            destroy: IntegerLiteralExpression::dtor,
            delete: |p0| unsafe {
                IntegerLiteralExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: IntegerLiteralExpression::VisitAllSubExpressions,
        },
    },));

impl IntegerLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIntegerLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: IntegerLiteral) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), value };
        this.base.base.vptr = &raw const IntegerLiteralExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static FloatingPointLiteralExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30FloatingPointLiteralExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpression {
    pub base: Expression,
    pub value: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpression_vtable {
    pub destroy: unsafe fn(*mut FloatingPointLiteralExpression),
    pub delete: unsafe fn(*mut FloatingPointLiteralExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut FloatingPointLiteralExpression, *mut __Cr_function_fn_083e4),
}

pub static FloatingPointLiteralExpression_VTABLE: rt::Const<(rt::VTable<FloatingPointLiteralExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FloatingPointLiteralExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FloatingPointLiteralExpression_vtable {
            destroy: FloatingPointLiteralExpression::dtor,
            delete: |p0| unsafe {
                FloatingPointLiteralExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: FloatingPointLiteralExpression::VisitAllSubExpressions,
        },
    },));

impl FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kFloatingPointLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: f64) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), value };
        this.base.base.vptr = &raw const FloatingPointLiteralExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static ElementAccessExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23ElementAccessExpressionE",
        LocationExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpression {
    pub base: LocationExpression,
    pub array: *mut Expression,
    pub index: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpression_vtable {
    pub destroy: unsafe fn(*mut ElementAccessExpression),
    pub delete: unsafe fn(*mut ElementAccessExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut ElementAccessExpression, *mut __Cr_function_fn_083e4),
}

pub static ElementAccessExpression_VTABLE: rt::Const<(rt::VTable<ElementAccessExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ElementAccessExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ElementAccessExpression_vtable {
            destroy: ElementAccessExpression::dtor,
            delete: |p0| unsafe {
                ElementAccessExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: ElementAccessExpression::VisitAllSubExpressions,
        },
    },));

impl ElementAccessExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocationExpression::dtor(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kElementAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, array: *mut Expression, index: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::kKind, pos), array, index };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ElementAccessExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).array as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).array,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).index as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).index,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, &raw mut (*this).base.base);
    }
}

pub static FieldAccessExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21FieldAccessExpressionE",
        LocationExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpression {
    pub base: LocationExpression,
    pub object: *mut Expression,
    pub field: *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpression_vtable {
    pub destroy: unsafe fn(*mut FieldAccessExpression),
    pub delete: unsafe fn(*mut FieldAccessExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut FieldAccessExpression, *mut __Cr_function_fn_083e4),
}

pub static FieldAccessExpression_VTABLE: rt::Const<(rt::VTable<FieldAccessExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FieldAccessExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FieldAccessExpression_vtable {
            destroy: FieldAccessExpression::dtor,
            delete: |p0| unsafe {
                FieldAccessExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: FieldAccessExpression::VisitAllSubExpressions,
        },
    },));

impl FieldAccessExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocationExpression::dtor(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kFieldAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, object: *mut Expression, field: *mut Identifier) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::kKind, pos), object, field };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const FieldAccessExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).object as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).object,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, &raw mut (*this).base.base);
    }
}

pub static DereferenceExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21DereferenceExpressionE",
        LocationExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpression {
    pub base: LocationExpression,
    pub reference: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpression_vtable {
    pub destroy: unsafe fn(*mut DereferenceExpression),
    pub delete: unsafe fn(*mut DereferenceExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut DereferenceExpression, *mut __Cr_function_fn_083e4),
}

pub static DereferenceExpression_VTABLE: rt::Const<(rt::VTable<DereferenceExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DereferenceExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DereferenceExpression_vtable {
            destroy: DereferenceExpression::dtor,
            delete: |p0| unsafe {
                DereferenceExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: DereferenceExpression::VisitAllSubExpressions,
        },
    },));

impl DereferenceExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocationExpression::dtor(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kDereferenceExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, reference: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::kKind, pos), reference };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const DereferenceExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).reference as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).reference,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, &raw mut (*this).base.base);
    }
}

pub static AssignmentExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20AssignmentExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub location: *mut Expression,
    pub op: optional_string,
    pub value: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression_vtable {
    pub destroy: unsafe fn(*mut AssignmentExpression),
    pub delete: unsafe fn(*mut AssignmentExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut AssignmentExpression, *mut __Cr_function_fn_083e4),
}

impl rt::Destroy for AssignmentExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssignmentExpression) { AssignmentExpression::dtor(this) }
}

pub static AssignmentExpression_VTABLE: rt::Const<(rt::VTable<AssignmentExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: AssignmentExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AssignmentExpression_vtable {
            destroy: AssignmentExpression::dtor,
            delete: |p0| unsafe {
                AssignmentExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: AssignmentExpression::VisitAllSubExpressions,
        },
    },));

impl AssignmentExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const AssignmentExpression_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).op);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kAssignmentExpression;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, pos: SourcePosition, location: *mut Expression, value: *mut Expression) {
        Self::ctor_optional_string(
            this,
            pos,
            location,
            &mut rt::scoped(optional_string::__Cr_new_nullopt_t_8e6df(nullopt)).0,
            value,
        );
    }

    #[inline]
    pub unsafe fn ctor_optional_string(
        this: *mut Self,
        pos: SourcePosition,
        location: *mut Expression,
        op: *mut optional_string,
        value: *mut Expression,
    ) {
        *(this as *mut Expression) = Expression::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const AssignmentExpression_VTABLE.0.0.slots as *const rt::Table;
        (*this).location = location;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).op, op);
        (*this).value = value;
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).location as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).location,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        ((**((*this).value as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).value,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub type IncrementDecrementOperator = i32;
pub mod increment_decrement_operator {
    pub const kIncrement: i32 = 0;
    pub const kDecrement: i32 = 1;
}

pub static IncrementDecrementExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque28IncrementDecrementExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementDecrementExpression {
    pub base: Expression,
    pub location: *mut Expression,
    pub op: IncrementDecrementOperator,
    pub postfix: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementDecrementExpression_vtable {
    pub destroy: unsafe fn(*mut IncrementDecrementExpression),
    pub delete: unsafe fn(*mut IncrementDecrementExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut IncrementDecrementExpression, *mut __Cr_function_fn_083e4),
}

pub static IncrementDecrementExpression_VTABLE: rt::Const<(rt::VTable<IncrementDecrementExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IncrementDecrementExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IncrementDecrementExpression_vtable {
            destroy: IncrementDecrementExpression::dtor,
            delete: |p0| unsafe {
                IncrementDecrementExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: IncrementDecrementExpression::VisitAllSubExpressions,
        },
    },));

impl IncrementDecrementExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIncrementDecrementExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        location: *mut Expression,
        op: IncrementDecrementOperator,
        postfix: bool,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), location, op, postfix };
        this.base.base.vptr = &raw const IncrementDecrementExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).location as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).location,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static AssumeTypeImpossibleExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30AssumeTypeImpossibleExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

// This expression is only used in the desugaring of typeswitch, and it allows
// to bake in the static information that certain types are impossible at a
// certain position in the control flow.
// The result type is the type of {expression} minus the provided type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumeTypeImpossibleExpression {
    pub base: Expression,
    pub excluded_type: *mut TypeExpression,
    pub expression: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumeTypeImpossibleExpression_vtable {
    pub destroy: unsafe fn(*mut AssumeTypeImpossibleExpression),
    pub delete: unsafe fn(*mut AssumeTypeImpossibleExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut AssumeTypeImpossibleExpression, *mut __Cr_function_fn_083e4),
}

pub static AssumeTypeImpossibleExpression_VTABLE: rt::Const<(rt::VTable<AssumeTypeImpossibleExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: AssumeTypeImpossibleExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AssumeTypeImpossibleExpression_vtable {
            destroy: AssumeTypeImpossibleExpression::dtor,
            delete: |p0| unsafe {
                AssumeTypeImpossibleExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: AssumeTypeImpossibleExpression::VisitAllSubExpressions,
        },
    },));

impl AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kAssumeTypeImpossibleExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, excluded_type: *mut TypeExpression, expression: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), excluded_type, expression };
        this.base.base.vptr = &raw const AssumeTypeImpossibleExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        ((**((*this).expression as *const *const Expression_vtable)).VisitAllSubExpressions)(
            (*this).expression,
            &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
        );
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub static NewExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13NewExpressionE", Expression_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub type_: *mut TypeExpression,
    pub initializers: vector_NameAndExpression,
    pub clear_padding: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression_vtable {
    pub destroy: unsafe fn(*mut NewExpression),
    pub delete: unsafe fn(*mut NewExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut NewExpression, *mut __Cr_function_fn_083e4),
}

pub static NewExpression_VTABLE: rt::Const<(rt::VTable<NewExpression_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NewExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NewExpression_vtable {
        destroy: NewExpression::dtor,
        delete: |p0| unsafe {
            NewExpression::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitAllSubExpressions: NewExpression::VisitAllSubExpressions,
    },
},));

impl NewExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const NewExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_NameAndExpression::dtor(&raw mut (*this).initializers);
        Expression::dtor(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kNewExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut vector_NameAndExpression,
        clear_padding: bool,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::kKind, pos),
            type_,
            initializers: vector_NameAndExpression::new_vector_NameAndExpression_ref(initializers),
            clear_padding,
        };
        this.base.base.vptr = &raw const NewExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn VisitAllSubExpressions(this: *mut Self, callback: *mut __Cr_function_fn_083e4) {
        for initializer in rt::each(
            vector_NameAndExpression::begin(&raw mut (*this).initializers).__i_,
            vector_NameAndExpression::end(&raw mut (*this).initializers).__i_,
        ) {
            ((**((*initializer).expression as *const *const Expression_vtable)).VisitAllSubExpressions)(
                (*initializer).expression,
                &mut rt::scoped(__Cr_function_fn_083e4::new(callback)).0,
            );
        }
        __Cr_function_fn_083e4::call(callback, this as *mut Expression);
    }
}

pub type ImplicitKind = i32;
pub mod implicit_kind {
    pub const kNoImplicit: i32 = 0;
    pub const kJSImplicit: i32 = 1;
    pub const kImplicit: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterList {
    pub names: vector_Identifier_ptr,
    pub types: vector_TypeExpression_ptr,
    pub implicit_kind: ImplicitKind,
    pub implicit_kind_pos: SourcePosition,
    pub implicit_count: usize,
    pub has_varargs: bool,
    pub arguments_variable: string,
}

impl rt::Destroy for ParameterList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterList) { ParameterList::dtor(this) }
}

impl ParameterList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).names = vector_Identifier_ptr::new();
        (*this).types = vector_TypeExpression_ptr::new();
        (*this).implicit_kind = implicit_kind::kNoImplicit;
        (*this).implicit_kind_pos = SourcePosition::Invalid();
        (*this).implicit_count = 0;
        (*this).has_varargs = false;
        string::ctor_0(&raw mut (*this).arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn torque_ctor_ParameterList_ref_35f6c(this: *mut Self, p1: *const Self) {
        vector_Identifier_ptr::ctor(&raw mut (*this).names, &raw const (*p1).names);
        vector_TypeExpression_ptr::ctor(&raw mut (*this).types, &raw const (*p1).types);
        (*this).implicit_kind = (*p1).implicit_kind;
        (*this).implicit_kind_pos = (*p1).implicit_kind_pos;
        (*this).implicit_count = (*p1).implicit_count;
        (*this).has_varargs = (*p1).has_varargs;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).arguments_variable, &raw const (*p1).arguments_variable);
    }

    #[inline]
    pub unsafe fn torque_ctor_ParameterList_ref_52ac9(this: *mut Self, p1: *mut Self) {
        (*this).names = vector_Identifier_ptr::new_vector_Identifier_ptr_ref(&raw mut (*p1).names);
        (*this).types = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(&raw mut (*p1).types);
        (*this).implicit_kind = (*p1).implicit_kind;
        (*this).implicit_kind_pos = (*p1).implicit_kind_pos;
        (*this).implicit_count = (*p1).implicit_count;
        (*this).has_varargs = (*p1).has_varargs;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).arguments_variable, &raw mut (*p1).arguments_variable);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).arguments_variable);
        vector_TypeExpression_ptr::dtor(&raw mut (*this).types);
        vector_Identifier_ptr::dtor(&raw mut (*this).names);
    }

    #[inline]
    pub unsafe fn Empty(ret: *mut Self) {
        {
            (*ret).names = vector_Identifier_ptr::new();
            (*ret).types = vector_TypeExpression_ptr::new();
            (*ret).implicit_kind = implicit_kind::kNoImplicit;
            (*ret).implicit_kind_pos = SourcePosition::Invalid();
            (*ret).implicit_count = 0;
            (*ret).has_varargs = false;
            string::ctor_0(&raw mut (*ret).arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        }
    }
}

pub static BasicTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19BasicTypeExpressionE",
        TypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpression {
    pub base: TypeExpression,
    pub namespace_qualification: vector_string,
    pub is_constexpr: bool,
    pub name: *mut Identifier,
    pub generic_arguments: vector_TypeExpression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpression_vtable {
    pub destroy: unsafe fn(*mut BasicTypeExpression),
    pub delete: unsafe fn(*mut BasicTypeExpression),
}

impl rt::Destroy for BasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTypeExpression) { BasicTypeExpression::dtor(this) }
}

pub static BasicTypeExpression_VTABLE: rt::Const<(rt::VTable<BasicTypeExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BasicTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BasicTypeExpression_vtable {
            destroy: BasicTypeExpression::dtor,
            delete: |p0| unsafe {
                BasicTypeExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BasicTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const BasicTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeExpression_ptr::dtor(&raw mut (*this).generic_arguments);
        vector_string::__Cr_dtor_81355(&raw mut (*this).namespace_qualification);
        TypeExpression::dtor(this as *mut TypeExpression);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kBasicTypeExpression;

    #[inline]
    pub unsafe fn new_vector_string(
        pos: SourcePosition,
        namespace_qualification: *mut vector_string,
        name: *mut Identifier,
        generic_arguments: *mut vector_TypeExpression_ptr,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::kKind, pos),
            namespace_qualification: vector_string::__Cr_new_vector_string_ref_06d32(namespace_qualification),
            is_constexpr: IsConstexprName(string::to_string_view(&raw const (*name).value)),
            name,
            generic_arguments: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(generic_arguments),
        };
        this.base.base.vptr = &raw const BasicTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier) -> Self {
        Self::new_vector_string(
            pos,
            &mut rt::scoped(vector_string::__Cr_new_47bef()).0,
            name,
            &mut rt::scoped(vector_TypeExpression_ptr::new()).0,
        )
    }
}

pub static FunctionTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22FunctionTypeExpressionE",
        TypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpression {
    pub base: TypeExpression,
    pub parameters: vector_TypeExpression_ptr,
    pub return_type: *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpression_vtable {
    pub destroy: unsafe fn(*mut FunctionTypeExpression),
    pub delete: unsafe fn(*mut FunctionTypeExpression),
}

pub static FunctionTypeExpression_VTABLE: rt::Const<(rt::VTable<FunctionTypeExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FunctionTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FunctionTypeExpression_vtable {
            destroy: FunctionTypeExpression::dtor,
            delete: |p0| unsafe {
                FunctionTypeExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl FunctionTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FunctionTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeExpression_ptr::dtor(&raw mut (*this).parameters);
        TypeExpression::dtor(this as *mut TypeExpression);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kFunctionTypeExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        parameters: *mut vector_TypeExpression_ptr,
        return_type: *mut TypeExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::kKind, pos),
            parameters: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(parameters),
            return_type,
        };
        this.base.base.vptr = &raw const FunctionTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static PrecomputedTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25PrecomputedTypeExpressionE",
        TypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpression {
    pub base: TypeExpression,
    pub type_: *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpression_vtable {
    pub destroy: unsafe fn(*mut PrecomputedTypeExpression),
    pub delete: unsafe fn(*mut PrecomputedTypeExpression),
}

pub static PrecomputedTypeExpression_VTABLE: rt::Const<(rt::VTable<PrecomputedTypeExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PrecomputedTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PrecomputedTypeExpression_vtable {
            destroy: PrecomputedTypeExpression::dtor,
            delete: |p0| unsafe {
                PrecomputedTypeExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypeExpression::dtor(this as *mut TypeExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kPrecomputedTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, type_: *const Type) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::kKind, pos), type_ };
        this.base.base.vptr = &raw const PrecomputedTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static UnionTypeExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19UnionTypeExpressionE",
        TypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpression {
    pub base: TypeExpression,
    pub a: *mut TypeExpression,
    pub b: *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpression_vtable {
    pub destroy: unsafe fn(*mut UnionTypeExpression),
    pub delete: unsafe fn(*mut UnionTypeExpression),
}

pub static UnionTypeExpression_VTABLE: rt::Const<(rt::VTable<UnionTypeExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: UnionTypeExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: UnionTypeExpression_vtable {
            destroy: UnionTypeExpression::dtor,
            delete: |p0| unsafe {
                UnionTypeExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl UnionTypeExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypeExpression::dtor(this as *mut TypeExpression); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kUnionTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, a: *mut TypeExpression, b: *mut TypeExpression) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::kKind, pos), a, b };
        this.base.base.vptr = &raw const UnionTypeExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ExpressionStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19ExpressionStatementE",
        Statement_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement_vtable {
    pub destroy: unsafe fn(*mut ExpressionStatement),
    pub delete: unsafe fn(*mut ExpressionStatement),
}

pub static ExpressionStatement_VTABLE: rt::Const<(rt::VTable<ExpressionStatement_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ExpressionStatement_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExpressionStatement_vtable {
            destroy: ExpressionStatement::dtor,
            delete: |p0| unsafe {
                ExpressionStatement::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExpressionStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kExpressionStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, expression: *mut Expression) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), expression };
        this.base.base.vptr = &raw const ExpressionStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static IfStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11IfStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub condition: *mut Expression,
    pub is_constexpr: bool,
    pub if_true: *mut Statement,
    pub if_false: optional_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement_vtable {
    pub destroy: unsafe fn(*mut IfStatement),
    pub delete: unsafe fn(*mut IfStatement),
}

pub static IfStatement_VTABLE: rt::Const<(rt::VTable<IfStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IfStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: IfStatement_vtable {
        destroy: IfStatement::dtor,
        delete: |p0| unsafe {
            IfStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl IfStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIfStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        is_constexpr: bool,
        condition: *mut Expression,
        if_true: *mut Statement,
        if_false: optional_Statement_ptr,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), condition, is_constexpr, if_true, if_false };
        this.base.base.vptr = &raw const IfStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static WhileStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14WhileStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub condition: *mut Expression,
    pub body: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement_vtable {
    pub destroy: unsafe fn(*mut WhileStatement),
    pub delete: unsafe fn(*mut WhileStatement),
}

pub static WhileStatement_VTABLE: rt::Const<(rt::VTable<WhileStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: WhileStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: WhileStatement_vtable {
        destroy: WhileStatement::dtor,
        delete: |p0| unsafe {
            WhileStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl WhileStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kWhileStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, condition: *mut Expression, body: *mut Statement) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), condition, body };
        this.base.base.vptr = &raw const WhileStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchCase {
    pub pos: SourcePosition,
    pub name: optional_Identifier_ptr,
    pub type_: *mut TypeExpression,
    pub block: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchStatement {
    pub base: Statement,
    pub expr: *mut Expression,
    pub cases: vector_TypeswitchCase,
}

impl TypeswitchStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }
}

pub static ReturnStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15ReturnStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    pub value: optional_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement_vtable {
    pub destroy: unsafe fn(*mut ReturnStatement),
    pub delete: unsafe fn(*mut ReturnStatement),
}

pub static ReturnStatement_VTABLE: rt::Const<(rt::VTable<ReturnStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ReturnStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ReturnStatement_vtable {
        destroy: ReturnStatement::dtor,
        delete: |p0| unsafe {
            ReturnStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ReturnStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kReturnStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: optional_Expression_ptr) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), value };
        this.base.base.vptr = &raw const ReturnStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static DebugStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14DebugStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatement {
    pub base: Statement,
    pub kind: DebugStatement_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatement_vtable {
    pub destroy: unsafe fn(*mut DebugStatement),
    pub delete: unsafe fn(*mut DebugStatement),
}

pub static DebugStatement_VTABLE: rt::Const<(rt::VTable<DebugStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DebugStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DebugStatement_vtable {
        destroy: DebugStatement::dtor,
        delete: |p0| unsafe {
            DebugStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl DebugStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kDebugStatement;
}

pub type DebugStatement_Kind = i32;
pub mod debug_statement_kind {
    pub const kUnreachable: i32 = 0;
    pub const kDebug: i32 = 1;
}

impl DebugStatement {
    #[inline]
    pub unsafe fn new(pos: SourcePosition, kind: DebugStatement_Kind) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), kind };
        this.base.base.vptr = &raw const DebugStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static AssertStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15AssertStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatement {
    pub base: Statement,
    pub kind: AssertStatement_AssertKind,
    pub expression: *mut Expression,
    pub source: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatement_vtable {
    pub destroy: unsafe fn(*mut AssertStatement),
    pub delete: unsafe fn(*mut AssertStatement),
}

pub static AssertStatement_VTABLE: rt::Const<(rt::VTable<AssertStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AssertStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AssertStatement_vtable {
        destroy: AssertStatement::dtor,
        delete: |p0| unsafe {
            AssertStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl AssertStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const AssertStatement_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).source);
        Statement::dtor(this as *mut Statement);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kAssertStatement;
}

pub type AssertStatement_AssertKind = i32;
pub mod assert_statement_assert_kind {
    pub const kDcheck: i32 = 0;
    pub const kCheck: i32 = 1;
    pub const kSbxCheck: i32 = 2;
    pub const kStaticAssert: i32 = 3;
}

impl AssertStatement {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        kind: AssertStatement_AssertKind,
        expression: *mut Expression,
        source: *mut string,
    ) {
        *(this as *mut Statement) = Statement::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const AssertStatement_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = kind;
        (*this).expression = expression;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).source, source);
    }
}

pub static TailCallStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17TailCallStatementE",
        Statement_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatement {
    pub base: Statement,
    pub call: *mut CallExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatement_vtable {
    pub destroy: unsafe fn(*mut TailCallStatement),
    pub delete: unsafe fn(*mut TailCallStatement),
}

pub static TailCallStatement_VTABLE: rt::Const<(rt::VTable<TailCallStatement_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TailCallStatement_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TailCallStatement_vtable {
            destroy: TailCallStatement::dtor,
            delete: |p0| unsafe {
                TailCallStatement::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TailCallStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kTailCallStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, call: *mut CallExpression) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), call };
        this.base.base.vptr = &raw const TailCallStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static VarDeclarationStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23VarDeclarationStatementE",
        Statement_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VarDeclarationStatement {
    pub base: Statement,
    pub const_qualified: bool,
    pub name: *mut Identifier,
    pub type_: optional_TypeExpression_ptr,
    pub initializer: optional_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VarDeclarationStatement_vtable {
    pub destroy: unsafe fn(*mut VarDeclarationStatement),
    pub delete: unsafe fn(*mut VarDeclarationStatement),
}

pub static VarDeclarationStatement_VTABLE: rt::Const<(rt::VTable<VarDeclarationStatement_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: VarDeclarationStatement_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: VarDeclarationStatement_vtable {
            destroy: VarDeclarationStatement::dtor,
            delete: |p0| unsafe {
                VarDeclarationStatement::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl VarDeclarationStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kVarDeclarationStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        const_qualified: bool,
        name: *mut Identifier,
        type_: optional_TypeExpression_ptr,
        initializer: optional_Expression_ptr,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos), const_qualified, name, type_, initializer };
        this.base.base.vptr = &raw const VarDeclarationStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BreakStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14BreakStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement_vtable {
    pub destroy: unsafe fn(*mut BreakStatement),
    pub delete: unsafe fn(*mut BreakStatement),
}

pub static BreakStatement_VTABLE: rt::Const<(rt::VTable<BreakStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BreakStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BreakStatement_vtable {
        destroy: BreakStatement::dtor,
        delete: |p0| unsafe {
            BreakStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BreakStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kBreakStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos) };
        this.base.base.vptr = &raw const BreakStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ContinueStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ContinueStatementE",
        Statement_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement_vtable {
    pub destroy: unsafe fn(*mut ContinueStatement),
    pub delete: unsafe fn(*mut ContinueStatement),
}

pub static ContinueStatement_VTABLE: rt::Const<(rt::VTable<ContinueStatement_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ContinueStatement_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ContinueStatement_vtable {
            destroy: ContinueStatement::dtor,
            delete: |p0| unsafe {
                ContinueStatement::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ContinueStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kContinueStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::kKind, pos) };
        this.base.base.vptr = &raw const ContinueStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GotoStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13GotoStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatement {
    pub base: Statement,
    pub label: *mut Identifier,
    pub arguments: vector_Expression_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatement_vtable {
    pub destroy: unsafe fn(*mut GotoStatement),
    pub delete: unsafe fn(*mut GotoStatement),
}

pub static GotoStatement_VTABLE: rt::Const<(rt::VTable<GotoStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GotoStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GotoStatement_vtable {
        destroy: GotoStatement::dtor,
        delete: |p0| unsafe {
            GotoStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl GotoStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const GotoStatement_VTABLE.0.0.slots as *const rt::Table;
        vector_Expression_ptr::dtor(&raw mut (*this).arguments);
        Statement::dtor(this as *mut Statement);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kGotoStatement;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        label: *mut Identifier,
        arguments: *const vector_Expression_ptr,
    ) {
        *(this as *mut Statement) = Statement::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const GotoStatement_VTABLE.0.0.slots as *const rt::Table;
        (*this).label = label;
        vector_Expression_ptr::ctor(&raw mut (*this).arguments, arguments);
    }
}

pub static ForLoopStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque16ForLoopStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatement {
    pub base: Statement,
    pub var_declaration: optional_VarDeclarationStatement_ptr,
    pub test: optional_Expression_ptr,
    pub action: optional_Statement_ptr,
    pub body: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatement_vtable {
    pub destroy: unsafe fn(*mut ForLoopStatement),
    pub delete: unsafe fn(*mut ForLoopStatement),
}

pub static ForLoopStatement_VTABLE: rt::Const<(rt::VTable<ForLoopStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ForLoopStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ForLoopStatement_vtable {
        destroy: ForLoopStatement::dtor,
        delete: |p0| unsafe {
            ForLoopStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ForLoopStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Statement::dtor(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kForLoopStatement;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        mut declaration: optional_Statement_ptr,
        test: optional_Expression_ptr,
        action: optional_Statement_ptr,
        body: *mut Statement,
    ) {
        *(this as *mut Statement) = Statement::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const ForLoopStatement_VTABLE.0.0.slots as *const rt::Table;
        (*this).var_declaration = optional_VarDeclarationStatement_ptr::new();
        (*this).test = test;
        (*this).action = action;
        (*this).body = body;
        if declaration.to_bool() {
            (*this).var_declaration =
                optional_VarDeclarationStatement_ptr::new_VarDeclarationStatement_ptr_0(VarDeclarationStatement::cast(
                    *optional_Statement_ptr::__Cr_op_deref_e0d32(&raw mut declaration) as *mut AstNode,
                ));
        }
    }
}

pub static TryHandler_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10TryHandlerE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandler {
    pub base: AstNode,
    pub handler_kind: TryHandler_HandlerKind,
    pub label: *mut Identifier,
    pub parameters: ParameterList,
    pub body: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandler_vtable {
    pub destroy: unsafe fn(*mut TryHandler),
    pub delete: unsafe fn(*mut TryHandler),
}

pub static TryHandler_VTABLE: rt::Const<(rt::VTable<TryHandler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TryHandler_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TryHandler_vtable {
        destroy: TryHandler::dtor,
        delete: |p0| unsafe {
            TryHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TryHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TryHandler_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::dtor(&raw mut (*this).parameters);
        AstNode::dtor(this as *mut AstNode);
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kTryHandler;
}

pub type TryHandler_HandlerKind = i32;
pub mod try_handler_handler_kind {
    pub const kCatch: i32 = 0;
    pub const kLabel: i32 = 1;
}

impl TryHandler {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        handler_kind: TryHandler_HandlerKind,
        label: *mut Identifier,
        parameters: *const ParameterList,
        body: *mut Statement,
    ) {
        *(this as *mut AstNode) = AstNode::new(Self::kKind, pos);
        (*this).base.vptr = &raw const TryHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).handler_kind = handler_kind;
        (*this).label = label;
        ParameterList::torque_ctor_ParameterList_ref_35f6c(&raw mut (*this).parameters, parameters);
        (*this).body = body;
    }
}

pub static StatementExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19StatementExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementExpression {
    pub base: Expression,
    pub statement: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementExpression_vtable {
    pub destroy: unsafe fn(*mut StatementExpression),
    pub delete: unsafe fn(*mut StatementExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut StatementExpression, *mut __Cr_function_fn_083e4),
}

pub static StatementExpression_VTABLE: rt::Const<(rt::VTable<StatementExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StatementExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StatementExpression_vtable {
            destroy: StatementExpression::dtor,
            delete: |p0| unsafe {
                StatementExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: |p0, p1| unsafe { Expression::VisitAllSubExpressions(p0 as *mut Expression, p1) },
        },
    },));

impl StatementExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kStatementExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, statement: *mut Statement) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), statement };
        this.base.base.vptr = &raw const StatementExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TryLabelExpression_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18TryLabelExpressionE",
        Expression_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpression {
    pub base: Expression,
    pub try_expression: *mut Expression,
    pub label_block: *mut TryHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpression_vtable {
    pub destroy: unsafe fn(*mut TryLabelExpression),
    pub delete: unsafe fn(*mut TryLabelExpression),
    pub VisitAllSubExpressions: unsafe fn(*mut TryLabelExpression, *mut __Cr_function_fn_083e4),
}

pub static TryLabelExpression_VTABLE: rt::Const<(rt::VTable<TryLabelExpression_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TryLabelExpression_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TryLabelExpression_vtable {
            destroy: TryLabelExpression::dtor,
            delete: |p0| unsafe {
                TryLabelExpression::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitAllSubExpressions: |p0, p1| unsafe { Expression::VisitAllSubExpressions(p0 as *mut Expression, p1) },
        },
    },));

impl TryLabelExpression {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Expression::dtor(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kTryLabelExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, try_expression: *mut Expression, label_block: *mut TryHandler) -> Self {
        let mut this = Self { base: Expression::new(Self::kKind, pos), try_expression, label_block };
        this.base.base.vptr = &raw const TryLabelExpression_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BlockStatement_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14BlockStatementE", Statement_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub deferred: bool,
    pub statements: vector_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement_vtable {
    pub destroy: unsafe fn(*mut BlockStatement),
    pub delete: unsafe fn(*mut BlockStatement),
}

pub static BlockStatement_VTABLE: rt::Const<(rt::VTable<BlockStatement_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BlockStatement_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BlockStatement_vtable {
        destroy: BlockStatement::dtor,
        delete: |p0| unsafe {
            BlockStatement::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BlockStatement {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const BlockStatement_VTABLE.0.0.slots as *const rt::Table;
        vector_Statement_ptr::dtor(&raw mut (*this).statements);
        Statement::dtor(this as *mut Statement);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kBlockStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, deferred: bool, statements: *mut vector_Statement_ptr) -> Self {
        let mut this = Self {
            base: Statement::new(Self::kKind, pos),
            deferred,
            statements: vector_Statement_ptr::new_vector_Statement_ptr_ref(statements),
        };
        this.base.base.vptr = &raw const BlockStatement_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TypeDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15TypeDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclaration_vtable {
    pub destroy: unsafe fn(*mut TypeDeclaration),
    pub delete: unsafe fn(*mut TypeDeclaration),
}

impl rt::Destroy for TypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeDeclaration) { TypeDeclaration::dtor(this) }
}

pub static TypeDeclaration_VTABLE: rt::Const<(rt::VTable<TypeDeclaration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeDeclaration_vtable {
        destroy: TypeDeclaration::dtor,
        delete: |p0| unsafe {
            TypeDeclaration::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TypeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Declaration::dtor(this as *mut Declaration); }

    #[inline]
    pub unsafe fn new(kKind: AstNode_Kind, pos: SourcePosition, name: *mut Identifier) -> Self {
        let mut this = Self { base: Declaration::new(kKind, pos), name };
        this.base.base.vptr = &raw const TypeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceTypeConstraints {
    pub value: i32,
    pub num_flags_bits: i32,
}

impl InstanceTypeConstraints {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: -1, num_flags_bits: -1 } }
}

pub static AbstractTypeDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23AbstractTypeDeclarationE",
        TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeDeclaration {
    pub base: TypeDeclaration,
    pub flags: AbstractTypeFlags,
    pub extends: optional_TypeExpression_ptr,
    pub generates: optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeDeclaration_vtable {
    pub destroy: unsafe fn(*mut AbstractTypeDeclaration),
    pub delete: unsafe fn(*mut AbstractTypeDeclaration),
}

pub static AbstractTypeDeclaration_VTABLE: rt::Const<(rt::VTable<AbstractTypeDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: AbstractTypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AbstractTypeDeclaration_vtable {
            destroy: AbstractTypeDeclaration::dtor,
            delete: |p0| unsafe {
                AbstractTypeDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const AbstractTypeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).generates);
        TypeDeclaration::dtor(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kAbstractTypeDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        flags: AbstractTypeFlags,
        extends: optional_TypeExpression_ptr,
        generates: *mut optional_string,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::kKind, pos, name);
        *(this as *mut *const rt::Table) = &raw const AbstractTypeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags = flags;
        (*this).extends = extends;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).generates, generates);
        let _cmp = CmpEQImpl_bool_bool(
            IsConstexprName(string::to_string_view(&raw const (*name).value)),
            !op_and_AbstractTypeFlags_ref_AbstractTypeFlag(flags, abstract_type_flag::kConstexpr).op_lnot(),
        );
        rt::check!(_cmp, V8_Fatal, c"IsConstexprName(name->value) == !!(flags & AbstractTypeFlag::kConstexpr)");
    }

    #[inline]
    pub unsafe fn IsConstexpr(this: *const Self) -> bool {
        op_and_AbstractTypeFlags_ref_AbstractTypeFlag((*this).flags, abstract_type_flag::kConstexpr).to_i32() != 0
    }

    #[inline]
    pub unsafe fn IsTransient(this: *const Self) -> bool {
        op_and_AbstractTypeFlags_ref_AbstractTypeFlag((*this).flags, abstract_type_flag::kTransient).to_i32() != 0
    }
}

pub static TypeAliasDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20TypeAliasDeclarationE",
        TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasDeclaration {
    pub base: TypeDeclaration,
    pub type_: *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasDeclaration_vtable {
    pub destroy: unsafe fn(*mut TypeAliasDeclaration),
    pub delete: unsafe fn(*mut TypeAliasDeclaration),
}

pub static TypeAliasDeclaration_VTABLE: rt::Const<(rt::VTable<TypeAliasDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TypeAliasDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TypeAliasDeclaration_vtable {
            destroy: TypeAliasDeclaration::dtor,
            delete: |p0| unsafe {
                TypeAliasDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TypeAliasDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypeDeclaration::dtor(this as *mut TypeDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kTypeAliasDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression) -> Self {
        let mut this = Self { base: TypeDeclaration::new(Self::kKind, pos, name), type_ };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const TypeAliasDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndTypeExpression {
    pub name: *mut Identifier,
    pub type_: *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplicitParameters {
    pub kind: *mut Identifier,
    pub parameters: vector_NameAndTypeExpression,
}

impl rt::Destroy for ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplicitParameters) { ImplicitParameters::dtor(this) }
}

impl ImplicitParameters {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            kind: (*p1).kind,
            parameters: vector_NameAndTypeExpression::new_vector_NameAndTypeExpression_ref(&raw mut (*p1).parameters),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_NameAndTypeExpression::dtor(&raw mut (*this).parameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructFieldExpression {
    pub name_and_type: NameAndTypeExpression,
    pub const_qualified: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldDeclaration {
    pub name_and_type: NameAndTypeExpression,
    pub num_bits: i32,
    pub offset: optional_i32,
}

pub type ConditionalAnnotationType = i32;
pub mod conditional_annotation_type {
    pub const kPositive: i32 = 0;
    pub const kNegative: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalAnnotation {
    pub condition: string,
    pub type_: ConditionalAnnotationType,
}

impl rt::Destroy for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalAnnotation) { ConditionalAnnotation::dtor(this) }
}

impl ConditionalAnnotation {
    #[inline]
    pub unsafe fn torque_ctor_ConditionalAnnotation_ref_8a171(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn torque_ctor_ConditionalAnnotation_ref_7c107(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).condition, &raw mut (*p1).condition);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).condition); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationParameter {
    pub string_value: string,
    pub int_value: i32,
    pub is_int: bool,
}

impl rt::Destroy for AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationParameter) { AnnotationParameter::dtor(this) }
}

impl AnnotationParameter {
    #[inline]
    pub unsafe fn torque_ctor_AnnotationParameter_ref_8320a(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).string_value, &raw const (*p1).string_value);
        (*this).int_value = (*p1).int_value;
        (*this).is_int = (*p1).is_int;
    }

    #[inline]
    pub unsafe fn torque_ctor_AnnotationParameter_ref_89cdd(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).string_value, &raw mut (*p1).string_value);
        (*this).int_value = (*p1).int_value;
        (*this).is_int = (*p1).is_int;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).string_value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Annotation {
    pub name: *mut Identifier,
    pub param: optional_AnnotationParameter,
}

impl rt::Destroy for Annotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Annotation) { Annotation::dtor(this) }
}

impl Annotation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).name = (*p1).name;
        optional_AnnotationParameter::ctor(&raw mut (*this).param, &raw mut (*p1).param);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_AnnotationParameter::dtor(&raw mut (*this).param); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldIndexInfo {
    // The expression that can compute how many items are in the indexed field.
    pub expr: *mut Expression,
    // Whether the field was declared as optional, meaning it can only hold zero
    // or one values, and thus should not require an index expression to access.
    pub optional: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldExpression {
    pub name_and_type: NameAndTypeExpression,
    pub index: optional_ClassFieldIndexInfo,
    pub conditions: vector_ConditionalAnnotation,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub synchronization: FieldSynchronization,
}

impl rt::Destroy for ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldExpression) { ClassFieldExpression::dtor(this) }
}

impl ClassFieldExpression {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            name_and_type: (*p1).name_and_type,
            index: (*p1).index,
            conditions: vector_ConditionalAnnotation::new_vector_ConditionalAnnotation_ref(&raw mut (*p1).conditions),
            custom_weak_marking: (*p1).custom_weak_marking,
            const_qualified: (*p1).const_qualified,
            synchronization: (*p1).synchronization,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).name_and_type = (*p1).name_and_type;
        (*this).index = (*p1).index;
        vector_ConditionalAnnotation::ctor(&raw mut (*this).conditions, &raw const (*p1).conditions);
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).name_and_type = (*p1).name_and_type;
        (*this).index = (*p1).index;
        vector_ConditionalAnnotation::op_assign(&raw mut (*this).conditions, &raw const (*p1).conditions);
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ConditionalAnnotation::dtor(&raw mut (*this).conditions); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelAndTypes {
    pub name: *mut Identifier,
    pub types: vector_TypeExpression_ptr,
}

impl rt::Destroy for LabelAndTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypes) { LabelAndTypes::dtor(this) }
}

impl LabelAndTypes {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            name: (*p1).name,
            types: vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(&raw mut (*p1).types),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_TypeExpression_ptr::dtor(&raw mut (*this).types); }
}

pub static CallableDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19CallableDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclaration {
    pub base: Declaration,
    pub transitioning: bool,
    pub name: *mut Identifier,
    pub parameters: ParameterList,
    pub return_type: *mut TypeExpression,
    pub labels: LabelAndTypesVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclaration_vtable {
    pub destroy: unsafe fn(*mut CallableDeclaration),
    pub delete: unsafe fn(*mut CallableDeclaration),
}

impl rt::Destroy for CallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallableDeclaration) { CallableDeclaration::dtor(this) }
}

pub static CallableDeclaration_VTABLE: rt::Const<(rt::VTable<CallableDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallableDeclaration_vtable {
            destroy: CallableDeclaration::dtor,
            delete: |p0| unsafe {
                CallableDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CallableDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallableDeclaration_VTABLE.0.0.slots as *const rt::Table;
        LabelAndTypesVector::dtor(&raw mut (*this).labels);
        ParameterList::dtor(&raw mut (*this).parameters);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: AstNode_Kind,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
    ) {
        *(this as *mut Declaration) = Declaration::new(kind, pos);
        (*this).base.base.vptr = &raw const CallableDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).transitioning = transitioning;
        (*this).name = name;
        ParameterList::torque_ctor_ParameterList_ref_52ac9(&raw mut (*this).parameters, parameters);
        (*this).return_type = return_type;
        (*this).labels = LabelAndTypesVector::new_LabelAndTypesVector_ref(labels);
    }
}

pub static MacroDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16MacroDeclarationE",
        CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclaration {
    pub base: CallableDeclaration,
    pub op: optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclaration_vtable {
    pub destroy: unsafe fn(*mut MacroDeclaration),
    pub delete: unsafe fn(*mut MacroDeclaration),
}

impl rt::Destroy for MacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroDeclaration) { MacroDeclaration::dtor(this) }
}

pub static MacroDeclaration_VTABLE: rt::Const<(rt::VTable<MacroDeclaration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MacroDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MacroDeclaration_vtable {
        destroy: MacroDeclaration::dtor,
        delete: |p0| unsafe {
            MacroDeclaration::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl MacroDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MacroDeclaration_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).op);
        CallableDeclaration::dtor(this as *mut CallableDeclaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !AstNodeClassCheck::IsInstanceOf_MacroDeclaration(node) {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: AstNode_Kind,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        op: *mut optional_string,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, LabelAndTypesVector);
            CallableDeclaration::ctor(
                this as *mut CallableDeclaration,
                kind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
                {
                    *t_2.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(labels);
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const MacroDeclaration_VTABLE.0.0.slots as *const rt::Table;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).op, op);
        if (*parameters).implicit_kind == implicit_kind::kJSImplicit {
            {
                rt::temp!(t_3, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_i8_array_ref_80_1c13a(
                            t_3.p(),
                            c"Cannot use \"js-implicit\" with macros, use \"implicit\" instead.".as_ptr()
                                as *const [i8; 62],
                        );
                        t_3.live()
                    },
                    (*parameters).implicit_kind_pos,
                )
            };
        }
    }
}

pub static ExternalMacroDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24ExternalMacroDeclarationE",
        MacroDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMacroDeclaration {
    pub base: MacroDeclaration,
    pub external_assembler_name: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMacroDeclaration_vtable {
    pub destroy: unsafe fn(*mut ExternalMacroDeclaration),
    pub delete: unsafe fn(*mut ExternalMacroDeclaration),
}

pub static ExternalMacroDeclaration_VTABLE: rt::Const<(rt::VTable<ExternalMacroDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ExternalMacroDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalMacroDeclaration_vtable {
            destroy: ExternalMacroDeclaration::dtor,
            delete: |p0| unsafe {
                ExternalMacroDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ExternalMacroDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).external_assembler_name);
        MacroDeclaration::dtor(this as *mut MacroDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kExternalMacroDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        external_assembler_name: *mut string,
        name: *mut Identifier,
        op: *mut optional_string,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
    ) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::ctor(
                this as *mut MacroDeclaration,
                Self::kKind,
                pos,
                transitioning,
                name,
                {
                    optional_string::__Cr_ctor_optional_string_ref_aba3b(t_1.p(), op);
                    t_1.live()
                },
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(labels);
                    t_3.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const ExternalMacroDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).external_assembler_name, external_assembler_name);
    }
}

pub static IntrinsicDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IntrinsicDeclarationE",
        CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicDeclaration {
    pub base: CallableDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicDeclaration_vtable {
    pub destroy: unsafe fn(*mut IntrinsicDeclaration),
    pub delete: unsafe fn(*mut IntrinsicDeclaration),
}

pub static IntrinsicDeclaration_VTABLE: rt::Const<(rt::VTable<IntrinsicDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IntrinsicDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntrinsicDeclaration_vtable {
            destroy: IntrinsicDeclaration::dtor,
            delete: |p0| unsafe {
                IntrinsicDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl IntrinsicDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallableDeclaration::dtor(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kIntrinsicDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, LabelAndTypesVector);
            CallableDeclaration::ctor(
                this as *mut CallableDeclaration,
                Self::kKind,
                pos,
                false,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
                {
                    *t_2.p() = LabelAndTypesVector::new();
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const IntrinsicDeclaration_VTABLE.0.0.slots as *const rt::Table;
        if (*parameters).implicit_kind != implicit_kind::kNoImplicit {
            {
                rt::temp!(t_3, MessageBuilder);
                torque_Error_i8_array_ref_i8_array_ref_80_a81d1(
                    t_3.p(),
                    c"Intinsics cannot have implicit parameters.".as_ptr() as *const [i8; 43],
                );
                t_3.live()
            };
        }
    }
}

pub static TorqueMacroDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22TorqueMacroDeclarationE",
        MacroDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroDeclaration {
    pub base: MacroDeclaration,
    pub export_to_csa: bool,
    pub supports_tsa: bool,
    pub body: optional_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroDeclaration_vtable {
    pub destroy: unsafe fn(*mut TorqueMacroDeclaration),
    pub delete: unsafe fn(*mut TorqueMacroDeclaration),
}

pub static TorqueMacroDeclaration_VTABLE: rt::Const<(rt::VTable<TorqueMacroDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TorqueMacroDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueMacroDeclaration_vtable {
            destroy: TorqueMacroDeclaration::dtor,
            delete: |p0| unsafe {
                TorqueMacroDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MacroDeclaration::dtor(this as *mut MacroDeclaration); }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kTorqueMacroDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        op: *mut optional_string,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
        export_to_csa: bool,
        supports_tsa: bool,
        body: optional_Statement_ptr,
    ) {
        {
            rt::temp!(t_1, optional_string);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::ctor(
                this as *mut MacroDeclaration,
                Self::kKind,
                pos,
                transitioning,
                name,
                {
                    optional_string::__Cr_ctor_optional_string_ref_aba3b(t_1.p(), op);
                    t_1.live()
                },
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_2.p(), parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(labels);
                    t_3.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const TorqueMacroDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).export_to_csa = export_to_csa;
        (*this).supports_tsa = supports_tsa;
        (*this).body = body;
    }
}

pub static BuiltinDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18BuiltinDeclarationE",
        CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclaration {
    pub base: CallableDeclaration,
    pub javascript_linkage: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclaration_vtable {
    pub destroy: unsafe fn(*mut BuiltinDeclaration),
    pub delete: unsafe fn(*mut BuiltinDeclaration),
}

impl rt::Destroy for BuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinDeclaration) { BuiltinDeclaration::dtor(this) }
}

pub static BuiltinDeclaration_VTABLE: rt::Const<(rt::VTable<BuiltinDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BuiltinDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BuiltinDeclaration_vtable {
            destroy: BuiltinDeclaration::dtor,
            delete: |p0| unsafe {
                BuiltinDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BuiltinDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallableDeclaration::dtor(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        kind: AstNode_Kind,
        pos: SourcePosition,
        javascript_linkage: bool,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, LabelAndTypesVector);
            CallableDeclaration::ctor(
                this as *mut CallableDeclaration,
                kind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
                {
                    *t_2.p() = LabelAndTypesVector::new();
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const BuiltinDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).javascript_linkage = javascript_linkage;
        if (*parameters).implicit_kind == implicit_kind::kJSImplicit && !javascript_linkage {
            {
                rt::temp!(t_3, MessageBuilder);
                torque_Error_i8_array_ref_i8_array_ref_80_7b998(t_3.p(), c"\"js-implicit\" is for implicit parameters passed according to the JavaScript calling convention. Use \"implicit\" instead.".as_ptr() as *const [i8; 120]);
                t_3.live()
            };
        }
        if (*parameters).implicit_kind == implicit_kind::kImplicit && javascript_linkage {
            {
                rt::temp!(t_4, MessageBuilder);
                MessageBuilder::Position(
                    {
                        torque_Error_i8_array_ref_i8_array_ref_80_fb028(t_4.p(), c"The JavaScript calling convention implicitly passes a fixed set of values. Use \"js-implicit\" to refer to those.".as_ptr() as *const [i8; 112]);
                        t_4.live()
                    },
                    (*parameters).implicit_kind_pos,
                )
            };
        }
    }
}

pub static ExternalBuiltinDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalBuiltinDeclarationE",
        BuiltinDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalBuiltinDeclaration {
    pub base: BuiltinDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalBuiltinDeclaration_vtable {
    pub destroy: unsafe fn(*mut ExternalBuiltinDeclaration),
    pub delete: unsafe fn(*mut ExternalBuiltinDeclaration),
}

pub static ExternalBuiltinDeclaration_VTABLE: rt::Const<(rt::VTable<ExternalBuiltinDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ExternalBuiltinDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalBuiltinDeclaration_vtable {
            destroy: ExternalBuiltinDeclaration::dtor,
            delete: |p0| unsafe {
                ExternalBuiltinDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BuiltinDeclaration::dtor(this as *mut BuiltinDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kExternalBuiltinDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            BuiltinDeclaration::ctor(
                this as *mut BuiltinDeclaration,
                Self::kKind,
                pos,
                javascript_linkage,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
            );
        }
        *(this as *mut *const rt::Table) = &raw const ExternalBuiltinDeclaration_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueBuiltinDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24TorqueBuiltinDeclarationE",
        BuiltinDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinDeclaration {
    pub base: CallableDeclaration,
    pub javascript_linkage: bool,
    pub has_custom_interface_descriptor: bool,
    pub supports_tsa: bool,
    pub use_counter_name: optional_string,
    pub body: optional_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinDeclaration_vtable {
    pub destroy: unsafe fn(*mut TorqueBuiltinDeclaration),
    pub delete: unsafe fn(*mut TorqueBuiltinDeclaration),
}

pub static TorqueBuiltinDeclaration_VTABLE: rt::Const<(rt::VTable<TorqueBuiltinDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TorqueBuiltinDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueBuiltinDeclaration_vtable {
            destroy: TorqueBuiltinDeclaration::dtor,
            delete: |p0| unsafe {
                TorqueBuiltinDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TorqueBuiltinDeclaration_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).use_counter_name);
        BuiltinDeclaration::dtor(this as *mut BuiltinDeclaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kTorqueBuiltinDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        has_custom_interface_descriptor: bool,
        supports_tsa: bool,
        use_counter_name: *mut optional_string,
        body: optional_Statement_ptr,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            BuiltinDeclaration::ctor(
                this as *mut BuiltinDeclaration,
                Self::kKind,
                pos,
                javascript_linkage,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
            );
        }
        *(this as *mut *const rt::Table) = &raw const TorqueBuiltinDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).has_custom_interface_descriptor = has_custom_interface_descriptor;
        (*this).supports_tsa = supports_tsa;
        optional_string::__Cr_ctor_optional_string_ref_c1eb7(&raw mut (*this).use_counter_name, use_counter_name);
        (*this).body = body;
    }
}

pub static ExternalRuntimeDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalRuntimeDeclarationE",
        CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalRuntimeDeclaration {
    pub base: CallableDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalRuntimeDeclaration_vtable {
    pub destroy: unsafe fn(*mut ExternalRuntimeDeclaration),
    pub delete: unsafe fn(*mut ExternalRuntimeDeclaration),
}

pub static ExternalRuntimeDeclaration_VTABLE: rt::Const<(rt::VTable<ExternalRuntimeDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ExternalRuntimeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalRuntimeDeclaration_vtable {
            destroy: ExternalRuntimeDeclaration::dtor,
            delete: |p0| unsafe {
                ExternalRuntimeDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallableDeclaration::dtor(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kExternalRuntimeDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, LabelAndTypesVector);
            CallableDeclaration::ctor(
                this as *mut CallableDeclaration,
                Self::kKind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_35f6c(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
                {
                    *t_2.p() = LabelAndTypesVector::new();
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const ExternalRuntimeDeclaration_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ConstDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ConstDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
    pub type_: *mut TypeExpression,
    pub expression: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclaration_vtable {
    pub destroy: unsafe fn(*mut ConstDeclaration),
    pub delete: unsafe fn(*mut ConstDeclaration),
}

pub static ConstDeclaration_VTABLE: rt::Const<(rt::VTable<ConstDeclaration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ConstDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ConstDeclaration_vtable {
        destroy: ConstDeclaration::dtor,
        delete: |p0| unsafe {
            ConstDeclaration::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ConstDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Declaration::dtor(this as *mut Declaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kConstDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        expression: *mut Expression,
    ) -> Self {
        let mut this = Self { base: Declaration::new(Self::kKind, pos), name, type_, expression };
        this.base.base.vptr = &raw const ConstDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericParameter {
    pub name: *mut Identifier,
    pub constraint: optional_TypeExpression_ptr,
}

pub static GenericCallableDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26GenericCallableDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableDeclaration {
    pub base: Declaration,
    pub generic_parameters: GenericParameters,
    pub declaration: *mut CallableDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableDeclaration_vtable {
    pub destroy: unsafe fn(*mut GenericCallableDeclaration),
    pub delete: unsafe fn(*mut GenericCallableDeclaration),
}

pub static GenericCallableDeclaration_VTABLE: rt::Const<(rt::VTable<GenericCallableDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GenericCallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GenericCallableDeclaration_vtable {
            destroy: GenericCallableDeclaration::dtor,
            delete: |p0| unsafe {
                GenericCallableDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl GenericCallableDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const GenericCallableDeclaration_VTABLE.0.0.slots as *const rt::Table;
        GenericParameters::dtor(&raw mut (*this).generic_parameters);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kGenericCallableDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut GenericParameters,
        declaration: *mut CallableDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::kKind, pos),
            generic_parameters: GenericParameters::new_GenericParameters_ref(generic_parameters),
            declaration,
        };
        this.base.base.vptr = &raw const GenericCallableDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GenericTypeDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22GenericTypeDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclaration {
    pub base: Declaration,
    pub generic_parameters: GenericParameters,
    pub declaration: *mut TypeDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclaration_vtable {
    pub destroy: unsafe fn(*mut GenericTypeDeclaration),
    pub delete: unsafe fn(*mut GenericTypeDeclaration),
}

pub static GenericTypeDeclaration_VTABLE: rt::Const<(rt::VTable<GenericTypeDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GenericTypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GenericTypeDeclaration_vtable {
            destroy: GenericTypeDeclaration::dtor,
            delete: |p0| unsafe {
                GenericTypeDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl GenericTypeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const GenericTypeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        GenericParameters::dtor(&raw mut (*this).generic_parameters);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kGenericTypeDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut GenericParameters,
        declaration: *mut TypeDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::kKind, pos),
            generic_parameters: GenericParameters::new_GenericParameters_ref(generic_parameters),
            declaration,
        };
        this.base.base.vptr = &raw const GenericTypeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static SpecializationDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25SpecializationDeclarationE",
        CallableDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclaration {
    pub base: CallableDeclaration,
    pub generic_parameters: vector_TypeExpression_ptr,
    pub body: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclaration_vtable {
    pub destroy: unsafe fn(*mut SpecializationDeclaration),
    pub delete: unsafe fn(*mut SpecializationDeclaration),
}

pub static SpecializationDeclaration_VTABLE: rt::Const<(rt::VTable<SpecializationDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SpecializationDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SpecializationDeclaration_vtable {
            destroy: SpecializationDeclaration::dtor,
            delete: |p0| unsafe {
                SpecializationDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl SpecializationDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SpecializationDeclaration_VTABLE.0.0.slots as *const rt::Table;
        vector_TypeExpression_ptr::dtor(&raw mut (*this).generic_parameters);
        CallableDeclaration::dtor(this as *mut CallableDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kSpecializationDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        generic_parameters: *mut vector_TypeExpression_ptr,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
        body: *mut Statement,
    ) {
        {
            rt::temp!(t_1, ParameterList);
            rt::temp!(t_2, LabelAndTypesVector);
            CallableDeclaration::ctor(
                this as *mut CallableDeclaration,
                Self::kKind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::torque_ctor_ParameterList_ref_52ac9(t_1.p(), parameters);
                    t_1.live()
                },
                return_type,
                {
                    *t_2.p() = LabelAndTypesVector::new_LabelAndTypesVector_ref(labels);
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const SpecializationDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).generic_parameters = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(generic_parameters);
        (*this).body = body;
    }
}

pub static ExternConstDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22ExternConstDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
    pub type_: *mut TypeExpression,
    pub literal: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstDeclaration_vtable {
    pub destroy: unsafe fn(*mut ExternConstDeclaration),
    pub delete: unsafe fn(*mut ExternConstDeclaration),
}

pub static ExternConstDeclaration_VTABLE: rt::Const<(rt::VTable<ExternConstDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ExternConstDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternConstDeclaration_vtable {
            destroy: ExternConstDeclaration::dtor,
            delete: |p0| unsafe {
                ExternConstDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ExternConstDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ExternConstDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).literal);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kExternConstDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        literal: *mut string,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const ExternConstDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).name = name;
        (*this).type_ = type_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).literal, literal);
    }
}

pub static StructDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17StructDeclarationE",
        TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclaration {
    pub base: TypeDeclaration,
    pub flags: StructFlags,
    pub methods: vector_Declaration_ptr,
    pub fields: vector_StructFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclaration_vtable {
    pub destroy: unsafe fn(*mut StructDeclaration),
    pub delete: unsafe fn(*mut StructDeclaration),
}

pub static StructDeclaration_VTABLE: rt::Const<(rt::VTable<StructDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: StructDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StructDeclaration_vtable {
            destroy: StructDeclaration::dtor,
            delete: |p0| unsafe {
                StructDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl StructDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const StructDeclaration_VTABLE.0.0.slots as *const rt::Table;
        vector_StructFieldExpression::dtor(&raw mut (*this).fields);
        vector_Declaration_ptr::dtor(&raw mut (*this).methods);
        TypeDeclaration::dtor(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kStructDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        flags: StructFlags,
        name: *mut Identifier,
        methods: *mut vector_Declaration_ptr,
        fields: *mut vector_StructFieldExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeDeclaration::new(Self::kKind, pos, name),
            flags,
            methods: vector_Declaration_ptr::new_vector_Declaration_ptr_ref(methods),
            fields: vector_StructFieldExpression::new_vector_StructFieldExpression_ref(fields),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const StructDeclaration_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BitFieldStructDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25BitFieldStructDeclarationE",
        TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclaration {
    pub base: TypeDeclaration,
    pub parent: *mut TypeExpression,
    pub fields: vector_BitFieldDeclaration,
    // C++ scope (class or nested struct) where the hand-written
    // `base::BitField<...>` typedefs live, harvested from `@cppScope('...')`.
    // Empty means no C++ counterpart; Torque emits no drift asserts.
    pub cpp_scope: optional_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclaration_vtable {
    pub destroy: unsafe fn(*mut BitFieldStructDeclaration),
    pub delete: unsafe fn(*mut BitFieldStructDeclaration),
}

pub static BitFieldStructDeclaration_VTABLE: rt::Const<(rt::VTable<BitFieldStructDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BitFieldStructDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BitFieldStructDeclaration_vtable {
            destroy: BitFieldStructDeclaration::dtor,
            delete: |p0| unsafe {
                BitFieldStructDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BitFieldStructDeclaration_VTABLE.0.0.slots as *const rt::Table;
        optional_string::dtor(&raw mut (*this).cpp_scope);
        vector_BitFieldDeclaration::dtor(&raw mut (*this).fields);
        TypeDeclaration::dtor(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kBitFieldStructDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        parent: *mut TypeExpression,
        fields: *mut vector_BitFieldDeclaration,
        cpp_scope: *mut optional_string,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::kKind, pos, name);
        *(this as *mut *const rt::Table) = &raw const BitFieldStructDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent = parent;
        (*this).fields = vector_BitFieldDeclaration::new_vector_BitFieldDeclaration_ref(fields);
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).cpp_scope, cpp_scope);
    }
}

pub static ClassBody_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9ClassBodyE", AstNode_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: AstNode,
    pub methods: vector_Declaration_ptr,
    pub fields: vector_ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody_vtable {
    pub destroy: unsafe fn(*mut ClassBody),
    pub delete: unsafe fn(*mut ClassBody),
}

pub static ClassBody_VTABLE: rt::Const<(rt::VTable<ClassBody_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ClassBody_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassBody_vtable {
        destroy: ClassBody::dtor,
        delete: |p0| unsafe {
            ClassBody::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ClassBody {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ClassBody_VTABLE.0.0.slots as *const rt::Table;
        vector_ClassFieldExpression::dtor(&raw mut (*this).fields);
        vector_Declaration_ptr::dtor(&raw mut (*this).methods);
        AstNode::dtor(this as *mut AstNode);
    }

    pub const kKind: AstNode_Kind = ast_node_kind::kClassBody;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        methods: *mut vector_Declaration_ptr,
        fields: *mut vector_ClassFieldExpression,
    ) -> Self {
        let mut this = Self {
            base: AstNode::new(Self::kKind, pos),
            methods: vector_Declaration_ptr::new_vector_Declaration_ptr_ref(methods),
            fields: vector_ClassFieldExpression::new_vector_ClassFieldExpression_ref(fields),
        };
        this.base.vptr = &raw const ClassBody_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static ClassDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ClassDeclarationE",
        TypeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base: TypeDeclaration,
    pub flags: ClassFlags,
    pub super_: *mut TypeExpression,
    pub generates: optional_string,
    pub methods: vector_Declaration_ptr,
    pub fields: vector_ClassFieldExpression,
    pub instance_type_constraints: InstanceTypeConstraints,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration_vtable {
    pub destroy: unsafe fn(*mut ClassDeclaration),
    pub delete: unsafe fn(*mut ClassDeclaration),
}

pub static ClassDeclaration_VTABLE: rt::Const<(rt::VTable<ClassDeclaration_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ClassDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassDeclaration_vtable {
        destroy: ClassDeclaration::dtor,
        delete: |p0| unsafe {
            ClassDeclaration::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ClassDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ClassDeclaration_VTABLE.0.0.slots as *const rt::Table;
        vector_ClassFieldExpression::dtor(&raw mut (*this).fields);
        vector_Declaration_ptr::dtor(&raw mut (*this).methods);
        optional_string::dtor(&raw mut (*this).generates);
        TypeDeclaration::dtor(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn DynamicCast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::kKind {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kClassDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        flags: ClassFlags,
        super_: *mut TypeExpression,
        generates: *mut optional_string,
        methods: *mut vector_Declaration_ptr,
        fields: *mut vector_ClassFieldExpression,
        instance_type_constraints: InstanceTypeConstraints,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::kKind, pos, name);
        *(this as *mut *const rt::Table) = &raw const ClassDeclaration_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags = flags;
        (*this).super_ = super_;
        optional_string::__Cr_ctor_optional_string_ref_aba3b(&raw mut (*this).generates, generates);
        (*this).methods = vector_Declaration_ptr::new_vector_Declaration_ptr_ref(methods);
        (*this).fields = vector_ClassFieldExpression::new_vector_ClassFieldExpression_ref(fields);
        (*this).instance_type_constraints = instance_type_constraints;
    }
}

pub type IncludeSelector = i32;
pub mod include_selector {
    pub const kAny: i32 = 0;
    pub const kCSA: i32 = 1;
    pub const kTSA: i32 = 2;
}

pub static CppIncludeDeclaration_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21CppIncludeDeclarationE",
        Declaration_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppIncludeDeclaration {
    pub base: Declaration,
    pub include_path: string,
    pub include_selector: IncludeSelector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppIncludeDeclaration_vtable {
    pub destroy: unsafe fn(*mut CppIncludeDeclaration),
    pub delete: unsafe fn(*mut CppIncludeDeclaration),
}

pub static CppIncludeDeclaration_VTABLE: rt::Const<(rt::VTable<CppIncludeDeclaration_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CppIncludeDeclaration_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CppIncludeDeclaration_vtable {
            destroy: CppIncludeDeclaration::dtor,
            delete: |p0| unsafe {
                CppIncludeDeclaration::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CppIncludeDeclaration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CppIncludeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::dtor(&raw mut (*this).include_path);
        Declaration::dtor(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const kKind: AstNode_Kind = ast_node_kind::kCppIncludeDeclaration;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pos: SourcePosition,
        include_path: *mut string,
        include_selector: IncludeSelector,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::kKind, pos);
        (*this).base.base.vptr = &raw const CppIncludeDeclaration_VTABLE.0.0.slots as *const rt::Table;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).include_path, include_path);
        (*this).include_selector = include_selector;
    }
}

impl AstNodeClassCheck {
    pub unsafe fn IsInstanceOf_LocationExpression(node: *mut AstNode) -> bool {
        match (*node).kind {
            ast_node_kind::kCallExpression => false,
            ast_node_kind::kCallMethodExpression => false,
            ast_node_kind::kIntrinsicCallExpression => false,
            ast_node_kind::kStructExpression => false,
            ast_node_kind::kLogicalOrExpression => false,
            ast_node_kind::kLogicalAndExpression => false,
            ast_node_kind::kSpreadExpression => false,
            ast_node_kind::kConditionalExpression => false,
            ast_node_kind::kIdentifierExpression => true,
            ast_node_kind::kStringLiteralExpression => false,
            ast_node_kind::kIntegerLiteralExpression => false,
            ast_node_kind::kFloatingPointLiteralExpression => false,
            ast_node_kind::kFieldAccessExpression => true,
            ast_node_kind::kElementAccessExpression => true,
            ast_node_kind::kDereferenceExpression => true,
            ast_node_kind::kAssignmentExpression => false,
            ast_node_kind::kIncrementDecrementExpression => false,
            ast_node_kind::kNewExpression => false,
            ast_node_kind::kAssumeTypeImpossibleExpression => false,
            ast_node_kind::kStatementExpression => false,
            ast_node_kind::kTryLabelExpression => false,
            ast_node_kind::kBasicTypeExpression => false,
            ast_node_kind::kFunctionTypeExpression => false,
            ast_node_kind::kPrecomputedTypeExpression => false,
            ast_node_kind::kUnionTypeExpression => false,
            ast_node_kind::kBlockStatement => false,
            ast_node_kind::kExpressionStatement => false,
            ast_node_kind::kIfStatement => false,
            ast_node_kind::kWhileStatement => false,
            ast_node_kind::kTypeswitchStatement => false,
            ast_node_kind::kForLoopStatement => false,
            ast_node_kind::kBreakStatement => false,
            ast_node_kind::kContinueStatement => false,
            ast_node_kind::kReturnStatement => false,
            ast_node_kind::kDebugStatement => false,
            ast_node_kind::kAssertStatement => false,
            ast_node_kind::kTailCallStatement => false,
            ast_node_kind::kVarDeclarationStatement => false,
            ast_node_kind::kGotoStatement => false,
            ast_node_kind::kAbstractTypeDeclaration => false,
            ast_node_kind::kTypeAliasDeclaration => false,
            ast_node_kind::kBitFieldStructDeclaration => false,
            ast_node_kind::kClassDeclaration => false,
            ast_node_kind::kStructDeclaration => false,
            ast_node_kind::kGenericCallableDeclaration => false,
            ast_node_kind::kGenericTypeDeclaration => false,
            ast_node_kind::kSpecializationDeclaration => false,
            ast_node_kind::kExternConstDeclaration => false,
            ast_node_kind::kNamespaceDeclaration => false,
            ast_node_kind::kConstDeclaration => false,
            ast_node_kind::kCppIncludeDeclaration => false,
            ast_node_kind::kTorqueMacroDeclaration => false,
            ast_node_kind::kTorqueBuiltinDeclaration => false,
            ast_node_kind::kExternalMacroDeclaration => false,
            ast_node_kind::kExternalBuiltinDeclaration => false,
            ast_node_kind::kExternalRuntimeDeclaration => false,
            ast_node_kind::kIntrinsicDeclaration => false,
            ast_node_kind::kIdentifier => false,
            ast_node_kind::kTryHandler => false,
            ast_node_kind::kClassBody => false,
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }

    pub unsafe fn IsInstanceOf_MacroDeclaration(node: *mut AstNode) -> bool {
        match (*node).kind {
            ast_node_kind::kCallExpression => false,
            ast_node_kind::kCallMethodExpression => false,
            ast_node_kind::kIntrinsicCallExpression => false,
            ast_node_kind::kStructExpression => false,
            ast_node_kind::kLogicalOrExpression => false,
            ast_node_kind::kLogicalAndExpression => false,
            ast_node_kind::kSpreadExpression => false,
            ast_node_kind::kConditionalExpression => false,
            ast_node_kind::kIdentifierExpression => false,
            ast_node_kind::kStringLiteralExpression => false,
            ast_node_kind::kIntegerLiteralExpression => false,
            ast_node_kind::kFloatingPointLiteralExpression => false,
            ast_node_kind::kFieldAccessExpression => false,
            ast_node_kind::kElementAccessExpression => false,
            ast_node_kind::kDereferenceExpression => false,
            ast_node_kind::kAssignmentExpression => false,
            ast_node_kind::kIncrementDecrementExpression => false,
            ast_node_kind::kNewExpression => false,
            ast_node_kind::kAssumeTypeImpossibleExpression => false,
            ast_node_kind::kStatementExpression => false,
            ast_node_kind::kTryLabelExpression => false,
            ast_node_kind::kBasicTypeExpression => false,
            ast_node_kind::kFunctionTypeExpression => false,
            ast_node_kind::kPrecomputedTypeExpression => false,
            ast_node_kind::kUnionTypeExpression => false,
            ast_node_kind::kBlockStatement => false,
            ast_node_kind::kExpressionStatement => false,
            ast_node_kind::kIfStatement => false,
            ast_node_kind::kWhileStatement => false,
            ast_node_kind::kTypeswitchStatement => false,
            ast_node_kind::kForLoopStatement => false,
            ast_node_kind::kBreakStatement => false,
            ast_node_kind::kContinueStatement => false,
            ast_node_kind::kReturnStatement => false,
            ast_node_kind::kDebugStatement => false,
            ast_node_kind::kAssertStatement => false,
            ast_node_kind::kTailCallStatement => false,
            ast_node_kind::kVarDeclarationStatement => false,
            ast_node_kind::kGotoStatement => false,
            ast_node_kind::kAbstractTypeDeclaration => false,
            ast_node_kind::kTypeAliasDeclaration => false,
            ast_node_kind::kBitFieldStructDeclaration => false,
            ast_node_kind::kClassDeclaration => false,
            ast_node_kind::kStructDeclaration => false,
            ast_node_kind::kGenericCallableDeclaration => false,
            ast_node_kind::kGenericTypeDeclaration => false,
            ast_node_kind::kSpecializationDeclaration => false,
            ast_node_kind::kExternConstDeclaration => false,
            ast_node_kind::kNamespaceDeclaration => false,
            ast_node_kind::kConstDeclaration => false,
            ast_node_kind::kCppIncludeDeclaration => false,
            ast_node_kind::kTorqueMacroDeclaration => true,
            ast_node_kind::kTorqueBuiltinDeclaration => false,
            ast_node_kind::kExternalMacroDeclaration => true,
            ast_node_kind::kExternalBuiltinDeclaration => false,
            ast_node_kind::kExternalRuntimeDeclaration => false,
            ast_node_kind::kIntrinsicDeclaration => false,
            ast_node_kind::kIdentifier => false,
            ast_node_kind::kTryHandler => false,
            ast_node_kind::kClassBody => false,
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        }
    }
}

#[inline]
pub unsafe fn IsDeferred(stmt: *mut Statement) -> bool {
    let block = BlockStatement::DynamicCast(stmt as *mut AstNode);
    if !block.is_null() {
        return (*block).deferred;
    }
    false
}

pub unsafe fn MakeNode_f8e1(
    args: *mut Identifier,
    args_2: AbstractTypeFlags,
    args_3: optional_TypeExpression_ptr,
    args_4: *mut optional_string,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_5907(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_27a7(
    args: *mut Identifier,
    args_2: AbstractTypeFlags,
    args_3: *mut TypeExpression,
    args_4: *mut string,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_7e9a(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_72a5(
    args: *mut Identifier,
    args_2: AbstractTypeFlag,
    args_3: optional_TypeExpression_ptr,
    args_4: nullopt_t,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_a6aa(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_f2ba(
    args: *mut Identifier,
    args_2: AbstractTypeFlag,
    args_3: optional_TypeExpression_ptr,
    args_4: *mut string,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_6dea(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_3caa(
    args: *mut Identifier,
    args_2: AbstractTypeFlag,
    args_3: *mut TypeExpression,
    args_4: nullopt_t,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_3cf5(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_2410(
    args: *mut Identifier,
    args_2: AbstractTypeFlag,
    args_3: *mut TypeExpression,
    args_4: *mut string,
) -> *mut AbstractTypeDeclaration {
    Ast::AddNode_AbstractTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_b1a3(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_AssertStatement_20bb(
    args: AssertStatement_AssertKind,
    args_2: *mut Expression,
    args_3: *mut string,
) -> *mut AssertStatement {
    Ast::AddNode_AssertStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_AssertStatement_ba7d(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_7ce7(
    args: *mut Expression,
    args_2: *mut optional_string,
    mut args_3: *mut Expression,
) -> *mut AssignmentExpression {
    Ast::AddNode_AssignmentExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_1f7a(ContextualVariable_e4cb::Get(), args, args_2, &raw mut args_3),
    )
}

pub unsafe fn MakeNode_5dae(args: *mut Expression, args_2: *mut IdentifierExpression) -> *mut AssignmentExpression {
    Ast::AddNode_AssignmentExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_7a77(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_0096(args: *mut TypeExpression, args_2: *mut Expression) -> *mut AssumeTypeImpossibleExpression {
    Ast::AddNode_AssumeTypeImpossibleExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_4f5e(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_592d(
    args: *mut vector_string,
    mut args_2: *mut Identifier,
    args_3: *mut vector_TypeExpression_ptr,
) -> *mut BasicTypeExpression {
    Ast::AddNode_BasicTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_4406(ContextualVariable_e4cb::Get(), args, &raw mut args_2, args_3),
    )
}

pub unsafe fn MakeNode_809c(args: *mut Identifier) -> *mut BasicTypeExpression {
    Ast::AddNode_BasicTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_636c(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_0864(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
    args_3: *mut vector_BitFieldDeclaration,
    args_4: *mut optional_string,
) -> *mut BitFieldStructDeclaration {
    Ast::AddNode_BitFieldStructDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_81b9(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_BlockStatement_06aa(args: bool, args_2: *mut vector_Statement_ptr) -> *mut BlockStatement {
    Ast::AddNode_BlockStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_BlockStatement_7b77(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_BlockStatement() -> *mut BlockStatement {
    Ast::AddNode_BlockStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_BlockStatement_5921(ContextualVariable_e4cb::Get()),
    )
}

pub unsafe fn MakeNode_BreakStatement() -> *mut BreakStatement {
    Ast::AddNode_BreakStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_BreakStatement_760b(ContextualVariable_e4cb::Get()),
    )
}

pub unsafe fn MakeNode_CallExpression_dc5e(
    args: *mut IdentifierExpression,
    args_2: *mut vector_Expression_ptr,
    args_3: *mut vector_Identifier_ptr,
) -> *mut CallExpression {
    Ast::AddNode_CallExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_CallExpression_2d9c(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_eb20(
    args: *mut Expression,
    args_2: *mut IdentifierExpression,
    args_3: *mut vector_Expression_ptr,
    args_4: *mut vector_Identifier_ptr,
) -> *mut CallMethodExpression {
    Ast::AddNode_CallMethodExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_d219(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_ClassBody_9ec4(
    args: *mut vector_Declaration_ptr,
    args_2: *mut vector_ClassFieldExpression,
) -> *mut ClassBody {
    Ast::AddNode_ClassBody(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ClassBody_94bb(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_ClassDeclaration_5d6a(
    args: *mut Identifier,
    args_2: ClassFlags,
    args_3: *mut TypeExpression,
    args_4: *mut optional_string,
    args_5: *mut vector_Declaration_ptr,
    args_6: *mut vector_ClassFieldExpression,
    mut args_7: InstanceTypeConstraints,
) -> *mut ClassDeclaration {
    Ast::AddNode_ClassDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ClassDeclaration_e44f(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            &raw mut args_7,
        ),
    )
}

pub unsafe fn MakeNode_30de(
    args: *mut Expression,
    args_2: *mut Expression,
    args_3: *mut Expression,
) -> *mut ConditionalExpression {
    Ast::AddNode_ConditionalExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_a26a(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_ConstDeclaration_0f44(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
    args_3: *mut Expression,
) -> *mut ConstDeclaration {
    Ast::AddNode_ConstDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ConstDeclaration_ed5f(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_ConstDeclaration_37f7(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
    args_3: *mut IntrinsicCallExpression,
) -> *mut ConstDeclaration {
    Ast::AddNode_ConstDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ConstDeclaration_0ea3(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_ContinueStatement() -> *mut ContinueStatement {
    Ast::AddNode_ContinueStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_e8c1(ContextualVariable_e4cb::Get()),
    )
}

pub unsafe fn MakeNode_2dbc(args: *mut string, mut args_2: IncludeSelector) -> *mut CppIncludeDeclaration {
    Ast::AddNode_CppIncludeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_b8e4(ContextualVariable_e4cb::Get(), args, &raw mut args_2),
    )
}

pub unsafe fn MakeNode_DebugStatement_Kind(args: DebugStatement_Kind) -> *mut DebugStatement {
    Ast::AddNode_DebugStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_DebugStatement_9caf(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_5989(args: *mut Expression) -> *mut DereferenceExpression {
    Ast::AddNode_DereferenceExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_8048(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_e01d(args: *mut Expression, args_2: *mut Expression) -> *mut ElementAccessExpression {
    Ast::AddNode_ElementAccessExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_f05a(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_da61(args: *mut Expression, args_2: *mut IdentifierExpression) -> *mut ElementAccessExpression {
    Ast::AddNode_ElementAccessExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_b386(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_978f(args: *mut AssignmentExpression) -> *mut ExpressionStatement {
    Ast::AddNode_ExpressionStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_96fe(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_09e3(args: *mut Expression) -> *mut ExpressionStatement {
    Ast::AddNode_ExpressionStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_0050(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_a108(args: *mut IdentifierExpression) -> *mut ExpressionStatement {
    Ast::AddNode_ExpressionStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_02b6(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_bbaa(args: *mut TryLabelExpression) -> *mut ExpressionStatement {
    Ast::AddNode_ExpressionStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_237d(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_2755(
    args: *mut Identifier,
    args_2: *mut BasicTypeExpression,
    args_3: *mut string,
) -> *mut ExternConstDeclaration {
    Ast::AddNode_ExternConstDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_8bfc(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_261a(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
    args_3: *mut string,
) -> *mut ExternConstDeclaration {
    Ast::AddNode_ExternConstDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_e08e(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_0b0f(
    args: bool,
    args_2: bool,
    args_3: *mut Identifier,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
) -> *mut ExternalBuiltinDeclaration {
    Ast::AddNode_ExternalBuiltinDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ca99(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4, &raw mut args_5),
    )
}

pub unsafe fn MakeNode_ef22(
    args: bool,
    args_2: *mut string,
    mut args_3: *mut Identifier,
    args_4: *mut optional_string,
    args_5: *mut ParameterList,
    mut args_6: *mut TypeExpression,
    args_7: *mut LabelAndTypesVector,
) -> *mut ExternalMacroDeclaration {
    Ast::AddNode_ExternalMacroDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_c946(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            &raw mut args_3,
            args_4,
            args_5,
            &raw mut args_6,
            args_7,
        ),
    )
}

pub unsafe fn MakeNode_8f8e(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut ParameterList,
    mut args_4: *mut TypeExpression,
) -> *mut ExternalRuntimeDeclaration {
    Ast::AddNode_ExternalRuntimeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_499a(ContextualVariable_e4cb::Get(), args, args_2, args_3, &raw mut args_4),
    )
}

pub unsafe fn MakeNode_8cf2(args: *mut Expression, args_2: *mut Identifier) -> *mut FieldAccessExpression {
    Ast::AddNode_FieldAccessExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_3b3b(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_bcf1(args: f64) -> *mut FloatingPointLiteralExpression {
    Ast::AddNode_FloatingPointLiteralExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_fd87(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_ForLoopStatement_47a2(
    args: optional_Statement_ptr,
    args_2: optional_Expression_ptr,
    args_3: optional_Statement_ptr,
    args_4: *mut Statement,
) -> *mut ForLoopStatement {
    Ast::AddNode_ForLoopStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ForLoopStatement_4921(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_d296(
    args: *mut vector_TypeExpression_ptr,
    mut args_2: *mut TypeExpression,
) -> *mut FunctionTypeExpression {
    Ast::AddNode_FunctionTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_bfbe(ContextualVariable_e4cb::Get(), args, &raw mut args_2),
    )
}

pub unsafe fn MakeNode_fae6(
    args: *mut GenericParameters,
    mut args_2: *mut CallableDeclaration,
) -> *mut GenericCallableDeclaration {
    Ast::AddNode_GenericCallableDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_4137(ContextualVariable_e4cb::Get(), args, &raw mut args_2),
    )
}

pub unsafe fn MakeNode_fc27(
    args: *mut GenericParameters,
    mut args_2: *mut TypeDeclaration,
) -> *mut GenericTypeDeclaration {
    Ast::AddNode_GenericTypeDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_7aac(ContextualVariable_e4cb::Get(), args, &raw mut args_2),
    )
}

pub unsafe fn MakeNode_GotoStatement_d842(
    args: *mut Identifier,
    args_2: *mut vector_Expression_ptr,
) -> *mut GotoStatement {
    Ast::AddNode_GotoStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_GotoStatement_a93b(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_Identifier_const_i8_ptr(args: *const i8) -> *mut Identifier {
    Ast::AddNode_Identifier(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_Identifier_c12c(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_Identifier_string(args: *mut string) -> *mut Identifier {
    Ast::AddNode_Identifier(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_Identifier_8a2e(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_d077(
    args: *mut vector_string,
    mut args_2: *mut Identifier,
    args_3: *mut vector_TypeExpression_ptr,
) -> *mut IdentifierExpression {
    Ast::AddNode_IdentifierExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_d0dd(ContextualVariable_e4cb::Get(), args, &raw mut args_2, args_3),
    )
}

pub unsafe fn MakeNode_f41a(args: *mut vector_string, mut args_2: *mut Identifier) -> *mut IdentifierExpression {
    Ast::AddNode_IdentifierExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_fbaf(ContextualVariable_e4cb::Get(), args, &raw mut args_2),
    )
}

pub unsafe fn MakeNode_cea2(
    args: *mut Identifier,
    args_2: *mut vector_TypeExpression_ptr,
) -> *mut IdentifierExpression {
    Ast::AddNode_IdentifierExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_c50c(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_810f(args: *mut Identifier) -> *mut IdentifierExpression {
    Ast::AddNode_IdentifierExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_119a(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_IfStatement_bool_286b(
    args: bool,
    args_2: *mut Expression,
    args_3: *mut Statement,
    args_4: optional_Statement_ptr,
) -> *mut IfStatement {
    Ast::AddNode_IfStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_IfStatement_3c5a(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_8645(
    args: *mut Expression,
    args_2: IncrementDecrementOperator,
    args_3: bool,
) -> *mut IncrementDecrementExpression {
    Ast::AddNode_IncrementDecrementExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_bcd5(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_f263(args: IntegerLiteral) -> *mut IntegerLiteralExpression {
    Ast::AddNode_IntegerLiteralExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_6ede(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_0a28(
    args: *mut Identifier,
    args_2: *mut vector_TypeExpression_ptr,
    args_3: *mut vector_Expression_ptr,
) -> *mut IntrinsicCallExpression {
    Ast::AddNode_IntrinsicCallExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_323f(ContextualVariable_e4cb::Get(), args, args_2, args_3),
    )
}

pub unsafe fn MakeNode_8d4a(
    args: *mut Identifier,
    args_2: *mut ParameterList,
    mut args_3: *mut TypeExpression,
) -> *mut IntrinsicDeclaration {
    Ast::AddNode_IntrinsicDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_c2da(ContextualVariable_e4cb::Get(), args, args_2, &raw mut args_3),
    )
}

pub unsafe fn MakeNode_4c21(args: *mut Expression, args_2: *mut Expression) -> *mut LogicalAndExpression {
    Ast::AddNode_LogicalAndExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_81b4(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_1fed(args: *mut Expression, args_2: *mut Expression) -> *mut LogicalOrExpression {
    Ast::AddNode_LogicalOrExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ecfe(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_f048(args: *mut string, args_2: *mut vector_Declaration_ptr) -> *mut NamespaceDeclaration {
    Ast::AddNode_NamespaceDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_40a9(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_NewExpression_afda(
    args: *mut TypeExpression,
    args_2: *mut vector_NameAndExpression,
    mut args_3: bool,
) -> *mut NewExpression {
    Ast::AddNode_NewExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_NewExpression_f784(ContextualVariable_e4cb::Get(), args, args_2, &raw mut args_3),
    )
}

pub unsafe fn MakeNode_65c2(args: *const Type) -> *mut PrecomputedTypeExpression {
    Ast::AddNode_PrecomputedTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_3550(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_5b97(args: *mut ClassType) -> *mut PrecomputedTypeExpression {
    Ast::AddNode_PrecomputedTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_34d7(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_ReturnStatement_1cd6(args: optional_Expression_ptr) -> *mut ReturnStatement {
    Ast::AddNode_ReturnStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ReturnStatement_fa73(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_ReturnStatement_Expression_ptr(args: *mut Expression) -> *mut ReturnStatement {
    Ast::AddNode_ReturnStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ReturnStatement_8769(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_ReturnStatement_6a1c(args: *mut IntrinsicCallExpression) -> *mut ReturnStatement {
    Ast::AddNode_ReturnStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_ReturnStatement_a467(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_2620(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut vector_TypeExpression_ptr,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut LabelAndTypesVector,
    mut args_7: *mut ReturnStatement,
) -> *mut SpecializationDeclaration {
    Ast::AddNode_SpecializationDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_83e4(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
            args_6,
            &raw mut args_7,
        ),
    )
}

pub unsafe fn MakeNode_c382(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut vector_TypeExpression_ptr,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut LabelAndTypesVector,
    mut args_7: *mut Statement,
) -> *mut SpecializationDeclaration {
    Ast::AddNode_SpecializationDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_2731(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
            args_6,
            &raw mut args_7,
        ),
    )
}

pub unsafe fn MakeNode_SpreadExpression_Expression_ptr(args: *mut Expression) -> *mut SpreadExpression {
    Ast::AddNode_SpreadExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_SpreadExpression_d48f(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_8304(args: *mut BlockStatement) -> *mut StatementExpression {
    Ast::AddNode_StatementExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_061d(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_b79f(args: *mut Statement) -> *mut StatementExpression {
    Ast::AddNode_StatementExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_67cb(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_StringLiteralExpression_string(args: *mut string) -> *mut StringLiteralExpression {
    Ast::AddNode_StringLiteralExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_43bf(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_a499(
    args: StructFlags,
    args_2: *mut Identifier,
    args_3: *mut vector_Declaration_ptr,
    args_4: *mut vector_StructFieldExpression,
) -> *mut StructDeclaration {
    Ast::AddNode_StructDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_3620(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_StructExpression_c88f(
    args: *mut TypeExpression,
    args_2: *mut vector_NameAndExpression,
) -> *mut StructExpression {
    Ast::AddNode_StructExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_StructExpression_d459(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_9cde(args: *mut CallExpression) -> *mut TailCallStatement {
    Ast::AddNode_TailCallStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_719e(ContextualVariable_e4cb::Get(), args),
    )
}

pub unsafe fn MakeNode_731c(
    args: bool,
    args_2: bool,
    args_3: *mut Identifier,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    mut args_6: bool,
    mut args_7: bool,
    args_8: *mut optional_string,
    mut args_9: optional_Statement_ptr,
) -> *mut TorqueBuiltinDeclaration {
    Ast::AddNode_TorqueBuiltinDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_6104(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
            &raw mut args_6,
            &raw mut args_7,
            args_8,
            &raw mut args_9,
        ),
    )
}

pub unsafe fn MakeNode_e5f5(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut optional_string,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut LabelAndTypesVector,
    mut args_7: bool,
    mut args_8: bool,
    mut args_9: optional_Statement_ptr,
) -> *mut TorqueMacroDeclaration {
    Ast::AddNode_TorqueMacroDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_e5e0(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
            args_6,
            &raw mut args_7,
            &raw mut args_8,
            &raw mut args_9,
        ),
    )
}

pub unsafe fn MakeNode_30a5(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut optional_string,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut LabelAndTypesVector,
    mut args_7: bool,
    mut args_8: bool,
    mut args_9: *mut Statement,
) -> *mut TorqueMacroDeclaration {
    Ast::AddNode_TorqueMacroDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_fa8e(
            ContextualVariable_e4cb::Get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
            args_6,
            &raw mut args_7,
            &raw mut args_8,
            &raw mut args_9,
        ),
    )
}

pub unsafe fn MakeNode_TryHandler_d45b(
    args: TryHandler_HandlerKind,
    args_2: *mut Identifier,
    args_3: *mut ParameterList,
    args_4: *mut BlockStatement,
) -> *mut TryHandler {
    Ast::AddNode_TryHandler(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_TryHandler_f706(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_TryHandler_8a4b(
    args: TryHandler_HandlerKind,
    args_2: *mut Identifier,
    args_3: *mut ParameterList,
    args_4: *mut Statement,
) -> *mut TryHandler {
    Ast::AddNode_TryHandler(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_TryHandler_6250(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_f4b6(args: *mut Expression, args_2: *mut TryHandler) -> *mut TryLabelExpression {
    Ast::AddNode_TryLabelExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_e74e(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_7a17(args: *mut StatementExpression, args_2: *mut TryHandler) -> *mut TryLabelExpression {
    Ast::AddNode_TryLabelExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_13c8(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_cf98(args: *mut Identifier, args_2: *mut TypeExpression) -> *mut TypeAliasDeclaration {
    Ast::AddNode_TypeAliasDeclaration(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_b9a7(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_d533(
    args: *mut BasicTypeExpression,
    args_2: *mut BasicTypeExpression,
) -> *mut UnionTypeExpression {
    Ast::AddNode_UnionTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_a74c(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_ff7f(args: *mut TypeExpression, args_2: *mut BasicTypeExpression) -> *mut UnionTypeExpression {
    Ast::AddNode_UnionTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_1a6a(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_238a(args: *mut TypeExpression, args_2: *mut TypeExpression) -> *mut UnionTypeExpression {
    Ast::AddNode_UnionTypeExpression(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_7d7f(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

pub unsafe fn MakeNode_805d(
    args: bool,
    args_2: *mut Identifier,
    args_3: nullopt_t,
    args_4: *mut Expression,
) -> *mut VarDeclarationStatement {
    Ast::AddNode_VarDeclarationStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_27db(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_1a4f(
    args: bool,
    args_2: *mut Identifier,
    args_3: optional_TypeExpression_ptr,
    args_4: optional_Expression_ptr,
) -> *mut VarDeclarationStatement {
    Ast::AddNode_VarDeclarationStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_b55f(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_1904(
    args: bool,
    args_2: *mut Identifier,
    args_3: optional_TypeExpression_ptr,
    args_4: *mut Expression,
) -> *mut VarDeclarationStatement {
    Ast::AddNode_VarDeclarationStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_8871(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_94b2(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut TypeExpression,
    args_4: *mut Expression,
) -> *mut VarDeclarationStatement {
    Ast::AddNode_VarDeclarationStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_16bf(ContextualVariable_e4cb::Get(), args, args_2, args_3, args_4),
    )
}

pub unsafe fn MakeNode_WhileStatement_ef41(args: *mut Expression, args_2: *mut Statement) -> *mut WhileStatement {
    Ast::AddNode_WhileStatement(
        ContextualVariable_CurrentAst_Ast::Get(),
        make_unique_WhileStatement_5cdd(ContextualVariable_e4cb::Get(), args, args_2),
    )
}

#[inline]
pub unsafe fn MakeFieldAccessExpression(object: *mut Expression, field: *mut string) -> *mut FieldAccessExpression {
    rt::temp!(t_1, string);
    MakeNode_8cf2(
        object,
        MakeNode_Identifier_string({
            string::__Cr_ctor_string_ref_c350e(t_1.p(), field);
            t_1.live()
        }),
    )
}

#[inline]
pub unsafe fn MakeIdentifierExpression_vector_string(
    namespace_qualification: *mut vector_string,
    name: *mut string,
    args: *mut vector_TypeExpression_ptr,
) -> *mut IdentifierExpression {
    rt::temp!(t_2, vector_string);
    rt::temp!(t_1, string);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    MakeNode_d077(
        {
            *t_2.p() = vector_string::__Cr_new_vector_string_ref_06d32(namespace_qualification);
            t_2.live()
        },
        MakeNode_Identifier_string({
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            t_1.live()
        }),
        {
            *t_3.p() = vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(args);
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn MakeIdentifierExpression(name: *mut string) -> *mut IdentifierExpression {
    rt::temp!(t_2, vector_string);
    rt::temp!(t_1, string);
    rt::temp!(t_3, vector_TypeExpression_ptr);
    MakeIdentifierExpression_vector_string(
        {
            *t_2.p() = vector_string::__Cr_new_47bef();
            t_2.live()
        },
        {
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            t_1.live()
        },
        {
            *t_3.p() = vector_TypeExpression_ptr::new();
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn MakeCallExpression_IdentifierExpression_ptr(
    callee: *mut IdentifierExpression,
    arguments: *mut vector_Expression_ptr,
    labels: *mut vector_Identifier_ptr,
) -> *mut CallExpression {
    MakeNode_CallExpression_dc5e(
        callee,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(arguments)).0,
        &mut rt::scoped(vector_Identifier_ptr::new_vector_Identifier_ptr_ref(labels)).0,
    )
}

#[inline]
pub unsafe fn MakeCallExpression(
    callee: *mut string,
    arguments: *mut vector_Expression_ptr,
    labels: *mut vector_Identifier_ptr,
) -> *mut CallExpression {
    rt::temp!(t_1, string);
    rt::temp!(t_2, vector_Expression_ptr);
    rt::temp!(t_3, vector_Identifier_ptr);
    MakeCallExpression_IdentifierExpression_ptr(
        MakeIdentifierExpression({
            string::__Cr_ctor_string_ref_c350e(t_1.p(), callee);
            t_1.live()
        }),
        {
            *t_2.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(arguments);
            t_2.live()
        },
        {
            *t_3.p() = vector_Identifier_ptr::new_vector_Identifier_ptr_ref(labels);
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn MakeConstDeclarationStatement(
    name: *mut string,
    initializer: *mut Expression,
) -> *mut VarDeclarationStatement {
    rt::temp!(t_1, string);
    MakeNode_1904(
        true,
        MakeNode_Identifier_string({
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            t_1.live()
        }),
        optional_TypeExpression_ptr::new(),
        initializer,
    )
}
