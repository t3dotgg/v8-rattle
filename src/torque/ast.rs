// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ast.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::map::MapSourceIdSet;
use crate::lib::memory::{
    MakeUnique, MakeUnique_2, MakeUnique_3, MakeUnique_4, MakeUnique_5, UniquePtrAssumeTypeImpossibleExpression,
    UniquePtrAstNode, UniquePtrBreakStatement, UniquePtrConditionalExpression, UniquePtrConstDeclaration,
    UniquePtrContinueStatement, UniquePtrDebugStatement, UniquePtrDereferenceExpression,
    UniquePtrElementAccessExpression, UniquePtrExpressionStatement, UniquePtrFieldAccessExpression,
    UniquePtrFloatingPointLiteralExpression, UniquePtrIncrementDecrementExpression, UniquePtrIntegerLiteralExpression,
    UniquePtrLogicalAndExpression, UniquePtrLogicalOrExpression, UniquePtrPrecomputedTypeExpression,
    UniquePtrReturnStatement, UniquePtrSpreadExpression, UniquePtrStatementExpression,
    UniquePtrStringLiteralExpression, UniquePtrTailCallStatement, UniquePtrTryLabelExpression,
    UniquePtrTypeAliasDeclaration, UniquePtrUnionTypeExpression, UniquePtrWhileStatement, allocator, default_delete,
    make_unique_with_args_0, make_unique_with_args_0_identifier, make_unique_with_args_0_ptr,
    make_unique_with_args_0_ptr_vector, make_unique_with_args_move_source_position, make_unique_with_args_ptr_move,
    make_unique_with_args_source_position, make_unique_with_args_source_position_2,
    make_unique_with_args_source_position_ptr, make_unique_with_args_source_position_ptr_2,
    make_unique_with_args_string_move, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseAnnotationParameter, OptionalStringBasicString, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_string};
use crate::lib::set::SetSourceId;
use crate::lib::string::{basic_string, eq_str};
use crate::lib::vector::{
    VectorAstNode, VectorBitFieldDeclaration, VectorClassFieldExpression, VectorConditionalAnnotation,
    VectorDeclarationPtrAllocator, VectorEnumDescription, VectorEnumDescriptionEntry, VectorExpressionPtrAllocator_2,
    VectorGenericParameter, VectorIdentifier_2, VectorLabelAndTypes, VectorNameAndExpression,
    VectorNameAndTypeExpression, VectorStatementPtrAllocator_2, VectorStringAllocator, VectorStructFieldExpression,
    VectorTypeExpression, VectorTypeswitchCase, vector,
};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{cmp_eq_impl_bool, v8_fatal};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag, FieldSynchronization, StructFlag, is_constexpr_name};
use crate::src::torque::copies::lib::memory::{
    make_unique_assignment_expression_identifier_expression, make_unique_block_statement, make_unique_class_body,
    make_unique_class_declaration, make_unique_const_declaration, make_unique_extern_const_declaration,
    make_unique_external_builtin_declaration, make_unique_external_macro_declaration,
    make_unique_external_runtime_declaration, make_unique_goto_statement, make_unique_identifier,
    make_unique_identifier_expression_identifier, make_unique_identifier_expression_string,
    make_unique_namespace_declaration, make_unique_precomputed_type_expression,
    make_unique_return_statement_expression, make_unique_return_statement_intrinsic_call_expression,
    make_unique_torque_builtin_declaration, make_unique_try_label_expression, make_unique_union_type_expression,
};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceId, SourcePosition};
use crate::src::torque::types::{ClassType, Type};
use crate::src::torque::utils::{MessageBuilder, error};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode {
    pub vptr: *const rt::Table,
    pub kind: AstNodeKind,
    pub pos: SourcePosition,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AstNodeKind {
    CallExpression,
    CallMethodExpression,
    IntrinsicCallExpression,
    StructExpression,
    LogicalOrExpression,
    LogicalAndExpression,
    SpreadExpression,
    ConditionalExpression,
    IdentifierExpression,
    StringLiteralExpression,
    IntegerLiteralExpression,
    FloatingPointLiteralExpression,
    FieldAccessExpression,
    ElementAccessExpression,
    DereferenceExpression,
    AssignmentExpression,
    IncrementDecrementExpression,
    NewExpression,
    AssumeTypeImpossibleExpression,
    StatementExpression,
    TryLabelExpression,
    BasicTypeExpression,
    FunctionTypeExpression,
    PrecomputedTypeExpression,
    UnionTypeExpression,
    BlockStatement,
    ExpressionStatement,
    IfStatement,
    WhileStatement,
    TypeswitchStatement,
    ForLoopStatement,
    BreakStatement,
    ContinueStatement,
    ReturnStatement,
    DebugStatement,
    AssertStatement,
    TailCallStatement,
    VarDeclarationStatement,
    GotoStatement,
    AbstractTypeDeclaration,
    TypeAliasDeclaration,
    BitFieldStructDeclaration,
    ClassDeclaration,
    StructDeclaration,
    GenericCallableDeclaration,
    GenericTypeDeclaration,
    SpecializationDeclaration,
    ExternConstDeclaration,
    NamespaceDeclaration,
    ConstDeclaration,
    CppIncludeDeclaration,
    TorqueMacroDeclaration,
    TorqueBuiltinDeclaration,
    ExternalMacroDeclaration,
    ExternalBuiltinDeclaration,
    ExternalRuntimeDeclaration,
    IntrinsicDeclaration,
    Identifier,
    TryHandler,
    ClassBody,
}

impl AstNode {
    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        Self { vptr: &raw const AST_NODE_VTABLE.0.0.slots as *const rt::Table, kind, pos }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

pub static AST_NODE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque7AstNodeE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeVtable {
    pub destroy: unsafe fn(*mut AstNode),
    pub delete: unsafe fn(*mut AstNode),
}

impl rt::Destroy for AstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AstNode) { AstNode::destroy(this) }
}

pub static AST_NODE_VTABLE: rt::Const<(rt::VTable<AstNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AST_NODE_TYPE_INFO.p(),
    slots: AstNodeVtable {
        destroy: AstNode::destroy,
        delete: |p0| unsafe {
            AstNode::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeClassCheck {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: AstNode,
}

impl Expression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNode::destroy(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Self>,
    ) {
        // TODO(szuend): Hoist this up to AstNode and make it a
        //               general Ast visitor.
    }
}

pub static EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10ExpressionE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionVtable {
    pub destroy: unsafe fn(*mut Expression),
    pub delete: unsafe fn(*mut Expression),
    pub visit_all_sub_expressions: unsafe fn(*mut Expression, *mut function<*const __policy_storage, *mut Expression>),
}

impl rt::Destroy for Expression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expression) { Expression::destroy(this) }
}

pub static EXPRESSION_VTABLE: rt::Const<(rt::VTable<ExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ExpressionVtable {
        destroy: Expression::destroy,
        delete: |p0| unsafe {
            Expression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_all_sub_expressions: Expression::visit_all_sub_expressions,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationExpression {
    pub base: Expression,
}

impl LocationExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: Expression::new(kind, pos) };
        this.base.base.vptr = &raw const LOCATION_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !AstNodeClassCheck::is_instance_of::<true, false>(node) {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }
}

pub static LOCATION_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18LocationExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationExpressionVtable {
    pub destroy: unsafe fn(*mut LocationExpression),
    pub delete: unsafe fn(*mut LocationExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut LocationExpression, *mut function<*const __policy_storage, *mut Expression>),
}

impl rt::Destroy for LocationExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocationExpression) { LocationExpression::destroy(this) }
}

pub static LOCATION_EXPRESSION_VTABLE: rt::Const<(rt::VTable<LocationExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOCATION_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LocationExpressionVtable {
            destroy: LocationExpression::destroy,
            delete: |p0| unsafe {
                LocationExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Expression::visit_all_sub_expressions(p0 as *mut Expression, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpression {
    pub base: AstNode,
}

impl TypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNode::destroy(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque14TypeExpressionE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpressionVtable {
    pub destroy: unsafe fn(*mut TypeExpression),
    pub delete: unsafe fn(*mut TypeExpression),
}

impl rt::Destroy for TypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeExpression) { TypeExpression::destroy(this) }
}

pub static TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<TypeExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeExpressionVtable {
        destroy: TypeExpression::destroy,
        delete: |p0| unsafe {
            TypeExpression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
}

impl Declaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNode::destroy(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque11DeclarationE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationVtable {
    pub destroy: unsafe fn(*mut Declaration),
    pub delete: unsafe fn(*mut Declaration),
}

impl rt::Destroy for Declaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declaration) { Declaration::destroy(this) }
}

pub static DECLARATION_VTABLE: rt::Const<(rt::VTable<DeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DeclarationVtable {
        destroy: Declaration::destroy,
        delete: |p0| unsafe {
            Declaration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: AstNode,
}

impl Statement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNode::destroy(this as *mut AstNode); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.base.vptr = &raw const STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9StatementE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementVtable {
    pub destroy: unsafe fn(*mut Statement),
    pub delete: unsafe fn(*mut Statement),
}

impl rt::Destroy for Statement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Statement) { Statement::destroy(this) }
}

pub static STATEMENT_VTABLE: rt::Const<(rt::VTable<StatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StatementVtable {
        destroy: Statement::destroy,
        delete: |p0| unsafe {
            Statement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceDeclaration {
    pub base: Declaration,
    pub declarations: VectorDeclarationPtrAllocator,
    pub name: basic_string<i8>,
}

impl NamespaceDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const NAMESPACE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).name);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).declarations);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::NamespaceDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut basic_string<i8>,
        declarations: *mut VectorDeclarationPtrAllocator,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const NAMESPACE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).declarations = VectorDeclarationPtrAllocator::new_move(declarations);

        <basic_string<i8>>::construct_copy(&raw mut (*this).name, name);
    }
}

pub static NAMESPACE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20NamespaceDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceDeclarationVtable {
    pub destroy: unsafe fn(*mut NamespaceDeclaration),
    pub delete: unsafe fn(*mut NamespaceDeclaration),
}

pub static NAMESPACE_DECLARATION_VTABLE: rt::Const<(rt::VTable<NamespaceDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: NAMESPACE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: NamespaceDeclarationVtable {
            destroy: NamespaceDeclaration::destroy,
            delete: |p0| unsafe {
                NamespaceDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescription {
    pub pos: SourcePosition,
    pub name: basic_string<i8>,
    pub constexpr_generates: basic_string<i8>,
    pub is_open: bool,
    pub entries: VectorEnumDescriptionEntry,
}

impl EnumDescription {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).pos = (*p1).pos;
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::construct_move(&raw mut (*this).constexpr_generates, &raw mut (*p1).constexpr_generates);
        (*this).is_open = (*p1).is_open;
        (*this).entries = VectorEnumDescriptionEntry::new_move(&raw mut (*p1).entries);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorEnumDescriptionEntry::destroy_8(&raw mut (*this).entries);
        <basic_string<i8>>::destroy(&raw mut (*this).constexpr_generates);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl ConstructCopy<*mut EnumDescription, 0, (), (), (), (), (), (), (), (), (), (), 0> for EnumDescription {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { EnumDescription::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EnumDescription::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescriptionEntry {
    pub name: basic_string<i8>,
    pub alias_entry: basic_string<i8>,
}

impl EnumDescriptionEntry {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut basic_string<i8>, alias_entry: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        <basic_string<i8>>::construct_move(&raw mut (*this).alias_entry, alias_entry);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        <basic_string<i8>>::construct_move(&raw mut (*this).alias_entry, &raw mut (*p1).alias_entry);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).alias_entry);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl EnumDescription {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut basic_string<i8>,
        constexpr_generates: *mut basic_string<i8>,
        is_open: bool,
        entries: *mut VectorEnumDescriptionEntry,
    ) {
        (*this).pos = pos;
        <basic_string<i8>>::construct_move(&raw mut (*this).name, name);

        <basic_string<i8>>::construct_move(&raw mut (*this).constexpr_generates, constexpr_generates);

        (*this).is_open = is_open;
        (*this).entries = VectorEnumDescriptionEntry::new_move(entries);
    }
}

impl rt::Destroy for EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumDescription) { EnumDescription::destroy(this) }
}

impl ConstructCopy<*mut EnumDescriptionEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for EnumDescriptionEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { EnumDescriptionEntry::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for EnumDescriptionEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EnumDescriptionEntry::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ast {
    pub declarations: VectorDeclarationPtrAllocator,
    pub nodes: VectorAstNode,
    pub declared_imports: MapSourceIdSet,
    pub enum_descriptions: VectorEnumDescription,
}

impl Ast {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).declarations = VectorDeclarationPtrAllocator::new_move(&raw mut (*p1).declarations);
        (*this).nodes = VectorAstNode::new_move(&raw mut (*p1).nodes);
        MapSourceIdSet::construct_move(&raw mut (*this).declared_imports, &raw mut (*p1).declared_imports);
        (*this).enum_descriptions = VectorEnumDescription::new_move(&raw mut (*p1).enum_descriptions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorEnumDescription::destroy_8(&raw mut (*this).enum_descriptions);
        MapSourceIdSet::destroy_source_id(&raw mut (*this).declared_imports);
        VectorAstNode::destroy_8(&raw mut (*this).nodes);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).declarations);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Ast {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Ast::destroy(this) }
}

impl Ast {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).declarations = VectorDeclarationPtrAllocator::new();
        (*this).nodes = VectorAstNode::new();
        MapSourceIdSet::construct(&raw mut (*this).declared_imports);
        (*this).enum_descriptions = VectorEnumDescription::new();
    }

    #[inline]
    pub unsafe fn declarations(this: *mut Self) -> *mut VectorDeclarationPtrAllocator { &raw mut (*this).declarations }

    #[inline]
    pub unsafe fn add_node<T: Copy>(this: *mut Self, mut node: unique_ptr<T, default_delete<T>>) -> *mut T
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _node = rt::guard(&raw mut node);
        let result: *mut T = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr::<unique_ptr<T, default_delete<T>>, T>(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_assume_type_impossible_expression(
        this: *mut Self,
        mut node: UniquePtrAssumeTypeImpossibleExpression,
    ) -> *mut AssumeTypeImpossibleExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut AssumeTypeImpossibleExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_assume_type_impossible_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_break_statement(this: *mut Self, mut node: UniquePtrBreakStatement) -> *mut BreakStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut BreakStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_break_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_conditional_expression(
        this: *mut Self,
        mut node: UniquePtrConditionalExpression,
    ) -> *mut ConditionalExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConditionalExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_conditional_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_const_declaration(
        this: *mut Self,
        mut node: UniquePtrConstDeclaration,
    ) -> *mut ConstDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConstDeclaration = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_const_declaration(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_continue_statement(
        this: *mut Self,
        mut node: UniquePtrContinueStatement,
    ) -> *mut ContinueStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ContinueStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_continue_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_debug_statement(this: *mut Self, mut node: UniquePtrDebugStatement) -> *mut DebugStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut DebugStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_debug_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_dereference_expression(
        this: *mut Self,
        mut node: UniquePtrDereferenceExpression,
    ) -> *mut DereferenceExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut DereferenceExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_dereference_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_element_access_expression(
        this: *mut Self,
        mut node: UniquePtrElementAccessExpression,
    ) -> *mut ElementAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ElementAccessExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_element_access_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_expression_statement(
        this: *mut Self,
        mut node: UniquePtrExpressionStatement,
    ) -> *mut ExpressionStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExpressionStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_expression_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_field_access_expression(
        this: *mut Self,
        mut node: UniquePtrFieldAccessExpression,
    ) -> *mut FieldAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FieldAccessExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_field_access_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_floating_point_literal_expression(
        this: *mut Self,
        mut node: UniquePtrFloatingPointLiteralExpression,
    ) -> *mut FloatingPointLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FloatingPointLiteralExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_floating_point_literal_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_increment_decrement_expression(
        this: *mut Self,
        mut node: UniquePtrIncrementDecrementExpression,
    ) -> *mut IncrementDecrementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IncrementDecrementExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_increment_decrement_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_integer_literal_expression(
        this: *mut Self,
        mut node: UniquePtrIntegerLiteralExpression,
    ) -> *mut IntegerLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IntegerLiteralExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_integer_literal_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_and_expression(
        this: *mut Self,
        mut node: UniquePtrLogicalAndExpression,
    ) -> *mut LogicalAndExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalAndExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_logical_and_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_or_expression(
        this: *mut Self,
        mut node: UniquePtrLogicalOrExpression,
    ) -> *mut LogicalOrExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalOrExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_logical_or_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_precomputed_type_expression(
        this: *mut Self,
        mut node: UniquePtrPrecomputedTypeExpression,
    ) -> *mut PrecomputedTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut PrecomputedTypeExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_precomputed_type_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_return_statement(
        this: *mut Self,
        mut node: UniquePtrReturnStatement,
    ) -> *mut ReturnStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ReturnStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_return_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_spread_expression(
        this: *mut Self,
        mut node: UniquePtrSpreadExpression,
    ) -> *mut SpreadExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut SpreadExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_spread_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_statement_expression(
        this: *mut Self,
        mut node: UniquePtrStatementExpression,
    ) -> *mut StatementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StatementExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_statement_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_string_literal_expression(
        this: *mut Self,
        mut node: UniquePtrStringLiteralExpression,
    ) -> *mut StringLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StringLiteralExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_string_literal_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_tail_call_statement(
        this: *mut Self,
        mut node: UniquePtrTailCallStatement,
    ) -> *mut TailCallStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut TailCallStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_tail_call_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_try_label_expression(
        this: *mut Self,
        mut node: UniquePtrTryLabelExpression,
    ) -> *mut TryLabelExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut TryLabelExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_try_label_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_type_alias_declaration(
        this: *mut Self,
        mut node: UniquePtrTypeAliasDeclaration,
    ) -> *mut TypeAliasDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut TypeAliasDeclaration = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_type_alias_declaration(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_union_type_expression(
        this: *mut Self,
        mut node: UniquePtrUnionTypeExpression,
    ) -> *mut UnionTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut UnionTypeExpression = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_union_type_expression(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_while_statement(this: *mut Self, mut node: UniquePtrWhileStatement) -> *mut WhileStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut WhileStatement = node.get();
        VectorAstNode::push_back_move_move_9(
            &raw mut (*this).nodes,
            &mut rt::scoped(UniquePtrAstNode::from_unique_ptr_while_statement(&raw mut node)).0,
        );
        result
    }

    #[inline]
    pub unsafe fn declare_import_for_current_file(this: *mut Self, import_id: SourceId) {
        SetSourceId::insert_source_id(
            MapSourceIdSet::index_3(
                &raw mut (*this).declared_imports,
                &raw const (*ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()).source,
            ),
            &raw const import_id,
        );
    }

    #[inline]
    pub unsafe fn add_enum_description(this: *mut Self, description: *mut EnumDescription) {
        rt::local!(name, basic_string<i8>);
        <basic_string<i8>>::construct_copy(name, &raw const (*description).name);
        let _name = rt::guard(name);
        // Suppress unused in release.
        VectorEnumDescription::push_back_move_move_10(&raw mut (*this).enum_descriptions, description);
    }

    #[inline]
    pub unsafe fn enum_descriptions(this: *mut Self) -> *mut VectorEnumDescription {
        &raw mut (*this).enum_descriptions
    }
}

impl rt::Destroy for Ast {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ast) { Ast::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl Construct for Ast {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Ast::construct(this) }
}

pub trait AddNode_2<T>: Sized {
    unsafe fn add_node(this: *mut Ast, node: unique_ptr<T, default_delete<T>>) -> *mut T;
}

pub trait AddNode<T>: Sized {
    unsafe fn add_node(this: *mut Ast, node: unique_ptr<T, default_delete<T>>) -> *mut T;
}

impl AddNode_2<BreakStatement> for Ast {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: UniquePtrBreakStatement) -> *mut BreakStatement {
        Ast::add_node_break_statement(this, node)
    }
}

impl AddNode<ConditionalExpression> for Ast {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: UniquePtrConditionalExpression) -> *mut ConditionalExpression {
        Ast::add_node_conditional_expression(this, node)
    }
}

impl AddNode<ConstDeclaration> for Ast {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: UniquePtrConstDeclaration) -> *mut ConstDeclaration {
        Ast::add_node_const_declaration(this, node)
    }
}

impl AddNode_2<ContinueStatement> for Ast {
    #[inline(always)]
    unsafe fn add_node(this: *mut Self, node: UniquePtrContinueStatement) -> *mut ContinueStatement {
        Ast::add_node_continue_statement(this, node)
    }
}

impl AddNode<IncrementDecrementExpression> for Ast {
    #[inline(always)]
    unsafe fn add_node(
        this: *mut Self,
        node: UniquePtrIncrementDecrementExpression,
    ) -> *mut IncrementDecrementExpression {
        Ast::add_node_increment_decrement_expression(this, node)
    }
}

pub static THIS_PARAMETER_NAME: rt::Const<*const i8> = rt::Const::new(c"this".as_ptr());

/// A Identifier is a string with a SourcePosition attached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: AstNode,
    pub value: basic_string<i8>,
}

impl Identifier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const IDENTIFIER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).value);
        AstNode::destroy(this as *mut AstNode);
    }

    pub const KIND: AstNodeKind = AstNodeKind::Identifier;

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: SourcePosition, identifier: *mut basic_string<i8>) {
        *(this as *mut AstNode) = AstNode::new(Self::KIND, pos);

        (*this).base.vptr = &raw const IDENTIFIER_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).value, identifier);
    }
}

pub static IDENTIFIER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10IdentifierE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierVtable {
    pub destroy: unsafe fn(*mut Identifier),
    pub delete: unsafe fn(*mut Identifier),
}

pub static IDENTIFIER_VTABLE: rt::Const<(rt::VTable<IdentifierVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IDENTIFIER_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: IdentifierVtable {
        destroy: Identifier::destroy,
        delete: |p0| unsafe {
            Identifier::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait Construct_3: Sized {
    unsafe fn construct(this: *mut Self, pos: SourcePosition, identifier: *mut basic_string<i8>);
}

impl Construct_3 for Identifier {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, pos: SourcePosition, identifier: *mut basic_string<i8>) {
        Identifier::construct(this, pos, identifier)
    }
}

#[inline]
pub unsafe fn print_identifier(os: *mut basic_ostream, id: *mut Identifier) -> *mut basic_ostream {
    print_string(os, &raw const (*id).value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpression {
    pub base: LocationExpression,
    pub namespace_qualification: VectorStringAllocator,
    pub name: *mut Identifier,
    pub generic_arguments: VectorTypeExpression,
}

impl IdentifierExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const IDENTIFIER_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeExpression::destroy_3(&raw mut (*this).generic_arguments);
        VectorStringAllocator::destroy_8(&raw mut (*this).namespace_qualification);
        LocationExpression::destroy(this as *mut LocationExpression);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IdentifierExpression;

    #[inline]
    pub unsafe fn with_namespace_qualification(
        pos: SourcePosition,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut Identifier,
        args: *mut VectorTypeExpression,
    ) -> Self {
        let mut this = Self {
            base: LocationExpression::new(Self::KIND, pos),
            namespace_qualification: VectorStringAllocator::new_move(namespace_qualification),
            name,
            generic_arguments: VectorTypeExpression::new_move(args),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IDENTIFIER_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier, args: *mut VectorTypeExpression) -> Self {
        Self::with_namespace_qualification(
            pos,
            &mut rt::scoped(VectorStringAllocator::new()).0,
            name,
            &mut rt::scoped(VectorTypeExpression::new_move(args)).0,
        )
    }

    #[inline]
    pub unsafe fn is_this(this: *const Self) -> bool {
        eq_str(&raw const (*(*this).name).value, *THIS_PARAMETER_NAME.p())
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static IDENTIFIER_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IdentifierExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpressionVtable {
    pub destroy: unsafe fn(*mut IdentifierExpression),
    pub delete: unsafe fn(*mut IdentifierExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut IdentifierExpression, *mut function<*const __policy_storage, *mut Expression>),
}

impl rt::Destroy for IdentifierExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut IdentifierExpression) { IdentifierExpression::destroy(this) }
}

pub static IDENTIFIER_EXPRESSION_VTABLE: rt::Const<(rt::VTable<IdentifierExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IDENTIFIER_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IdentifierExpressionVtable {
            destroy: IdentifierExpression::destroy,
            delete: |p0| unsafe {
                IdentifierExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: IdentifierExpression::visit_all_sub_expressions,
        },
    },));

pub trait New_6: Sized {
    unsafe fn new(
        pos: SourcePosition,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut Identifier,
        args: *mut VectorTypeExpression,
    ) -> Self;
}

impl New_6 for IdentifierExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut Identifier,
        args: *mut VectorTypeExpression,
    ) -> Self {
        IdentifierExpression::with_namespace_qualification(pos, namespace_qualification, name, args)
    }
}

pub trait New_3<T, U>: Sized {
    unsafe fn new(pos: SourcePosition, name: T, args: *mut vector<U, allocator<U>>) -> Self;
}

impl New_3<*mut Identifier, *mut TypeExpression> for IdentifierExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, name: *mut Identifier, args: *mut VectorTypeExpression) -> Self {
        IdentifierExpression::new(pos, name, args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpression {
    pub base: Expression,
    pub name: *mut Identifier,
    pub generic_arguments: VectorTypeExpression,
    pub arguments: VectorExpressionPtrAllocator_2,
}

impl IntrinsicCallExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const INTRINSIC_CALL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorExpressionPtrAllocator_2::destroy_3(&raw mut (*this).arguments);
        VectorTypeExpression::destroy_3(&raw mut (*this).generic_arguments);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IntrinsicCallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        generic_arguments: *mut VectorTypeExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            name,
            generic_arguments: VectorTypeExpression::new_move(generic_arguments),
            arguments: VectorExpressionPtrAllocator_2::new_move(arguments),
        };
        this.base.base.vptr = &raw const INTRINSIC_CALL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for argument in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*this).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*this).arguments).__i,
        ) {
            ((**(argument as *const *const ExpressionVtable)).visit_all_sub_expressions)(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static INTRINSIC_CALL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23IntrinsicCallExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpressionVtable {
    pub destroy: unsafe fn(*mut IntrinsicCallExpression),
    pub delete: unsafe fn(*mut IntrinsicCallExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut IntrinsicCallExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static INTRINSIC_CALL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<IntrinsicCallExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: INTRINSIC_CALL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntrinsicCallExpressionVtable {
            destroy: IntrinsicCallExpression::destroy,
            delete: |p0| unsafe {
                IntrinsicCallExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: IntrinsicCallExpression::visit_all_sub_expressions,
        },
    },));

pub trait New_7<T, U, V>: Sized {
    unsafe fn new(
        pos: SourcePosition,
        callee: *mut T,
        arguments: *mut vector<*mut U, allocator<*mut U>>,
        labels: *mut vector<*mut V, allocator<*mut V>>,
    ) -> Self;
}

impl New_7<Identifier, TypeExpression, Expression> for IntrinsicCallExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        generic_arguments: *mut VectorTypeExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
    ) -> Self {
        IntrinsicCallExpression::new(pos, name, generic_arguments, arguments)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpression {
    pub base: Expression,
    pub target: *mut Expression,
    pub method: *mut IdentifierExpression,
    pub arguments: VectorExpressionPtrAllocator_2,
    pub labels: VectorIdentifier_2,
}

impl CallMethodExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALL_METHOD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorIdentifier_2::destroy_3(&raw mut (*this).labels);
        VectorExpressionPtrAllocator_2::destroy_3(&raw mut (*this).arguments);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::CallMethodExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        target: *mut Expression,
        method: *mut IdentifierExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
        labels: *mut VectorIdentifier_2,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            target,
            method,
            arguments: VectorExpressionPtrAllocator_2::new_move(arguments),
            labels: VectorIdentifier_2::new_move(labels),
        };
        this.base.base.vptr = &raw const CALL_METHOD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).target as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).target,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        IdentifierExpression::visit_all_sub_expressions(
            (*this).method,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        for argument in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*this).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*this).arguments).__i,
        ) {
            ((**(argument as *const *const ExpressionVtable)).visit_all_sub_expressions)(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static CALL_METHOD_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20CallMethodExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpressionVtable {
    pub destroy: unsafe fn(*mut CallMethodExpression),
    pub delete: unsafe fn(*mut CallMethodExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut CallMethodExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static CALL_METHOD_EXPRESSION_VTABLE: rt::Const<(rt::VTable<CallMethodExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALL_METHOD_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallMethodExpressionVtable {
            destroy: CallMethodExpression::destroy,
            delete: |p0| unsafe {
                CallMethodExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: CallMethodExpression::visit_all_sub_expressions,
        },
    },));

pub trait New_8<T, U, V, W>: Sized {
    unsafe fn new(
        pos: SourcePosition,
        target: T,
        method: *mut U,
        arguments: *mut vector<*mut V, allocator<*mut V>>,
        labels: *mut vector<W, allocator<W>>,
    ) -> Self;
}

impl New_8<*mut Expression, IdentifierExpression, Expression, *mut Identifier> for CallMethodExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        target: *mut Expression,
        method: *mut IdentifierExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
        labels: *mut VectorIdentifier_2,
    ) -> Self {
        CallMethodExpression::new(pos, target, method, arguments, labels)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    pub callee: *mut IdentifierExpression,
    pub arguments: VectorExpressionPtrAllocator_2,
    pub labels: VectorIdentifier_2,
}

impl CallExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorIdentifier_2::destroy_3(&raw mut (*this).labels);
        VectorExpressionPtrAllocator_2::destroy_3(&raw mut (*this).arguments);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::CallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        callee: *mut IdentifierExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
        labels: *mut VectorIdentifier_2,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            callee,
            arguments: VectorExpressionPtrAllocator_2::new_move(arguments),
            labels: VectorIdentifier_2::new_move(labels),
        };
        this.base.base.vptr = &raw const CALL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        IdentifierExpression::visit_all_sub_expressions(
            (*this).callee,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        for argument in rt::values(
            VectorExpressionPtrAllocator_2::begin(&raw mut (*this).arguments).__i,
            VectorExpressionPtrAllocator_2::end(&raw mut (*this).arguments).__i,
        ) {
            ((**(argument as *const *const ExpressionVtable)).visit_all_sub_expressions)(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static CALL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14CallExpressionE", EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpressionVtable {
    pub destroy: unsafe fn(*mut CallExpression),
    pub delete: unsafe fn(*mut CallExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut CallExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static CALL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<CallExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CALL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CallExpressionVtable {
        destroy: CallExpression::destroy,
        delete: |p0| unsafe {
            CallExpression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_all_sub_expressions: CallExpression::visit_all_sub_expressions,
    },
},));

impl New_7<IdentifierExpression, Expression, Identifier> for CallExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        callee: *mut IdentifierExpression,
        arguments: *mut VectorExpressionPtrAllocator_2,
        labels: *mut VectorIdentifier_2,
    ) -> Self {
        CallExpression::new(pos, callee, arguments, labels)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndExpression {
    pub name: *mut Identifier,
    pub expression: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructExpression {
    pub base: Expression,
    pub type_: *mut TypeExpression,
    pub initializers: VectorNameAndExpression,
}

impl StructExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const STRUCT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorNameAndExpression::destroy_3(&raw mut (*this).initializers);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StructExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut VectorNameAndExpression,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            type_,
            initializers: VectorNameAndExpression::new_move(initializers),
        };
        this.base.base.vptr = &raw const STRUCT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for initializer in rt::each(
            VectorNameAndExpression::begin(&raw mut (*this).initializers).__i,
            VectorNameAndExpression::end(&raw mut (*this).initializers).__i,
        ) {
            ((**((*initializer).expression as *const *const ExpressionVtable)).visit_all_sub_expressions)(
                (*initializer).expression,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static STRUCT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16StructExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructExpressionVtable {
    pub destroy: unsafe fn(*mut StructExpression),
    pub delete: unsafe fn(*mut StructExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut StructExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static STRUCT_EXPRESSION_VTABLE: rt::Const<(rt::VTable<StructExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: STRUCT_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: StructExpressionVtable {
        destroy: StructExpression::destroy,
        delete: |p0| unsafe {
            StructExpression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_all_sub_expressions: StructExpression::visit_all_sub_expressions,
    },
},));

impl New_3<*mut TypeExpression, NameAndExpression> for StructExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, type_: *mut TypeExpression, initializers: *mut VectorNameAndExpression) -> Self {
        StructExpression::new(pos, type_, initializers)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalOrExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalOrExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.base.base.vptr = &raw const LOGICAL_OR_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).left as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).left,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).right as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).right,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static LOGICAL_OR_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19LogicalOrExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpressionVtable {
    pub destroy: unsafe fn(*mut LogicalOrExpression),
    pub delete: unsafe fn(*mut LogicalOrExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut LogicalOrExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static LOGICAL_OR_EXPRESSION_VTABLE: rt::Const<(rt::VTable<LogicalOrExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOGICAL_OR_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LogicalOrExpressionVtable {
            destroy: LogicalOrExpression::destroy,
            delete: |p0| unsafe {
                LogicalOrExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: LogicalOrExpression::visit_all_sub_expressions,
        },
    },));

pub trait New_2<T, U>: Sized {
    unsafe fn new(pos: SourcePosition, left: *mut T, right: *mut U) -> Self;
}

impl New_2<Expression, Expression> for LogicalOrExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        LogicalOrExpression::new(pos, left, right)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalAndExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalAndExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.base.base.vptr = &raw const LOGICAL_AND_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).left as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).left,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).right as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).right,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static LOGICAL_AND_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20LogicalAndExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpressionVtable {
    pub destroy: unsafe fn(*mut LogicalAndExpression),
    pub delete: unsafe fn(*mut LogicalAndExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut LogicalAndExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static LOGICAL_AND_EXPRESSION_VTABLE: rt::Const<(rt::VTable<LogicalAndExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOGICAL_AND_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: LogicalAndExpressionVtable {
            destroy: LogicalAndExpression::destroy,
            delete: |p0| unsafe {
                LogicalAndExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: LogicalAndExpression::visit_all_sub_expressions,
        },
    },));

impl New_2<Expression, Expression> for LogicalAndExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        LogicalAndExpression::new(pos, left, right)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpression {
    pub base: Expression,
    pub spreadee: *mut Expression,
}

impl SpreadExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::SpreadExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, spreadee: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), spreadee };
        this.base.base.vptr = &raw const SPREAD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).spreadee as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).spreadee,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static SPREAD_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16SpreadExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpressionVtable {
    pub destroy: unsafe fn(*mut SpreadExpression),
    pub delete: unsafe fn(*mut SpreadExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut SpreadExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static SPREAD_EXPRESSION_VTABLE: rt::Const<(rt::VTable<SpreadExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: SPREAD_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: SpreadExpressionVtable {
        destroy: SpreadExpression::destroy,
        delete: |p0| unsafe {
            SpreadExpression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_all_sub_expressions: SpreadExpression::visit_all_sub_expressions,
    },
},));

pub trait New<T>: Sized {
    unsafe fn new(pos: SourcePosition, call: T) -> Self;
}

impl New<*mut Expression> for SpreadExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, spreadee: *mut Expression) -> Self { SpreadExpression::new(pos, spreadee) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub condition: *mut Expression,
    pub if_true: *mut Expression,
    pub if_false: *mut Expression,
}

impl ConditionalExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ConditionalExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        condition: *mut Expression,
        if_true: *mut Expression,
        if_false: *mut Expression,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), condition, if_true, if_false };
        this.base.base.vptr = &raw const CONDITIONAL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).condition as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).condition,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).if_true as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).if_true,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).if_false as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).if_false,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static CONDITIONAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21ConditionalExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpressionVtable {
    pub destroy: unsafe fn(*mut ConditionalExpression),
    pub delete: unsafe fn(*mut ConditionalExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut ConditionalExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static CONDITIONAL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ConditionalExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CONDITIONAL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ConditionalExpressionVtable {
            destroy: ConditionalExpression::destroy,
            delete: |p0| unsafe {
                ConditionalExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: ConditionalExpression::visit_all_sub_expressions,
        },
    },));

pub trait New_4<T, U, V>: Sized {
    unsafe fn new(pos: SourcePosition, condition: *mut T, if_true: U, if_false: V) -> Self;
}

impl New_4<Expression, *mut Expression, *mut Expression> for ConditionalExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        condition: *mut Expression,
        if_true: *mut Expression,
        if_false: *mut Expression,
    ) -> Self {
        ConditionalExpression::new(pos, condition, if_true, if_false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpression {
    pub base: Expression,
    pub literal: basic_string<i8>,
}

impl StringLiteralExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const STRING_LITERAL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).literal);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StringLiteralExpression;

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: SourcePosition, literal: *mut basic_string<i8>) {
        *(this as *mut Expression) = Expression::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const STRING_LITERAL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).literal, literal);
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static STRING_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23StringLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpressionVtable {
    pub destroy: unsafe fn(*mut StringLiteralExpression),
    pub delete: unsafe fn(*mut StringLiteralExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut StringLiteralExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static STRING_LITERAL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<StringLiteralExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STRING_LITERAL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StringLiteralExpressionVtable {
            destroy: StringLiteralExpression::destroy,
            delete: |p0| unsafe {
                StringLiteralExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: StringLiteralExpression::visit_all_sub_expressions,
        },
    },));

impl Construct_3 for StringLiteralExpression {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, pos: SourcePosition, literal: *mut basic_string<i8>) {
        StringLiteralExpression::construct(this, pos, literal)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpression {
    pub base: Expression,
    pub value: IntegerLiteral,
}

impl IntegerLiteralExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IntegerLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: IntegerLiteral) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), value };
        this.base.base.vptr = &raw const INTEGER_LITERAL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static INTEGER_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24IntegerLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpressionVtable {
    pub destroy: unsafe fn(*mut IntegerLiteralExpression),
    pub delete: unsafe fn(*mut IntegerLiteralExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut IntegerLiteralExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static INTEGER_LITERAL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<IntegerLiteralExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: INTEGER_LITERAL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntegerLiteralExpressionVtable {
            destroy: IntegerLiteralExpression::destroy,
            delete: |p0| unsafe {
                IntegerLiteralExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: IntegerLiteralExpression::visit_all_sub_expressions,
        },
    },));

impl New<IntegerLiteral> for IntegerLiteralExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, value: IntegerLiteral) -> Self { IntegerLiteralExpression::new(pos, value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpression {
    pub base: Expression,
    pub value: f64,
}

impl FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::FloatingPointLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: f64) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), value };
        this.base.base.vptr = &raw const FLOATING_POINT_LITERAL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static FLOATING_POINT_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30FloatingPointLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpressionVtable {
    pub destroy: unsafe fn(*mut FloatingPointLiteralExpression),
    pub delete: unsafe fn(*mut FloatingPointLiteralExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut FloatingPointLiteralExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static FLOATING_POINT_LITERAL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<FloatingPointLiteralExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FLOATING_POINT_LITERAL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FloatingPointLiteralExpressionVtable {
            destroy: FloatingPointLiteralExpression::destroy,
            delete: |p0| unsafe {
                FloatingPointLiteralExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: FloatingPointLiteralExpression::visit_all_sub_expressions,
        },
    },));

impl New<f64> for FloatingPointLiteralExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, value: f64) -> Self { FloatingPointLiteralExpression::new(pos, value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpression {
    pub base: LocationExpression,
    pub array: *mut Expression,
    pub index: *mut Expression,
}

impl ElementAccessExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ElementAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, array: *mut Expression, index: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), array, index };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ELEMENT_ACCESS_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).array as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).array,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).index as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).index,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, &raw mut (*this).base.base);
    }
}

pub static ELEMENT_ACCESS_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23ElementAccessExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpressionVtable {
    pub destroy: unsafe fn(*mut ElementAccessExpression),
    pub delete: unsafe fn(*mut ElementAccessExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut ElementAccessExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static ELEMENT_ACCESS_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ElementAccessExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ELEMENT_ACCESS_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ElementAccessExpressionVtable {
            destroy: ElementAccessExpression::destroy,
            delete: |p0| unsafe {
                ElementAccessExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: ElementAccessExpression::visit_all_sub_expressions,
        },
    },));

impl New_2<Expression, Expression> for ElementAccessExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, array: *mut Expression, index: *mut Expression) -> Self {
        ElementAccessExpression::new(pos, array, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpression {
    pub base: LocationExpression,
    pub object: *mut Expression,
    pub field: *mut Identifier,
}

impl FieldAccessExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::FieldAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, object: *mut Expression, field: *mut Identifier) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), object, field };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const FIELD_ACCESS_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).object as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).object,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, &raw mut (*this).base.base);
    }
}

pub static FIELD_ACCESS_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21FieldAccessExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpressionVtable {
    pub destroy: unsafe fn(*mut FieldAccessExpression),
    pub delete: unsafe fn(*mut FieldAccessExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut FieldAccessExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static FIELD_ACCESS_EXPRESSION_VTABLE: rt::Const<(rt::VTable<FieldAccessExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FIELD_ACCESS_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FieldAccessExpressionVtable {
            destroy: FieldAccessExpression::destroy,
            delete: |p0| unsafe {
                FieldAccessExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: FieldAccessExpression::visit_all_sub_expressions,
        },
    },));

impl New_2<Expression, Identifier> for FieldAccessExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, object: *mut Expression, field: *mut Identifier) -> Self {
        FieldAccessExpression::new(pos, object, field)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpression {
    pub base: LocationExpression,
    pub reference: *mut Expression,
}

impl DereferenceExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::DereferenceExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, reference: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), reference };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const DEREFERENCE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).reference as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).reference,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, &raw mut (*this).base.base);
    }
}

pub static DEREFERENCE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21DereferenceExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpressionVtable {
    pub destroy: unsafe fn(*mut DereferenceExpression),
    pub delete: unsafe fn(*mut DereferenceExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut DereferenceExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static DEREFERENCE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<DereferenceExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: DEREFERENCE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: DereferenceExpressionVtable {
            destroy: DereferenceExpression::destroy,
            delete: |p0| unsafe {
                DereferenceExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: DereferenceExpression::visit_all_sub_expressions,
        },
    },));

impl New<*mut Expression> for DereferenceExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, reference: *mut Expression) -> Self {
        DereferenceExpression::new(pos, reference)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub location: *mut Expression,
    pub op: OptionalStringBasicString,
    pub value: *mut Expression,
}

impl AssignmentExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ASSIGNMENT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).op);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AssignmentExpression;

    #[inline]
    pub unsafe fn construct(this: *mut Self, pos: SourcePosition, location: *mut Expression, value: *mut Expression) {
        Self::construct_with_op(
            this,
            pos,
            location,
            &mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0,
            value,
        );
    }

    #[inline]
    pub unsafe fn construct_with_op(
        this: *mut Self,
        pos: SourcePosition,
        location: *mut Expression,
        op: *mut OptionalStringBasicString,
        value: *mut Expression,
    ) {
        *(this as *mut Expression) = Expression::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const ASSIGNMENT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        (*this).location = location;
        OptionalStringBasicString::construct_move(&raw mut (*this).op, op);
        (*this).value = value;
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).location as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).location,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        ((**((*this).value as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).value,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static ASSIGNMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20AssignmentExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpressionVtable {
    pub destroy: unsafe fn(*mut AssignmentExpression),
    pub delete: unsafe fn(*mut AssignmentExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut AssignmentExpression, *mut function<*const __policy_storage, *mut Expression>),
}

impl rt::Destroy for AssignmentExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssignmentExpression) { AssignmentExpression::destroy(this) }
}

pub static ASSIGNMENT_EXPRESSION_VTABLE: rt::Const<(rt::VTable<AssignmentExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ASSIGNMENT_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AssignmentExpressionVtable {
            destroy: AssignmentExpression::destroy,
            delete: |p0| unsafe {
                AssignmentExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: AssignmentExpression::visit_all_sub_expressions,
        },
    },));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncrementDecrementOperator {
    Increment,
    Decrement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementDecrementExpression {
    pub base: Expression,
    pub location: *mut Expression,
    pub op: IncrementDecrementOperator,
    pub postfix: bool,
}

impl IncrementDecrementExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IncrementDecrementExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        location: *mut Expression,
        op: IncrementDecrementOperator,
        postfix: bool,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), location, op, postfix };
        this.base.base.vptr = &raw const INCREMENT_DECREMENT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).location as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).location,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static INCREMENT_DECREMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque28IncrementDecrementExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementDecrementExpressionVtable {
    pub destroy: unsafe fn(*mut IncrementDecrementExpression),
    pub delete: unsafe fn(*mut IncrementDecrementExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut IncrementDecrementExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static INCREMENT_DECREMENT_EXPRESSION_VTABLE: rt::Const<(rt::VTable<IncrementDecrementExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: INCREMENT_DECREMENT_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IncrementDecrementExpressionVtable {
            destroy: IncrementDecrementExpression::destroy,
            delete: |p0| unsafe {
                IncrementDecrementExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: IncrementDecrementExpression::visit_all_sub_expressions,
        },
    },));

impl New_4<Expression, IncrementDecrementOperator, bool> for IncrementDecrementExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        location: *mut Expression,
        op: IncrementDecrementOperator,
        postfix: bool,
    ) -> Self {
        IncrementDecrementExpression::new(pos, location, op, postfix)
    }
}

/// This expression is only used in the desugaring of typeswitch, and it allows
/// to bake in the static information that certain types are impossible at a
/// certain position in the control flow.
/// The result type is the type of {expression} minus the provided type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumeTypeImpossibleExpression {
    pub base: Expression,
    pub excluded_type: *mut TypeExpression,
    pub expression: *mut Expression,
}

impl AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AssumeTypeImpossibleExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, excluded_type: *mut TypeExpression, expression: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), excluded_type, expression };
        this.base.base.vptr = &raw const ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        ((**((*this).expression as *const *const ExpressionVtable)).visit_all_sub_expressions)(
            (*this).expression,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30AssumeTypeImpossibleExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumeTypeImpossibleExpressionVtable {
    pub destroy: unsafe fn(*mut AssumeTypeImpossibleExpression),
    pub delete: unsafe fn(*mut AssumeTypeImpossibleExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut AssumeTypeImpossibleExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<AssumeTypeImpossibleExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AssumeTypeImpossibleExpressionVtable {
            destroy: AssumeTypeImpossibleExpression::destroy,
            delete: |p0| unsafe {
                AssumeTypeImpossibleExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: AssumeTypeImpossibleExpression::visit_all_sub_expressions,
        },
    },));

impl New_2<TypeExpression, Expression> for AssumeTypeImpossibleExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, excluded_type: *mut TypeExpression, expression: *mut Expression) -> Self {
        AssumeTypeImpossibleExpression::new(pos, excluded_type, expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub type_: *mut TypeExpression,
    pub initializers: VectorNameAndExpression,
    pub clear_padding: bool,
}

impl NewExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const NEW_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorNameAndExpression::destroy_3(&raw mut (*this).initializers);
        Expression::destroy(this as *mut Expression);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::NewExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut VectorNameAndExpression,
        clear_padding: bool,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            type_,
            initializers: VectorNameAndExpression::new_move(initializers),
            clear_padding,
        };
        this.base.base.vptr = &raw const NEW_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for initializer in rt::each(
            VectorNameAndExpression::begin(&raw mut (*this).initializers).__i,
            VectorNameAndExpression::end(&raw mut (*this).initializers).__i,
        ) {
            ((**((*initializer).expression as *const *const ExpressionVtable)).visit_all_sub_expressions)(
                (*initializer).expression,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_3(callback, this as *mut Expression);
    }
}

pub static NEW_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13NewExpressionE", EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpressionVtable {
    pub destroy: unsafe fn(*mut NewExpression),
    pub delete: unsafe fn(*mut NewExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut NewExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static NEW_EXPRESSION_VTABLE: rt::Const<(rt::VTable<NewExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NEW_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NewExpressionVtable {
        destroy: NewExpression::destroy,
        delete: |p0| unsafe {
            NewExpression::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_all_sub_expressions: NewExpression::visit_all_sub_expressions,
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImplicitKind {
    NoImplicit,
    JSImplicit,
    Implicit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterList {
    pub names: VectorIdentifier_2,
    pub types: VectorTypeExpression,
    pub implicit_kind: ImplicitKind,
    pub implicit_kind_pos: SourcePosition,
    pub implicit_count: usize,
    pub has_varargs: bool,
    pub arguments_variable: basic_string<i8>,
}

impl ParameterList {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).names = VectorIdentifier_2::new();

        (*this).types = VectorTypeExpression::new();

        (*this).implicit_kind = ImplicitKind::NoImplicit;
        (*this).implicit_kind_pos = SourcePosition::invalid();
        (*this).implicit_count = 0;
        (*this).has_varargs = false;
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).arguments_variable,
            rt::EMPTY.as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorIdentifier_2::construct_copy_2(&raw mut (*this).names, &raw const (*p1).names);

        VectorTypeExpression::construct_copy_2(&raw mut (*this).types, &raw const (*p1).types);

        (*this).implicit_kind = (*p1).implicit_kind;
        (*this).implicit_kind_pos = (*p1).implicit_kind_pos;
        (*this).implicit_count = (*p1).implicit_count;
        (*this).has_varargs = (*p1).has_varargs;
        <basic_string<i8>>::construct_copy(&raw mut (*this).arguments_variable, &raw const (*p1).arguments_variable);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).names = VectorIdentifier_2::new_move(&raw mut (*p1).names);
        (*this).types = VectorTypeExpression::new_move(&raw mut (*p1).types);
        (*this).implicit_kind = (*p1).implicit_kind;
        (*this).implicit_kind_pos = (*p1).implicit_kind_pos;
        (*this).implicit_count = (*p1).implicit_count;
        (*this).has_varargs = (*p1).has_varargs;
        <basic_string<i8>>::construct_move(&raw mut (*this).arguments_variable, &raw mut (*p1).arguments_variable);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).arguments_variable);
        VectorTypeExpression::destroy_3(&raw mut (*this).types);
        VectorIdentifier_2::destroy_3(&raw mut (*this).names);
    }
}

impl ConstructCopy<*mut ParameterList, 0, (), (), (), (), (), (), (), (), (), (), 0> for ParameterList {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ParameterList::construct_move(this, p1) }
}

impl ParameterList {
    #[inline]
    pub unsafe fn empty(ret: *mut Self) {
        {
            (*ret).names = VectorIdentifier_2::new();

            (*ret).types = VectorTypeExpression::new();

            (*ret).implicit_kind = ImplicitKind::NoImplicit;
            (*ret).implicit_kind_pos = SourcePosition::invalid();
            (*ret).implicit_count = 0;
            (*ret).has_varargs = false;
            <basic_string<i8>>::construct_with_s(
                &raw mut (*ret).arguments_variable,
                rt::EMPTY.as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
        }
    }
}

impl rt::Destroy for ParameterList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterList) { ParameterList::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpression {
    pub base: TypeExpression,
    pub namespace_qualification: VectorStringAllocator,
    pub is_constexpr: bool,
    pub name: *mut Identifier,
    pub generic_arguments: VectorTypeExpression,
}

impl BasicTypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const BASIC_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeExpression::destroy_3(&raw mut (*this).generic_arguments);
        VectorStringAllocator::destroy_8(&raw mut (*this).namespace_qualification);
        TypeExpression::destroy(this as *mut TypeExpression);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const KIND: AstNodeKind = AstNodeKind::BasicTypeExpression;

    #[inline]
    pub unsafe fn with_namespace_qualification(
        pos: SourcePosition,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut Identifier,
        generic_arguments: *mut VectorTypeExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::KIND, pos),
            namespace_qualification: VectorStringAllocator::new_move(namespace_qualification),
            is_constexpr: is_constexpr_name(<basic_string<i8>>::to_string_view(&raw const (*name).value)),
            name,
            generic_arguments: VectorTypeExpression::new_move(generic_arguments),
        };
        this.base.base.vptr = &raw const BASIC_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier) -> Self {
        Self::with_namespace_qualification(
            pos,
            &mut rt::scoped(VectorStringAllocator::new()).0,
            name,
            &mut rt::scoped(VectorTypeExpression::new()).0,
        )
    }
}

pub static BASIC_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19BasicTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpressionVtable {
    pub destroy: unsafe fn(*mut BasicTypeExpression),
    pub delete: unsafe fn(*mut BasicTypeExpression),
}

impl rt::Destroy for BasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTypeExpression) { BasicTypeExpression::destroy(this) }
}

pub static BASIC_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<BasicTypeExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BASIC_TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BasicTypeExpressionVtable {
            destroy: BasicTypeExpression::destroy,
            delete: |p0| unsafe {
                BasicTypeExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_6 for BasicTypeExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        namespace_qualification: *mut VectorStringAllocator,
        name: *mut Identifier,
        generic_arguments: *mut VectorTypeExpression,
    ) -> Self {
        BasicTypeExpression::with_namespace_qualification(pos, namespace_qualification, name, generic_arguments)
    }
}

impl New<*mut Identifier> for BasicTypeExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, name: *mut Identifier) -> Self { BasicTypeExpression::new(pos, name) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpression {
    pub base: TypeExpression,
    pub parameters: VectorTypeExpression,
    pub return_type: *mut TypeExpression,
}

impl FunctionTypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FUNCTION_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeExpression::destroy_3(&raw mut (*this).parameters);
        TypeExpression::destroy(this as *mut TypeExpression);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const KIND: AstNodeKind = AstNodeKind::FunctionTypeExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        parameters: *mut VectorTypeExpression,
        return_type: *mut TypeExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::KIND, pos),
            parameters: VectorTypeExpression::new_move(parameters),
            return_type,
        };
        this.base.base.vptr = &raw const FUNCTION_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static FUNCTION_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22FunctionTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpressionVtable {
    pub destroy: unsafe fn(*mut FunctionTypeExpression),
    pub delete: unsafe fn(*mut FunctionTypeExpression),
}

pub static FUNCTION_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<FunctionTypeExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: FUNCTION_TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: FunctionTypeExpressionVtable {
            destroy: FunctionTypeExpression::destroy,
            delete: |p0| unsafe {
                FunctionTypeExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

pub trait New_5<T, U>: Sized {
    unsafe fn new(pos: SourcePosition, generic_parameters: *mut vector<T, allocator<T>>, declaration: *mut U) -> Self;
}

impl New_5<*mut TypeExpression, TypeExpression> for FunctionTypeExpression {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        parameters: *mut VectorTypeExpression,
        return_type: *mut TypeExpression,
    ) -> Self {
        FunctionTypeExpression::new(pos, parameters, return_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpression {
    pub base: TypeExpression,
    pub type_: *const Type,
}

impl PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeExpression::destroy(this as *mut TypeExpression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::PrecomputedTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, type_: *const Type) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::KIND, pos), type_ };
        this.base.base.vptr = &raw const PRECOMPUTED_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static PRECOMPUTED_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25PrecomputedTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpressionVtable {
    pub destroy: unsafe fn(*mut PrecomputedTypeExpression),
    pub delete: unsafe fn(*mut PrecomputedTypeExpression),
}

pub static PRECOMPUTED_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<PrecomputedTypeExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PRECOMPUTED_TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: PrecomputedTypeExpressionVtable {
            destroy: PrecomputedTypeExpression::destroy,
            delete: |p0| unsafe {
                PrecomputedTypeExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New<*const Type> for PrecomputedTypeExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, type_: *const Type) -> Self { PrecomputedTypeExpression::new(pos, type_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpression {
    pub base: TypeExpression,
    pub a: *mut TypeExpression,
    pub b: *mut TypeExpression,
}

impl UnionTypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeExpression::destroy(this as *mut TypeExpression); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    pub const KIND: AstNodeKind = AstNodeKind::UnionTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, a: *mut TypeExpression, b: *mut TypeExpression) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::KIND, pos), a, b };
        this.base.base.vptr = &raw const UNION_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static UNION_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19UnionTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpressionVtable {
    pub destroy: unsafe fn(*mut UnionTypeExpression),
    pub delete: unsafe fn(*mut UnionTypeExpression),
}

pub static UNION_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<UnionTypeExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: UNION_TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: UnionTypeExpressionVtable {
            destroy: UnionTypeExpression::destroy,
            delete: |p0| unsafe {
                UnionTypeExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_2<TypeExpression, TypeExpression> for UnionTypeExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, a: *mut TypeExpression, b: *mut TypeExpression) -> Self {
        UnionTypeExpression::new(pos, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExpressionStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, expression: *mut Expression) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), expression };
        this.base.base.vptr = &raw const EXPRESSION_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static EXPRESSION_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19ExpressionStatementE",
        STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatementVtable {
    pub destroy: unsafe fn(*mut ExpressionStatement),
    pub delete: unsafe fn(*mut ExpressionStatement),
}

pub static EXPRESSION_STATEMENT_VTABLE: rt::Const<(rt::VTable<ExpressionStatementVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: EXPRESSION_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExpressionStatementVtable {
            destroy: ExpressionStatement::destroy,
            delete: |p0| unsafe {
                ExpressionStatement::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New<*mut Expression> for ExpressionStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, expression: *mut Expression) -> Self {
        ExpressionStatement::new(pos, expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub condition: *mut Expression,
    pub is_constexpr: bool,
    pub if_true: *mut Statement,
    pub if_false: optional<*mut Statement>,
}

impl IfStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IfStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        is_constexpr: bool,
        condition: *mut Expression,
        if_true: *mut Statement,
        if_false: optional<*mut Statement>,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), condition, is_constexpr, if_true, if_false };
        this.base.base.vptr = &raw const IF_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static IF_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11IfStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementVtable {
    pub destroy: unsafe fn(*mut IfStatement),
    pub delete: unsafe fn(*mut IfStatement),
}

pub static IF_STATEMENT_VTABLE: rt::Const<(rt::VTable<IfStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IF_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: IfStatementVtable {
        destroy: IfStatement::destroy,
        delete: |p0| unsafe {
            IfStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait New_9<T, U, V>: Sized {
    unsafe fn new(
        pos: SourcePosition,
        is_constexpr: bool,
        condition: *mut T,
        if_true: U,
        if_false: optional<*mut V>,
    ) -> Self;
}

impl New_9<Expression, *mut Statement, Statement> for IfStatement {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        is_constexpr: bool,
        condition: *mut Expression,
        if_true: *mut Statement,
        if_false: optional<*mut Statement>,
    ) -> Self {
        IfStatement::new(pos, is_constexpr, condition, if_true, if_false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub condition: *mut Expression,
    pub body: *mut Statement,
}

impl WhileStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::WhileStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, condition: *mut Expression, body: *mut Statement) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), condition, body };
        this.base.base.vptr = &raw const WHILE_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static WHILE_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14WhileStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatementVtable {
    pub destroy: unsafe fn(*mut WhileStatement),
    pub delete: unsafe fn(*mut WhileStatement),
}

pub static WHILE_STATEMENT_VTABLE: rt::Const<(rt::VTable<WhileStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: WHILE_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: WhileStatementVtable {
        destroy: WhileStatement::destroy,
        delete: |p0| unsafe {
            WhileStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New_2<Expression, Statement> for WhileStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, condition: *mut Expression, body: *mut Statement) -> Self {
        WhileStatement::new(pos, condition, body)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchCase {
    pub pos: SourcePosition,
    pub name: optional<*mut Identifier>,
    pub type_: *mut TypeExpression,
    pub block: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchStatement {
    pub base: Statement,
    pub expr: *mut Expression,
    pub cases: VectorTypeswitchCase,
}

impl TypeswitchStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    pub value: optional<*mut Expression>,
}

impl ReturnStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ReturnStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: optional<*mut Expression>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), value };
        this.base.base.vptr = &raw const RETURN_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static RETURN_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15ReturnStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatementVtable {
    pub destroy: unsafe fn(*mut ReturnStatement),
    pub delete: unsafe fn(*mut ReturnStatement),
}

pub static RETURN_STATEMENT_VTABLE: rt::Const<(rt::VTable<ReturnStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RETURN_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ReturnStatementVtable {
        destroy: ReturnStatement::destroy,
        delete: |p0| unsafe {
            ReturnStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New<optional<*mut Expression>> for ReturnStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, value: optional<*mut Expression>) -> Self { ReturnStatement::new(pos, value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatement {
    pub base: Statement,
    pub kind: DebugStatementKind,
}

impl DebugStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugStatementKind {
    Unreachable,
    Debug,
}

impl DebugStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::DebugStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, kind: DebugStatementKind) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), kind };
        this.base.base.vptr = &raw const DEBUG_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static DEBUG_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14DebugStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatementVtable {
    pub destroy: unsafe fn(*mut DebugStatement),
    pub delete: unsafe fn(*mut DebugStatement),
}

pub static DEBUG_STATEMENT_VTABLE: rt::Const<(rt::VTable<DebugStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DEBUG_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: DebugStatementVtable {
        destroy: DebugStatement::destroy,
        delete: |p0| unsafe {
            DebugStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New<DebugStatementKind> for DebugStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, kind: DebugStatementKind) -> Self { DebugStatement::new(pos, kind) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatement {
    pub base: Statement,
    pub kind: AssertKind,
    pub expression: *mut Expression,
    pub source: basic_string<i8>,
}

impl AssertStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ASSERT_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).source);
        Statement::destroy(this as *mut Statement);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssertKind {
    Dcheck,
    Check,
    SbxCheck,
    StaticAssert,
}

impl AssertStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AssertStatement;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        kind: AssertKind,
        expression: *mut Expression,
        source: *mut basic_string<i8>,
    ) {
        *(this as *mut Statement) = Statement::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const ASSERT_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).kind = kind;
        (*this).expression = expression;
        <basic_string<i8>>::construct_move(&raw mut (*this).source, source);
    }
}

pub static ASSERT_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque15AssertStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatementVtable {
    pub destroy: unsafe fn(*mut AssertStatement),
    pub delete: unsafe fn(*mut AssertStatement),
}

pub static ASSERT_STATEMENT_VTABLE: rt::Const<(rt::VTable<AssertStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ASSERT_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: AssertStatementVtable {
        destroy: AssertStatement::destroy,
        delete: |p0| unsafe {
            AssertStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait Construct_2<T, U>: Sized {
    unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        kind: T,
        expression: *mut U,
        source: *mut basic_string<i8>,
    );
}

impl Construct_2<AssertKind, Expression> for AssertStatement {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        kind: AssertKind,
        expression: *mut Expression,
        source: *mut basic_string<i8>,
    ) {
        AssertStatement::construct(this, pos, kind, expression, source)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatement {
    pub base: Statement,
    pub call: *mut CallExpression,
}

impl TailCallStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TailCallStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, call: *mut CallExpression) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), call };
        this.base.base.vptr = &raw const TAIL_CALL_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TAIL_CALL_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17TailCallStatementE",
        STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatementVtable {
    pub destroy: unsafe fn(*mut TailCallStatement),
    pub delete: unsafe fn(*mut TailCallStatement),
}

pub static TAIL_CALL_STATEMENT_VTABLE: rt::Const<(rt::VTable<TailCallStatementVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TAIL_CALL_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TailCallStatementVtable {
            destroy: TailCallStatement::destroy,
            delete: |p0| unsafe {
                TailCallStatement::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New<*mut CallExpression> for TailCallStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, call: *mut CallExpression) -> Self { TailCallStatement::new(pos, call) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VarDeclarationStatement {
    pub base: Statement,
    pub const_qualified: bool,
    pub name: *mut Identifier,
    pub type_: optional<*mut TypeExpression>,
    pub initializer: optional<*mut Expression>,
}

impl VarDeclarationStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::VarDeclarationStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        const_qualified: bool,
        name: *mut Identifier,
        type_: optional<*mut TypeExpression>,
        initializer: optional<*mut Expression>,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), const_qualified, name, type_, initializer };
        this.base.base.vptr = &raw const VAR_DECLARATION_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static VAR_DECLARATION_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23VarDeclarationStatementE",
        STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VarDeclarationStatementVtable {
    pub destroy: unsafe fn(*mut VarDeclarationStatement),
    pub delete: unsafe fn(*mut VarDeclarationStatement),
}

pub static VAR_DECLARATION_STATEMENT_VTABLE: rt::Const<(rt::VTable<VarDeclarationStatementVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: VAR_DECLARATION_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: VarDeclarationStatementVtable {
            destroy: VarDeclarationStatement::destroy,
            delete: |p0| unsafe {
                VarDeclarationStatement::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_9<Identifier, optional<*mut TypeExpression>, Expression> for VarDeclarationStatement {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        const_qualified: bool,
        name: *mut Identifier,
        type_: optional<*mut TypeExpression>,
        initializer: optional<*mut Expression>,
    ) -> Self {
        VarDeclarationStatement::new(pos, const_qualified, name, type_, initializer)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
}

impl BreakStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::BreakStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.base.base.vptr = &raw const BREAK_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BREAK_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14BreakStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatementVtable {
    pub destroy: unsafe fn(*mut BreakStatement),
    pub delete: unsafe fn(*mut BreakStatement),
}

pub static BREAK_STATEMENT_VTABLE: rt::Const<(rt::VTable<BreakStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BREAK_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BreakStatementVtable {
        destroy: BreakStatement::destroy,
        delete: |p0| unsafe {
            BreakStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

pub trait New_10: Sized {
    unsafe fn new(pos: SourcePosition) -> Self;
}

impl New_10 for BreakStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition) -> Self { BreakStatement::new(pos) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
}

impl ContinueStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ContinueStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.base.base.vptr = &raw const CONTINUE_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static CONTINUE_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ContinueStatementE",
        STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatementVtable {
    pub destroy: unsafe fn(*mut ContinueStatement),
    pub delete: unsafe fn(*mut ContinueStatement),
}

pub static CONTINUE_STATEMENT_VTABLE: rt::Const<(rt::VTable<ContinueStatementVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CONTINUE_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ContinueStatementVtable {
            destroy: ContinueStatement::destroy,
            delete: |p0| unsafe {
                ContinueStatement::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_10 for ContinueStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition) -> Self { ContinueStatement::new(pos) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatement {
    pub base: Statement,
    pub label: *mut Identifier,
    pub arguments: VectorExpressionPtrAllocator_2,
}

impl GotoStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const GOTO_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        VectorExpressionPtrAllocator_2::destroy_3(&raw mut (*this).arguments);
        Statement::destroy(this as *mut Statement);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GotoStatement;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        label: *mut Identifier,
        arguments: *const VectorExpressionPtrAllocator_2,
    ) {
        *(this as *mut Statement) = Statement::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const GOTO_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).label = label;
        VectorExpressionPtrAllocator_2::construct_copy_2(&raw mut (*this).arguments, arguments);
    }
}

pub static GOTO_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13GotoStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatementVtable {
    pub destroy: unsafe fn(*mut GotoStatement),
    pub delete: unsafe fn(*mut GotoStatement),
}

pub static GOTO_STATEMENT_VTABLE: rt::Const<(rt::VTable<GotoStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GOTO_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: GotoStatementVtable {
        destroy: GotoStatement::destroy,
        delete: |p0| unsafe {
            GotoStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatement {
    pub base: Statement,
    pub var_declaration: optional<*mut VarDeclarationStatement>,
    pub test: optional<*mut Expression>,
    pub action: optional<*mut Statement>,
    pub body: *mut Statement,
}

impl ForLoopStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ForLoopStatement;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        mut declaration: optional<*mut Statement>,
        test: optional<*mut Expression>,
        action: optional<*mut Statement>,
        body: *mut Statement,
    ) {
        *(this as *mut Statement) = Statement::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const FOR_LOOP_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        (*this).var_declaration = optional::<*mut VarDeclarationStatement>::new_4();
        (*this).test = test;
        (*this).action = action;
        (*this).body = body;
        if declaration.to_bool() {
            (*this).var_declaration = optional::<*mut VarDeclarationStatement>::from_v(VarDeclarationStatement::cast(
                *optional::<*mut Statement>::deref_mut(&raw mut declaration) as *mut AstNode,
            ));
        }
    }
}

pub static FOR_LOOP_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque16ForLoopStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatementVtable {
    pub destroy: unsafe fn(*mut ForLoopStatement),
    pub delete: unsafe fn(*mut ForLoopStatement),
}

pub static FOR_LOOP_STATEMENT_VTABLE: rt::Const<(rt::VTable<ForLoopStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: FOR_LOOP_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ForLoopStatementVtable {
        destroy: ForLoopStatement::destroy,
        delete: |p0| unsafe {
            ForLoopStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandler {
    pub base: AstNode,
    pub handler_kind: HandlerKind,
    pub label: *mut Identifier,
    pub parameters: ParameterList,
    pub body: *mut Statement,
}

impl TryHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TRY_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::destroy(&raw mut (*this).parameters);
        AstNode::destroy(this as *mut AstNode);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandlerKind {
    Catch,
    Label,
}

impl TryHandler {
    pub const KIND: AstNodeKind = AstNodeKind::TryHandler;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        handler_kind: HandlerKind,
        label: *mut Identifier,
        parameters: *const ParameterList,
        body: *mut Statement,
    ) {
        *(this as *mut AstNode) = AstNode::new(Self::KIND, pos);
        (*this).base.vptr = &raw const TRY_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).handler_kind = handler_kind;
        (*this).label = label;
        ParameterList::construct_copy(&raw mut (*this).parameters, parameters);
        (*this).body = body;
    }
}

pub static TRY_HANDLER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque10TryHandlerE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandlerVtable {
    pub destroy: unsafe fn(*mut TryHandler),
    pub delete: unsafe fn(*mut TryHandler),
}

pub static TRY_HANDLER_VTABLE: rt::Const<(rt::VTable<TryHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TRY_HANDLER_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TryHandlerVtable {
        destroy: TryHandler::destroy,
        delete: |p0| unsafe {
            TryHandler::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementExpression {
    pub base: Expression,
    pub statement: *mut Statement,
}

impl StatementExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StatementExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, statement: *mut Statement) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), statement };
        this.base.base.vptr = &raw const STATEMENT_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static STATEMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19StatementExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementExpressionVtable {
    pub destroy: unsafe fn(*mut StatementExpression),
    pub delete: unsafe fn(*mut StatementExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut StatementExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static STATEMENT_EXPRESSION_VTABLE: rt::Const<(rt::VTable<StatementExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STATEMENT_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StatementExpressionVtable {
            destroy: StatementExpression::destroy,
            delete: |p0| unsafe {
                StatementExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Expression::visit_all_sub_expressions(p0 as *mut Expression, p1)
            },
        },
    },));

impl New<*mut Statement> for StatementExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, statement: *mut Statement) -> Self { StatementExpression::new(pos, statement) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpression {
    pub base: Expression,
    pub try_expression: *mut Expression,
    pub label_block: *mut TryHandler,
}

impl TryLabelExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TryLabelExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, try_expression: *mut Expression, label_block: *mut TryHandler) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), try_expression, label_block };
        this.base.base.vptr = &raw const TRY_LABEL_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TRY_LABEL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18TryLabelExpressionE",
        EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpressionVtable {
    pub destroy: unsafe fn(*mut TryLabelExpression),
    pub delete: unsafe fn(*mut TryLabelExpression),
    pub visit_all_sub_expressions:
        unsafe fn(*mut TryLabelExpression, *mut function<*const __policy_storage, *mut Expression>),
}

pub static TRY_LABEL_EXPRESSION_VTABLE: rt::Const<(rt::VTable<TryLabelExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TRY_LABEL_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TryLabelExpressionVtable {
            destroy: TryLabelExpression::destroy,
            delete: |p0| unsafe {
                TryLabelExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Expression::visit_all_sub_expressions(p0 as *mut Expression, p1)
            },
        },
    },));

impl New_2<Expression, TryHandler> for TryLabelExpression {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, try_expression: *mut Expression, label_block: *mut TryHandler) -> Self {
        TryLabelExpression::new(pos, try_expression, label_block)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub deferred: bool,
    pub statements: VectorStatementPtrAllocator_2,
}

impl BlockStatement {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const BLOCK_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        VectorStatementPtrAllocator_2::destroy_3(&raw mut (*this).statements);
        Statement::destroy(this as *mut Statement);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::BlockStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, deferred: bool, statements: *mut VectorStatementPtrAllocator_2) -> Self {
        let mut this = Self {
            base: Statement::new(Self::KIND, pos),
            deferred,
            statements: VectorStatementPtrAllocator_2::new_move(statements),
        };
        this.base.base.vptr = &raw const BLOCK_STATEMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static BLOCK_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque14BlockStatementE", STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatementVtable {
    pub destroy: unsafe fn(*mut BlockStatement),
    pub delete: unsafe fn(*mut BlockStatement),
}

pub static BLOCK_STATEMENT_VTABLE: rt::Const<(rt::VTable<BlockStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BLOCK_STATEMENT_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: BlockStatementVtable {
        destroy: BlockStatement::destroy,
        delete: |p0| unsafe {
            BlockStatement::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New_3<bool, *mut Statement> for BlockStatement {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, deferred: bool, statements: *mut VectorStatementPtrAllocator_2) -> Self {
        BlockStatement::new(pos, deferred, statements)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
}

impl TypeDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Declaration::destroy(this as *mut Declaration); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition, name: *mut Identifier) -> Self {
        let mut this = Self { base: Declaration::new(kind, pos), name };
        this.base.base.vptr = &raw const TYPE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15TypeDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclarationVtable {
    pub destroy: unsafe fn(*mut TypeDeclaration),
    pub delete: unsafe fn(*mut TypeDeclaration),
}

impl rt::Destroy for TypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeDeclaration) { TypeDeclaration::destroy(this) }
}

pub static TYPE_DECLARATION_VTABLE: rt::Const<(rt::VTable<TypeDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: TypeDeclarationVtable {
        destroy: TypeDeclaration::destroy,
        delete: |p0| unsafe {
            TypeDeclaration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeDeclaration {
    pub base: TypeDeclaration,
    pub flags: Flags<AbstractTypeFlag, i32>,
    pub extends: optional<*mut TypeExpression>,
    pub generates: OptionalStringBasicString,
}

impl AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ABSTRACT_TYPE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).generates);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AbstractTypeDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        flags: Flags<AbstractTypeFlag, i32>,
        extends: optional<*mut TypeExpression>,
        generates: *mut OptionalStringBasicString,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = &raw const ABSTRACT_TYPE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags = flags;
        (*this).extends = extends;
        OptionalStringBasicString::construct_move(&raw mut (*this).generates, generates);

        let _cmp: bool = cmp_eq_impl_bool(
            is_constexpr_name(<basic_string<i8>>::to_string_view(&raw const (*name).value)),
            !bitand_4::<AbstractTypeFlag, i32>(flags, AbstractTypeFlag::Constexpr).not_2(),
        );
        rt::check!(_cmp, v8_fatal, c"IsConstexprName(name->value) == !!(flags & AbstractTypeFlag::kConstexpr)");
    }

    #[inline]
    pub unsafe fn is_constexpr(this: *const Self) -> bool {
        bitand_4::<AbstractTypeFlag, i32>((*this).flags, AbstractTypeFlag::Constexpr).to_i32() != 0
    }

    #[inline]
    pub unsafe fn is_transient(this: *const Self) -> bool {
        bitand_4::<AbstractTypeFlag, i32>((*this).flags, AbstractTypeFlag::Transient).to_i32() != 0
    }
}

pub static ABSTRACT_TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23AbstractTypeDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractTypeDeclarationVtable {
    pub destroy: unsafe fn(*mut AbstractTypeDeclaration),
    pub delete: unsafe fn(*mut AbstractTypeDeclaration),
}

pub static ABSTRACT_TYPE_DECLARATION_VTABLE: rt::Const<(rt::VTable<AbstractTypeDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ABSTRACT_TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: AbstractTypeDeclarationVtable {
            destroy: AbstractTypeDeclaration::destroy,
            delete: |p0| unsafe {
                AbstractTypeDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasDeclaration {
    pub base: TypeDeclaration,
    pub type_: *mut TypeExpression,
}

impl TypeAliasDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeDeclaration::destroy(this as *mut TypeDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TypeAliasDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression) -> Self {
        let mut this = Self { base: TypeDeclaration::new(Self::KIND, pos, name), type_ };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const TYPE_ALIAS_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static TYPE_ALIAS_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20TypeAliasDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasDeclarationVtable {
    pub destroy: unsafe fn(*mut TypeAliasDeclaration),
    pub delete: unsafe fn(*mut TypeAliasDeclaration),
}

pub static TYPE_ALIAS_DECLARATION_VTABLE: rt::Const<(rt::VTable<TypeAliasDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TYPE_ALIAS_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TypeAliasDeclarationVtable {
            destroy: TypeAliasDeclaration::destroy,
            delete: |p0| unsafe {
                TypeAliasDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_2<Identifier, TypeExpression> for TypeAliasDeclaration {
    #[inline(always)]
    unsafe fn new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression) -> Self {
        TypeAliasDeclaration::new(pos, name, type_)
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
    pub parameters: VectorNameAndTypeExpression,
}

impl ImplicitParameters {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { kind: (*p1).kind, parameters: VectorNameAndTypeExpression::new_move(&raw mut (*p1).parameters) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorNameAndTypeExpression::destroy_3(&raw mut (*this).parameters); }
}

impl modules_fuzztest::New<*mut ImplicitParameters, false, (), (), (), false> for ImplicitParameters {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ImplicitParameters::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ImplicitParameters::destroy(this) }
}

impl rt::Destroy for ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplicitParameters) { ImplicitParameters::destroy(this) }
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
    pub offset: optional<i32>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConditionalAnnotationType {
    Positive,
    Negative,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalAnnotation {
    pub condition: basic_string<i8>,
    pub type_: ConditionalAnnotationType,
}

impl ConditionalAnnotation {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).condition, &raw mut (*p1).condition);
        (*this).type_ = (*p1).type_;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).condition, &raw const (*p1).condition);
        (*this).type_ = (*p1).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).condition); }
}

impl ConstructCopy<*const ConditionalAnnotation, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ConditionalAnnotation
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ConditionalAnnotation::construct_copy(this, p1) }
}

impl ConstructCopy<*mut ConditionalAnnotation, 0, (), (), (), (), (), (), (), (), (), (), 0> for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ConditionalAnnotation::construct_move(this, p1) }
}

impl AssignMove<*const ConditionalAnnotation, (), ()> for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { ConditionalAnnotation::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ConditionalAnnotation::destroy(this) }
}

impl rt::Destroy for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalAnnotation) { ConditionalAnnotation::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationParameter {
    pub string_value: basic_string<i8>,
    pub int_value: i32,
    pub is_int: bool,
}

impl AnnotationParameter {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).string_value, &raw const (*p1).string_value);
        (*this).int_value = (*p1).int_value;
        (*this).is_int = (*p1).is_int;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).string_value, &raw mut (*p1).string_value);
        (*this).int_value = (*p1).int_value;
        (*this).is_int = (*p1).is_int;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).string_value); }
}

impl ConstructCopy<*const AnnotationParameter, 0, (), (), (), (), (), (), (), (), (), (), 0> for AnnotationParameter {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { AnnotationParameter::construct_copy(this, p1) }
}

impl ConstructCopy<*mut AnnotationParameter, 0, (), (), (), (), (), (), (), (), (), (), 0> for AnnotationParameter {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { AnnotationParameter::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AnnotationParameter::destroy(this) }
}

impl rt::Destroy for AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationParameter) { AnnotationParameter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Annotation {
    pub name: *mut Identifier,
    pub param: optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>,
}

impl Annotation {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).name = (*p1).name;
        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::construct_move(
            &raw mut (*this).param,
            &raw mut (*p1).param,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::destroy(&raw mut (*this).param);
    }
}

impl ConstructCopy<*mut Annotation, 0, (), (), (), (), (), (), (), (), (), (), 0> for Annotation {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { Annotation::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Annotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Annotation::destroy(this) }
}

impl rt::Destroy for Annotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Annotation) { Annotation::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldIndexInfo {
    /// The expression that can compute how many items are in the indexed field.
    pub expr: *mut Expression,
    /// Whether the field was declared as optional, meaning it can only hold zero
    /// or one values, and thus should not require an index expression to access.
    pub optional: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldExpression {
    pub name_and_type: NameAndTypeExpression,
    pub index: optional<ClassFieldIndexInfo>,
    pub conditions: VectorConditionalAnnotation,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub synchronization: FieldSynchronization,
}

impl ClassFieldExpression {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            name_and_type: (*p1).name_and_type,
            index: (*p1).index,
            conditions: VectorConditionalAnnotation::new_move(&raw mut (*p1).conditions),
            custom_weak_marking: (*p1).custom_weak_marking,
            const_qualified: (*p1).const_qualified,
            synchronization: (*p1).synchronization,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).name_and_type = (*p1).name_and_type;
        (*this).index = (*p1).index;
        VectorConditionalAnnotation::construct_copy_3(&raw mut (*this).conditions, &raw const (*p1).conditions);
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).synchronization = (*p1).synchronization;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).name_and_type = (*p1).name_and_type;
        (*this).index = (*p1).index;
        VectorConditionalAnnotation::assign_x_vector_5(&raw mut (*this).conditions, &raw const (*p1).conditions);
        (*this).custom_weak_marking = (*p1).custom_weak_marking;
        (*this).const_qualified = (*p1).const_qualified;
        (*this).synchronization = (*p1).synchronization;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorConditionalAnnotation::destroy_8(&raw mut (*this).conditions); }
}

impl modules_fuzztest::New<*mut ClassFieldExpression, false, (), (), (), false> for ClassFieldExpression {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ClassFieldExpression::new_move(p1) }
}

impl ConstructCopy<*const ClassFieldExpression, 0, (), (), (), (), (), (), (), (), (), (), 0> for ClassFieldExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ClassFieldExpression::construct_copy(this, p1) }
}

impl AssignMove<*const ClassFieldExpression, (), ()> for ClassFieldExpression {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { ClassFieldExpression::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ClassFieldExpression::destroy(this) }
}

impl rt::Destroy for ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldExpression) { ClassFieldExpression::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelAndTypes {
    pub name: *mut Identifier,
    pub types: VectorTypeExpression,
}

impl LabelAndTypes {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { name: (*p1).name, types: VectorTypeExpression::new_move(&raw mut (*p1).types) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorTypeExpression::destroy_3(&raw mut (*this).types); }
}

impl modules_fuzztest::New<*mut LabelAndTypes, false, (), (), (), false> for LabelAndTypes {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { LabelAndTypes::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for LabelAndTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LabelAndTypes::destroy(this) }
}

impl rt::Destroy for LabelAndTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypes) { LabelAndTypes::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclaration {
    pub base: Declaration,
    pub transitioning: bool,
    pub name: *mut Identifier,
    pub parameters: ParameterList,
    pub return_type: *mut TypeExpression,
    pub labels: VectorLabelAndTypes,
}

impl CallableDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALLABLE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorLabelAndTypes::destroy_8(&raw mut (*this).labels);
        ParameterList::destroy(&raw mut (*this).parameters);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: AstNodeKind,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut VectorLabelAndTypes,
    ) {
        *(this as *mut Declaration) = Declaration::new(kind, pos);

        (*this).base.base.vptr = &raw const CALLABLE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).transitioning = transitioning;
        (*this).name = name;
        ParameterList::construct_move(&raw mut (*this).parameters, parameters);

        (*this).return_type = return_type;
        (*this).labels = VectorLabelAndTypes::new_move(labels);
    }
}

pub static CALLABLE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19CallableDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclarationVtable {
    pub destroy: unsafe fn(*mut CallableDeclaration),
    pub delete: unsafe fn(*mut CallableDeclaration),
}

impl rt::Destroy for CallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallableDeclaration) { CallableDeclaration::destroy(this) }
}

pub static CALLABLE_DECLARATION_VTABLE: rt::Const<(rt::VTable<CallableDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CallableDeclarationVtable {
            destroy: CallableDeclaration::destroy,
            delete: |p0| unsafe {
                CallableDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclaration {
    pub base: CallableDeclaration,
    pub op: OptionalStringBasicString,
}

impl MacroDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const MACRO_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).op);
        CallableDeclaration::destroy(this as *mut CallableDeclaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if !AstNodeClassCheck::is_instance_of::<false, true>(node) {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: AstNodeKind,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        op: *mut OptionalStringBasicString,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut VectorLabelAndTypes,
    ) {
        {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, VectorLabelAndTypes);
            CallableDeclaration::construct(
                this as *mut CallableDeclaration,
                kind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
                {
                    *t_2.p() = VectorLabelAndTypes::new_move(labels);
                    t_2.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = &raw const MACRO_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::construct_move(&raw mut (*this).op, op);

        if matches!((*parameters).implicit_kind, ImplicitKind::JSImplicit) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error::<*const [i8; 62], *const [i8; 62]>(
                            t.p(),
                            rt::literal(b"Cannot use \"js-implicit\" with macros, use \"implicit\" instead.\0"),
                        );
                        t.live()
                    },
                    (*parameters).implicit_kind_pos,
                );
            }
        }
    }
}

pub static MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16MacroDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclarationVtable {
    pub destroy: unsafe fn(*mut MacroDeclaration),
    pub delete: unsafe fn(*mut MacroDeclaration),
}

impl rt::Destroy for MacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroDeclaration) { MacroDeclaration::destroy(this) }
}

pub static MACRO_DECLARATION_VTABLE: rt::Const<(rt::VTable<MacroDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MACRO_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MacroDeclarationVtable {
        destroy: MacroDeclaration::destroy,
        delete: |p0| unsafe {
            MacroDeclaration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMacroDeclaration {
    pub base: MacroDeclaration,
    pub external_assembler_name: basic_string<i8>,
}

impl ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const EXTERNAL_MACRO_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).external_assembler_name);
        MacroDeclaration::destroy(this as *mut MacroDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalMacroDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        external_assembler_name: *mut basic_string<i8>,
        name: *mut Identifier,
        op: *mut OptionalStringBasicString,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut VectorLabelAndTypes,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            MacroDeclaration::construct(
                this as *mut MacroDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_move(t.p(), op);
                    t.live()
                },
                {
                    ParameterList::construct_move(t_2.p(), parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = VectorLabelAndTypes::new_move(labels);
                    t_3.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = &raw const EXTERNAL_MACRO_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).external_assembler_name, external_assembler_name);
    }
}

pub static EXTERNAL_MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24ExternalMacroDeclarationE",
        MACRO_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMacroDeclarationVtable {
    pub destroy: unsafe fn(*mut ExternalMacroDeclaration),
    pub delete: unsafe fn(*mut ExternalMacroDeclaration),
}

pub static EXTERNAL_MACRO_DECLARATION_VTABLE: rt::Const<(rt::VTable<ExternalMacroDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: EXTERNAL_MACRO_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalMacroDeclarationVtable {
            destroy: ExternalMacroDeclaration::destroy,
            delete: |p0| unsafe {
                ExternalMacroDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicDeclaration {
    pub base: CallableDeclaration,
}

impl IntrinsicDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallableDeclaration::destroy(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IntrinsicDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, VectorLabelAndTypes);
            CallableDeclaration::construct(
                this as *mut CallableDeclaration,
                Self::KIND,
                pos,
                false,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
                {
                    *t_2.p() = VectorLabelAndTypes::new();
                    t_2.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = &raw const INTRINSIC_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        if !matches!((*parameters).implicit_kind, ImplicitKind::NoImplicit) {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 43], *const [i8; 43]>(
                    t.p(),
                    rt::literal(b"Intinsics cannot have implicit parameters.\0"),
                );
                t.live();
            }
        }
    }
}

pub static INTRINSIC_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IntrinsicDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicDeclarationVtable {
    pub destroy: unsafe fn(*mut IntrinsicDeclaration),
    pub delete: unsafe fn(*mut IntrinsicDeclaration),
}

pub static INTRINSIC_DECLARATION_VTABLE: rt::Const<(rt::VTable<IntrinsicDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: INTRINSIC_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: IntrinsicDeclarationVtable {
            destroy: IntrinsicDeclaration::destroy,
            delete: |p0| unsafe {
                IntrinsicDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroDeclaration {
    pub base: MacroDeclaration,
    pub export_to_csa: bool,
    pub supports_tsa: bool,
    pub body: optional<*mut Statement>,
}

impl TorqueMacroDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroDeclaration::destroy(this as *mut MacroDeclaration); }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TorqueMacroDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        op: *mut OptionalStringBasicString,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut VectorLabelAndTypes,
        export_to_csa: bool,
        supports_tsa: bool,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            MacroDeclaration::construct(
                this as *mut MacroDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_move(t.p(), op);
                    t.live()
                },
                {
                    ParameterList::construct_move(t_2.p(), parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = VectorLabelAndTypes::new_move(labels);
                    t_3.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const TORQUE_MACRO_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).export_to_csa = export_to_csa;
        (*this).supports_tsa = supports_tsa;
        (*this).body = body;
    }
}

pub static TORQUE_MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22TorqueMacroDeclarationE",
        MACRO_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroDeclarationVtable {
    pub destroy: unsafe fn(*mut TorqueMacroDeclaration),
    pub delete: unsafe fn(*mut TorqueMacroDeclaration),
}

pub static TORQUE_MACRO_DECLARATION_VTABLE: rt::Const<(rt::VTable<TorqueMacroDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TORQUE_MACRO_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueMacroDeclarationVtable {
            destroy: TorqueMacroDeclaration::destroy,
            delete: |p0| unsafe {
                TorqueMacroDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclaration {
    pub base: CallableDeclaration,
    pub javascript_linkage: bool,
}

impl BuiltinDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallableDeclaration::destroy(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        kind: AstNodeKind,
        pos: SourcePosition,
        javascript_linkage: bool,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, VectorLabelAndTypes);
            CallableDeclaration::construct(
                this as *mut CallableDeclaration,
                kind,
                pos,
                transitioning,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
                {
                    *t_2.p() = VectorLabelAndTypes::new();
                    t_2.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = &raw const BUILTIN_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).javascript_linkage = javascript_linkage;
        if matches!((*parameters).implicit_kind, ImplicitKind::JSImplicit) && !javascript_linkage {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 120], *const [i8; 120]>(t.p(), rt::literal(b"\"js-implicit\" is for implicit parameters passed according to the JavaScript calling convention. Use \"implicit\" instead.\0"));
                t.live();
            }
        }
        if matches!((*parameters).implicit_kind, ImplicitKind::Implicit) && javascript_linkage {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error::<*const [i8; 112], *const [i8; 112]>(t.p(), rt::literal(b"The JavaScript calling convention implicitly passes a fixed set of values. Use \"js-implicit\" to refer to those.\0"));
                        t.live()
                    },
                    (*parameters).implicit_kind_pos,
                );
            }
        }
    }
}

pub static BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18BuiltinDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclarationVtable {
    pub destroy: unsafe fn(*mut BuiltinDeclaration),
    pub delete: unsafe fn(*mut BuiltinDeclaration),
}

impl rt::Destroy for BuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinDeclaration) { BuiltinDeclaration::destroy(this) }
}

pub static BUILTIN_DECLARATION_VTABLE: rt::Const<(rt::VTable<BuiltinDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BUILTIN_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BuiltinDeclarationVtable {
            destroy: BuiltinDeclaration::destroy,
            delete: |p0| unsafe {
                BuiltinDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalBuiltinDeclaration {
    pub base: BuiltinDeclaration,
}

impl ExternalBuiltinDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BuiltinDeclaration::destroy(this as *mut BuiltinDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalBuiltinDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t, ParameterList);
            BuiltinDeclaration::construct(
                this as *mut BuiltinDeclaration,
                Self::KIND,
                pos,
                javascript_linkage,
                transitioning,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
            );
        }
        *(this as *mut *const rt::Table) = &raw const EXTERNAL_BUILTIN_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static EXTERNAL_BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalBuiltinDeclarationE",
        BUILTIN_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalBuiltinDeclarationVtable {
    pub destroy: unsafe fn(*mut ExternalBuiltinDeclaration),
    pub delete: unsafe fn(*mut ExternalBuiltinDeclaration),
}

pub static EXTERNAL_BUILTIN_DECLARATION_VTABLE: rt::Const<(rt::VTable<ExternalBuiltinDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: EXTERNAL_BUILTIN_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalBuiltinDeclarationVtable {
            destroy: ExternalBuiltinDeclaration::destroy,
            delete: |p0| unsafe {
                ExternalBuiltinDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinDeclaration {
    pub base: CallableDeclaration,
    pub javascript_linkage: bool,
    pub has_custom_interface_descriptor: bool,
    pub supports_tsa: bool,
    pub use_counter_name: OptionalStringBasicString,
    pub body: optional<*mut Statement>,
}

impl TorqueBuiltinDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TORQUE_BUILTIN_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).use_counter_name);
        BuiltinDeclaration::destroy(this as *mut BuiltinDeclaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TorqueBuiltinDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        has_custom_interface_descriptor: bool,
        supports_tsa: bool,
        use_counter_name: *mut OptionalStringBasicString,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, ParameterList);
            BuiltinDeclaration::construct(
                this as *mut BuiltinDeclaration,
                Self::KIND,
                pos,
                javascript_linkage,
                transitioning,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
            );
        }

        *(this as *mut *const rt::Table) = &raw const TORQUE_BUILTIN_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).has_custom_interface_descriptor = has_custom_interface_descriptor;
        (*this).supports_tsa = supports_tsa;
        OptionalStringBasicString::construct_copy(&raw mut (*this).use_counter_name, use_counter_name);
        (*this).body = body;
    }
}

pub static TORQUE_BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24TorqueBuiltinDeclarationE",
        BUILTIN_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueBuiltinDeclarationVtable {
    pub destroy: unsafe fn(*mut TorqueBuiltinDeclaration),
    pub delete: unsafe fn(*mut TorqueBuiltinDeclaration),
}

pub static TORQUE_BUILTIN_DECLARATION_VTABLE: rt::Const<(rt::VTable<TorqueBuiltinDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TORQUE_BUILTIN_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: TorqueBuiltinDeclarationVtable {
            destroy: TorqueBuiltinDeclaration::destroy,
            delete: |p0| unsafe {
                TorqueBuiltinDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalRuntimeDeclaration {
    pub base: CallableDeclaration,
}

impl ExternalRuntimeDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallableDeclaration::destroy(this as *mut CallableDeclaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalRuntimeDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
    ) {
        {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, VectorLabelAndTypes);
            CallableDeclaration::construct(
                this as *mut CallableDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    ParameterList::construct_copy(t.p(), parameters);
                    t.live()
                },
                return_type,
                {
                    *t_2.p() = VectorLabelAndTypes::new();
                    t_2.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = &raw const EXTERNAL_RUNTIME_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static EXTERNAL_RUNTIME_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalRuntimeDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalRuntimeDeclarationVtable {
    pub destroy: unsafe fn(*mut ExternalRuntimeDeclaration),
    pub delete: unsafe fn(*mut ExternalRuntimeDeclaration),
}

pub static EXTERNAL_RUNTIME_DECLARATION_VTABLE: rt::Const<(rt::VTable<ExternalRuntimeDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: EXTERNAL_RUNTIME_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternalRuntimeDeclarationVtable {
            destroy: ExternalRuntimeDeclaration::destroy,
            delete: |p0| unsafe {
                ExternalRuntimeDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
    pub type_: *mut TypeExpression,
    pub expression: *mut Expression,
}

impl ConstDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Declaration::destroy(this as *mut Declaration); }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ConstDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        expression: *mut Expression,
    ) -> Self {
        let mut this = Self { base: Declaration::new(Self::KIND, pos), name, type_, expression };
        this.base.base.vptr = &raw const CONST_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static CONST_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ConstDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclarationVtable {
    pub destroy: unsafe fn(*mut ConstDeclaration),
    pub delete: unsafe fn(*mut ConstDeclaration),
}

pub static CONST_DECLARATION_VTABLE: rt::Const<(rt::VTable<ConstDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CONST_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ConstDeclarationVtable {
        destroy: ConstDeclaration::destroy,
        delete: |p0| unsafe {
            ConstDeclaration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl New_4<Identifier, *mut TypeExpression, *mut Expression> for ConstDeclaration {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        expression: *mut Expression,
    ) -> Self {
        ConstDeclaration::new(pos, name, type_, expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericParameter {
    pub name: *mut Identifier,
    pub constraint: optional<*mut TypeExpression>,
}

// The AST re-shuffles generics from the concrete syntax:
// Instead of the generic parameters being part of a normal declaration,
// a declaration with generic parameters gets wrapped in a generic declaration,
// which holds the generic parameters. This corresponds to how you write
// templates in C++, with the template parameters coming before the declaration.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableDeclaration {
    pub base: Declaration,
    pub generic_parameters: VectorGenericParameter,
    pub declaration: *mut CallableDeclaration,
}

impl GenericCallableDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const GENERIC_CALLABLE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorGenericParameter::destroy_3(&raw mut (*this).generic_parameters);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GenericCallableDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut VectorGenericParameter,
        declaration: *mut CallableDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: VectorGenericParameter::new_move(generic_parameters),
            declaration,
        };
        this.base.base.vptr = &raw const GENERIC_CALLABLE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GENERIC_CALLABLE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26GenericCallableDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericCallableDeclarationVtable {
    pub destroy: unsafe fn(*mut GenericCallableDeclaration),
    pub delete: unsafe fn(*mut GenericCallableDeclaration),
}

pub static GENERIC_CALLABLE_DECLARATION_VTABLE: rt::Const<(rt::VTable<GenericCallableDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GENERIC_CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GenericCallableDeclarationVtable {
            destroy: GenericCallableDeclaration::destroy,
            delete: |p0| unsafe {
                GenericCallableDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_5<GenericParameter, CallableDeclaration> for GenericCallableDeclaration {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut VectorGenericParameter,
        declaration: *mut CallableDeclaration,
    ) -> Self {
        GenericCallableDeclaration::new(pos, generic_parameters, declaration)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclaration {
    pub base: Declaration,
    pub generic_parameters: VectorGenericParameter,
    pub declaration: *mut TypeDeclaration,
}

impl GenericTypeDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const GENERIC_TYPE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorGenericParameter::destroy_3(&raw mut (*this).generic_parameters);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GenericTypeDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut VectorGenericParameter,
        declaration: *mut TypeDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: VectorGenericParameter::new_move(generic_parameters),
            declaration,
        };
        this.base.base.vptr = &raw const GENERIC_TYPE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static GENERIC_TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22GenericTypeDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclarationVtable {
    pub destroy: unsafe fn(*mut GenericTypeDeclaration),
    pub delete: unsafe fn(*mut GenericTypeDeclaration),
}

pub static GENERIC_TYPE_DECLARATION_VTABLE: rt::Const<(rt::VTable<GenericTypeDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: GENERIC_TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: GenericTypeDeclarationVtable {
            destroy: GenericTypeDeclaration::destroy,
            delete: |p0| unsafe {
                GenericTypeDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_5<GenericParameter, TypeDeclaration> for GenericTypeDeclaration {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut VectorGenericParameter,
        declaration: *mut TypeDeclaration,
    ) -> Self {
        GenericTypeDeclaration::new(pos, generic_parameters, declaration)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclaration {
    pub base: CallableDeclaration,
    pub generic_parameters: VectorTypeExpression,
    pub body: *mut Statement,
}

impl SpecializationDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const SPECIALIZATION_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeExpression::destroy_3(&raw mut (*this).generic_parameters);
        CallableDeclaration::destroy(this as *mut CallableDeclaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::SpecializationDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        generic_parameters: *mut VectorTypeExpression,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut VectorLabelAndTypes,
        body: *mut Statement,
    ) {
        {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, VectorLabelAndTypes);
            CallableDeclaration::construct(
                this as *mut CallableDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    ParameterList::construct_move(t.p(), parameters);
                    t.live()
                },
                return_type,
                {
                    *t_2.p() = VectorLabelAndTypes::new_move(labels);
                    t_2.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = &raw const SPECIALIZATION_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).generic_parameters = VectorTypeExpression::new_move(generic_parameters);
        (*this).body = body;
    }
}

pub static SPECIALIZATION_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25SpecializationDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclarationVtable {
    pub destroy: unsafe fn(*mut SpecializationDeclaration),
    pub delete: unsafe fn(*mut SpecializationDeclaration),
}

pub static SPECIALIZATION_DECLARATION_VTABLE: rt::Const<(rt::VTable<SpecializationDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SPECIALIZATION_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SpecializationDeclarationVtable {
            destroy: SpecializationDeclaration::destroy,
            delete: |p0| unsafe {
                SpecializationDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstDeclaration {
    pub base: Declaration,
    pub name: *mut Identifier,
    pub type_: *mut TypeExpression,
    pub literal: basic_string<i8>,
}

impl ExternConstDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const EXTERN_CONST_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).literal);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternConstDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        literal: *mut basic_string<i8>,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const EXTERN_CONST_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).name = name;
        (*this).type_ = type_;
        <basic_string<i8>>::construct_move(&raw mut (*this).literal, literal);
    }
}

pub static EXTERN_CONST_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22ExternConstDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstDeclarationVtable {
    pub destroy: unsafe fn(*mut ExternConstDeclaration),
    pub delete: unsafe fn(*mut ExternConstDeclaration),
}

pub static EXTERN_CONST_DECLARATION_VTABLE: rt::Const<(rt::VTable<ExternConstDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: EXTERN_CONST_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ExternConstDeclarationVtable {
            destroy: ExternConstDeclaration::destroy,
            delete: |p0| unsafe {
                ExternConstDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Construct_2<*mut Identifier, TypeExpression> for ExternConstDeclaration {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        literal: *mut basic_string<i8>,
    ) {
        ExternConstDeclaration::construct(this, pos, name, type_, literal)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclaration {
    pub base: TypeDeclaration,
    pub flags: Flags<StructFlag, i32>,
    pub methods: VectorDeclarationPtrAllocator,
    pub fields: VectorStructFieldExpression,
}

impl StructDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const STRUCT_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorStructFieldExpression::destroy_3(&raw mut (*this).fields);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).methods);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StructDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        flags: Flags<StructFlag, i32>,
        name: *mut Identifier,
        methods: *mut VectorDeclarationPtrAllocator,
        fields: *mut VectorStructFieldExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeDeclaration::new(Self::KIND, pos, name),
            flags,
            methods: VectorDeclarationPtrAllocator::new_move(methods),
            fields: VectorStructFieldExpression::new_move(fields),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const STRUCT_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static STRUCT_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17StructDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclarationVtable {
    pub destroy: unsafe fn(*mut StructDeclaration),
    pub delete: unsafe fn(*mut StructDeclaration),
}

pub static STRUCT_DECLARATION_VTABLE: rt::Const<(rt::VTable<StructDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: STRUCT_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: StructDeclarationVtable {
            destroy: StructDeclaration::destroy,
            delete: |p0| unsafe {
                StructDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl New_8<Flags<StructFlag, i32>, Identifier, Declaration, StructFieldExpression> for StructDeclaration {
    #[inline(always)]
    unsafe fn new(
        pos: SourcePosition,
        flags: Flags<StructFlag, i32>,
        name: *mut Identifier,
        methods: *mut VectorDeclarationPtrAllocator,
        fields: *mut VectorStructFieldExpression,
    ) -> Self {
        StructDeclaration::new(pos, flags, name, methods, fields)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclaration {
    pub base: TypeDeclaration,
    pub parent: *mut TypeExpression,
    pub fields: VectorBitFieldDeclaration,
    /// C++ scope (class or nested struct) where the hand-written
    /// `base::BitField<...>` typedefs live, harvested from `@cppScope('...')`.
    /// Empty means no C++ counterpart; Torque emits no drift asserts.
    pub cpp_scope: OptionalStringBasicString,
}

impl BitFieldStructDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BIT_FIELD_STRUCT_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).cpp_scope);
        VectorBitFieldDeclaration::destroy_3(&raw mut (*this).fields);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::BitFieldStructDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        parent: *mut TypeExpression,
        fields: *mut VectorBitFieldDeclaration,
        cpp_scope: *mut OptionalStringBasicString,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = &raw const BIT_FIELD_STRUCT_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).parent = parent;
        (*this).fields = VectorBitFieldDeclaration::new_move(fields);

        OptionalStringBasicString::construct_move(&raw mut (*this).cpp_scope, cpp_scope);
    }
}

pub static BIT_FIELD_STRUCT_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25BitFieldStructDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclarationVtable {
    pub destroy: unsafe fn(*mut BitFieldStructDeclaration),
    pub delete: unsafe fn(*mut BitFieldStructDeclaration),
}

pub static BIT_FIELD_STRUCT_DECLARATION_VTABLE: rt::Const<(rt::VTable<BitFieldStructDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BIT_FIELD_STRUCT_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: BitFieldStructDeclarationVtable {
            destroy: BitFieldStructDeclaration::destroy,
            delete: |p0| unsafe {
                BitFieldStructDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: AstNode,
    pub methods: VectorDeclarationPtrAllocator,
    pub fields: VectorClassFieldExpression,
}

impl ClassBody {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const CLASS_BODY_VTABLE.0.0.slots as *const rt::Table;
        VectorClassFieldExpression::destroy_8(&raw mut (*this).fields);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).methods);
        AstNode::destroy(this as *mut AstNode);
    }

    pub const KIND: AstNodeKind = AstNodeKind::ClassBody;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        methods: *mut VectorDeclarationPtrAllocator,
        fields: *mut VectorClassFieldExpression,
    ) -> Self {
        let mut this = Self {
            base: AstNode::new(Self::KIND, pos),
            methods: VectorDeclarationPtrAllocator::new_move(methods),
            fields: VectorClassFieldExpression::new_move(fields),
        };
        this.base.vptr = &raw const CLASS_BODY_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

pub static CLASS_BODY_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque9ClassBodyE", AST_NODE_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBodyVtable {
    pub destroy: unsafe fn(*mut ClassBody),
    pub delete: unsafe fn(*mut ClassBody),
}

pub static CLASS_BODY_VTABLE: rt::Const<(rt::VTable<ClassBodyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_BODY_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassBodyVtable {
        destroy: ClassBody::destroy,
        delete: |p0| unsafe {
            ClassBody::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base: TypeDeclaration,
    pub flags: Flags<ClassFlag, i32>,
    pub super_: *mut TypeExpression,
    pub generates: OptionalStringBasicString,
    pub methods: VectorDeclarationPtrAllocator,
    pub fields: VectorClassFieldExpression,
    pub instance_type_constraints: InstanceTypeConstraints,
}

impl ClassDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const CLASS_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        VectorClassFieldExpression::destroy_8(&raw mut (*this).fields);
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).methods);
        OptionalStringBasicString::destroy(&raw mut (*this).generates);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: *mut AstNode) -> *mut Self {
        if node.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        if (*node).kind != Self::KIND {
            return std::ptr::null_mut::<Self>();
        }
        node as *mut Self
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ClassDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        flags: Flags<ClassFlag, i32>,
        super_: *mut TypeExpression,
        generates: *mut OptionalStringBasicString,
        methods: *mut VectorDeclarationPtrAllocator,
        fields: *mut VectorClassFieldExpression,
        instance_type_constraints: InstanceTypeConstraints,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = &raw const CLASS_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).flags = flags;
        (*this).super_ = super_;
        OptionalStringBasicString::construct_move(&raw mut (*this).generates, generates);

        (*this).methods = VectorDeclarationPtrAllocator::new_move(methods);

        (*this).fields = VectorClassFieldExpression::new_move(fields);
        (*this).instance_type_constraints = instance_type_constraints;
    }
}

pub static CLASS_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ClassDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclarationVtable {
    pub destroy: unsafe fn(*mut ClassDeclaration),
    pub delete: unsafe fn(*mut ClassDeclaration),
}

pub static CLASS_DECLARATION_VTABLE: rt::Const<(rt::VTable<ClassDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ClassDeclarationVtable {
        destroy: ClassDeclaration::destroy,
        delete: |p0| unsafe {
            ClassDeclaration::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeSelector {
    Any,
    CSA,
    TSA,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppIncludeDeclaration {
    pub base: Declaration,
    pub include_path: basic_string<i8>,
    pub include_selector: IncludeSelector,
}

impl CppIncludeDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CPP_INCLUDE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).include_path);
        Declaration::destroy(this as *mut Declaration);
    }

    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::CppIncludeDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        include_path: *mut basic_string<i8>,
        include_selector: IncludeSelector,
    ) {
        *(this as *mut Declaration) = Declaration::new(Self::KIND, pos);

        (*this).base.base.vptr = &raw const CPP_INCLUDE_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).include_path, include_path);
        (*this).include_selector = include_selector;
    }
}

pub static CPP_INCLUDE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21CppIncludeDeclarationE",
        DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppIncludeDeclarationVtable {
    pub destroy: unsafe fn(*mut CppIncludeDeclaration),
    pub delete: unsafe fn(*mut CppIncludeDeclaration),
}

pub static CPP_INCLUDE_DECLARATION_VTABLE: rt::Const<(rt::VTable<CppIncludeDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CPP_INCLUDE_DECLARATION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: CppIncludeDeclarationVtable {
            destroy: CppIncludeDeclaration::destroy,
            delete: |p0| unsafe {
                CppIncludeDeclaration::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AstNodeClassCheck {
    pub unsafe fn is_instance_of<const N: bool, const M: bool>(node: *mut AstNode) -> bool {
        match (*node).kind {
            AstNodeKind::CallExpression => false,
            AstNodeKind::CallMethodExpression => false,
            AstNodeKind::IntrinsicCallExpression => false,
            AstNodeKind::StructExpression => false,
            AstNodeKind::LogicalOrExpression => false,
            AstNodeKind::LogicalAndExpression => false,
            AstNodeKind::SpreadExpression => false,
            AstNodeKind::ConditionalExpression => false,
            AstNodeKind::IdentifierExpression => N,
            AstNodeKind::StringLiteralExpression => false,
            AstNodeKind::IntegerLiteralExpression => false,
            AstNodeKind::FloatingPointLiteralExpression => false,
            AstNodeKind::FieldAccessExpression => N,
            AstNodeKind::ElementAccessExpression => N,
            AstNodeKind::DereferenceExpression => N,
            AstNodeKind::AssignmentExpression => false,
            AstNodeKind::IncrementDecrementExpression => false,
            AstNodeKind::NewExpression => false,
            AstNodeKind::AssumeTypeImpossibleExpression => false,
            AstNodeKind::StatementExpression => false,
            AstNodeKind::TryLabelExpression => false,
            AstNodeKind::BasicTypeExpression => false,
            AstNodeKind::FunctionTypeExpression => false,
            AstNodeKind::PrecomputedTypeExpression => false,
            AstNodeKind::UnionTypeExpression => false,
            AstNodeKind::BlockStatement => false,
            AstNodeKind::ExpressionStatement => false,
            AstNodeKind::IfStatement => false,
            AstNodeKind::WhileStatement => false,
            AstNodeKind::TypeswitchStatement => false,
            AstNodeKind::ForLoopStatement => false,
            AstNodeKind::BreakStatement => false,
            AstNodeKind::ContinueStatement => false,
            AstNodeKind::ReturnStatement => false,
            AstNodeKind::DebugStatement => false,
            AstNodeKind::AssertStatement => false,
            AstNodeKind::TailCallStatement => false,
            AstNodeKind::VarDeclarationStatement => false,
            AstNodeKind::GotoStatement => false,
            AstNodeKind::AbstractTypeDeclaration => false,
            AstNodeKind::TypeAliasDeclaration => false,
            AstNodeKind::BitFieldStructDeclaration => false,
            AstNodeKind::ClassDeclaration => false,
            AstNodeKind::StructDeclaration => false,
            AstNodeKind::GenericCallableDeclaration => false,
            AstNodeKind::GenericTypeDeclaration => false,
            AstNodeKind::SpecializationDeclaration => false,
            AstNodeKind::ExternConstDeclaration => false,
            AstNodeKind::NamespaceDeclaration => false,
            AstNodeKind::ConstDeclaration => false,
            AstNodeKind::CppIncludeDeclaration => false,
            AstNodeKind::TorqueMacroDeclaration => M,
            AstNodeKind::TorqueBuiltinDeclaration => false,
            AstNodeKind::ExternalMacroDeclaration => M,
            AstNodeKind::ExternalBuiltinDeclaration => false,
            AstNodeKind::ExternalRuntimeDeclaration => false,
            AstNodeKind::IntrinsicDeclaration => false,
            AstNodeKind::Identifier => false,
            AstNodeKind::TryHandler => false,
            AstNodeKind::ClassBody => false,
        }
    }
}

#[inline]
pub unsafe fn is_deferred(stmt: *mut Statement) -> bool {
    let block: *mut BlockStatement = BlockStatement::dynamic_cast(stmt as *mut AstNode);
    if !block.is_null() {
        return (*block).deferred;
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentAst {
    pub _empty: u8,
}

pub unsafe fn make_node<Args0: Copy, Args1: Copy, T: Copy, U: Copy, T_2: Copy, Args2: Copy, Args3: Copy>(
    args: Args0,
    args_2: Args1,
    args_3: T,
    args_4: U,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    *mut SourcePosition: MakeUnique<Args0, Args1, T, U, T_2, Args2, Args3>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique<Args0, Args1, T, U, T_2, Args2, Args3>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
        ),
    )
}

pub unsafe fn make_node_ptr_3<Args0: Copy, T: Copy, T_2: Copy>(
    args: Args0,
    args_2: *mut T,
    args_3: *mut basic_string<i8>,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    T_2: Construct_2<Args0, T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0_ptr::<Args0, T, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_ptr<T: Copy, Args1: Copy, Args2: Copy, T_2: Copy>(
    args: *mut T,
    args_2: *mut Args1,
    mut args_3: Args2,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    *mut SourcePosition: MakeUnique_2<T, Args1, Args2, T_2, *mut T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique_2<T, Args1, Args2, T_2, *mut T>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            &raw mut args_3,
        ),
    )
}

pub unsafe fn make_node_assignment_expression(
    args: *mut Expression,
    args_2: *mut IdentifierExpression,
) -> *mut AssignmentExpression {
    Ast::add_node::<AssignmentExpression>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_assignment_expression_identifier_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_assume_type_impossible_expression(
    args: *mut TypeExpression,
    args_2: *mut Expression,
) -> *mut AssumeTypeImpossibleExpression {
    Ast::add_node_assume_type_impossible_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<TypeExpression, Expression, AssumeTypeImpossibleExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_identifier<T: Copy>(
    args: *mut VectorStringAllocator,
    mut args_2: *mut Identifier,
    args_3: *mut VectorTypeExpression,
) -> *mut T
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    T: New_6,
{
    Ast::add_node::<T>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0_identifier::<T>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            &raw mut args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_basic_type_expression(args: *mut Identifier) -> *mut BasicTypeExpression {
    Ast::add_node::<BasicTypeExpression>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut Identifier, BasicTypeExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_vector<Args0: Copy, T: Copy, T_2: Copy>(
    args: Args0,
    args_2: *mut vector<T, allocator<T>>,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    T_2: New_3<Args0, T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_2::<Args0, T, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_block_statement() -> *mut BlockStatement {
    Ast::add_node::<BlockStatement>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_block_statement(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()),
    )
}

pub unsafe fn make_node_2<T: Copy>() -> *mut T
where
    Ast: AddNode_2<T>,
    T: New_10,
{
    <Ast as AddNode_2<T>>::add_node(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position::<T>(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()),
    )
}

pub unsafe fn make_node_ptr_vector<T: Copy, U: Copy, V: Copy, T_2: Copy>(
    args: *mut T,
    args_2: *mut vector<*mut U, allocator<*mut U>>,
    args_3: *mut vector<*mut V, allocator<*mut V>>,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    vector<*mut U, allocator<*mut U>>: rt::Destroy,
    vector<*mut V, allocator<*mut V>>: rt::Destroy,
    T_2: New_7<T, U, V>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0_ptr_vector::<T, U, V, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_class_body(
    args: *mut VectorDeclarationPtrAllocator,
    args_2: *mut VectorClassFieldExpression,
) -> *mut ClassBody {
    Ast::add_node::<ClassBody>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_class_body(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(), args, args_2),
    )
}

pub unsafe fn make_node_class_declaration(
    args: *mut Identifier,
    args_2: Flags<ClassFlag, i32>,
    args_3: *mut TypeExpression,
    args_4: *mut OptionalStringBasicString,
    args_5: *mut VectorDeclarationPtrAllocator,
    args_6: *mut VectorClassFieldExpression,
    mut args_7: InstanceTypeConstraints,
) -> *mut ClassDeclaration {
    Ast::add_node::<ClassDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_class_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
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

pub unsafe fn make_node_ptr_2<T: Copy, Args1: Copy, Args2: Copy, T_2: Copy>(
    args: *mut T,
    args_2: Args1,
    args_3: Args2,
) -> *mut T_2
where
    Ast: AddNode<T_2>,
    T_2: New_4<T, Args1, Args2>,
{
    <Ast as AddNode<T_2>>::add_node(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0::<T, Args1, Args2, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_const_declaration(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
    args_3: *mut IntrinsicCallExpression,
) -> *mut ConstDeclaration {
    Ast::add_node_const_declaration(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_const_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_3<Args0: Copy, Args1: Copy, T: Copy>(args: *mut Args0, mut args_2: Args1) -> *mut T
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    *mut SourcePosition: MakeUnique_3<Args0, Args1, T>,
{
    Ast::add_node::<T>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique_3<Args0, Args1, T>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            &raw mut args_2,
        ),
    )
}

pub unsafe fn make_node_debug_statement(args: DebugStatementKind) -> *mut DebugStatement {
    Ast::add_node_debug_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<DebugStatementKind, DebugStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_dereference_expression(args: *mut Expression) -> *mut DereferenceExpression {
    Ast::add_node_dereference_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut Expression, DereferenceExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_element_access_expression_expression(
    args: *mut Expression,
    args_2: *mut Expression,
) -> *mut ElementAccessExpression {
    Ast::add_node_element_access_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, Expression, ElementAccessExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_element_access_expression_identifier_expression(
    args: *mut Expression,
    args_2: *mut IdentifierExpression,
) -> *mut ElementAccessExpression {
    Ast::add_node_element_access_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr_2::<Expression, IdentifierExpression, ElementAccessExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_expression_statement_ptr<T: Copy>(args: *mut T) -> *mut ExpressionStatement {
    Ast::add_node_expression_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_ptr_move::<T, ExpressionStatement, Expression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_expression_statement_expression(args: *mut Expression) -> *mut ExpressionStatement {
    Ast::add_node_expression_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut Expression, ExpressionStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_extern_const_declaration(
    args: *mut Identifier,
    args_2: *mut BasicTypeExpression,
    args_3: *mut basic_string<i8>,
) -> *mut ExternConstDeclaration {
    Ast::add_node::<ExternConstDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_extern_const_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_external_builtin_declaration(
    args: bool,
    args_2: bool,
    args_3: *mut Identifier,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
) -> *mut ExternalBuiltinDeclaration {
    Ast::add_node::<ExternalBuiltinDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_external_builtin_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
            &raw mut args_5,
        ),
    )
}

pub unsafe fn make_node_external_macro_declaration(
    args: bool,
    args_2: *mut basic_string<i8>,
    mut args_3: *mut Identifier,
    args_4: *mut OptionalStringBasicString,
    args_5: *mut ParameterList,
    mut args_6: *mut TypeExpression,
    args_7: *mut VectorLabelAndTypes,
) -> *mut ExternalMacroDeclaration {
    Ast::add_node::<ExternalMacroDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_external_macro_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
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

pub unsafe fn make_node_external_runtime_declaration(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut ParameterList,
    mut args_4: *mut TypeExpression,
) -> *mut ExternalRuntimeDeclaration {
    Ast::add_node::<ExternalRuntimeDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_external_runtime_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            &raw mut args_4,
        ),
    )
}

pub unsafe fn make_node_field_access_expression(
    args: *mut Expression,
    args_2: *mut Identifier,
) -> *mut FieldAccessExpression {
    Ast::add_node_field_access_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, Identifier, FieldAccessExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_floating_point_literal_expression(args: f64) -> *mut FloatingPointLiteralExpression {
    Ast::add_node_floating_point_literal_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<f64, FloatingPointLiteralExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_goto_statement(
    args: *mut Identifier,
    args_2: *mut VectorExpressionPtrAllocator_2,
) -> *mut GotoStatement {
    Ast::add_node::<GotoStatement>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_goto_statement(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(), args, args_2),
    )
}

pub unsafe fn make_node_identifier_str(args: *const i8) -> *mut Identifier {
    Ast::add_node::<Identifier>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_identifier(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(), args),
    )
}

pub unsafe fn make_node_identifier_string(args: *mut basic_string<i8>) -> *mut Identifier {
    Ast::add_node::<Identifier>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_string_move::<Identifier>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_identifier_expression_string(
    args: *mut VectorStringAllocator,
    mut args_2: *mut Identifier,
) -> *mut IdentifierExpression {
    Ast::add_node::<IdentifierExpression>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_identifier_expression_string(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            &raw mut args_2,
        ),
    )
}

pub unsafe fn make_node_identifier_expression_identifier(args: *mut Identifier) -> *mut IdentifierExpression {
    Ast::add_node::<IdentifierExpression>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_identifier_expression_identifier(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_integer_literal_expression(args: IntegerLiteral) -> *mut IntegerLiteralExpression {
    Ast::add_node_integer_literal_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<IntegerLiteral, IntegerLiteralExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_logical_and_expression(
    args: *mut Expression,
    args_2: *mut Expression,
) -> *mut LogicalAndExpression {
    Ast::add_node_logical_and_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, Expression, LogicalAndExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_logical_or_expression(
    args: *mut Expression,
    args_2: *mut Expression,
) -> *mut LogicalOrExpression {
    Ast::add_node_logical_or_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, Expression, LogicalOrExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_namespace_declaration(
    args: *mut basic_string<i8>,
    args_2: *mut VectorDeclarationPtrAllocator,
) -> *mut NamespaceDeclaration {
    Ast::add_node::<NamespaceDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_namespace_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_precomputed_type_expression_type(args: *const Type) -> *mut PrecomputedTypeExpression {
    Ast::add_node_precomputed_type_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*const Type, PrecomputedTypeExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_precomputed_type_expression_class_type(args: *mut ClassType) -> *mut PrecomputedTypeExpression {
    Ast::add_node_precomputed_type_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_precomputed_type_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_return_statement_expression_ptr_optional(
    args: optional<*mut Expression>,
) -> *mut ReturnStatement {
    Ast::add_node_return_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<optional<*mut Expression>, ReturnStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_return_statement_expression_ptr(args: *mut Expression) -> *mut ReturnStatement {
    Ast::add_node_return_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_return_statement_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_return_statement_intrinsic_call_expression(
    args: *mut IntrinsicCallExpression,
) -> *mut ReturnStatement {
    Ast::add_node_return_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_return_statement_intrinsic_call_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_specialization_declaration<T: Copy>(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut VectorTypeExpression,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut VectorLabelAndTypes,
    mut args_7: *mut T,
) -> *mut SpecializationDeclaration
where
    *mut SourcePosition: MakeUnique_4<T, *mut T>,
{
    Ast::add_node::<SpecializationDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique_4<T, *mut T>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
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

pub unsafe fn make_node_spread_expression(args: *mut Expression) -> *mut SpreadExpression {
    Ast::add_node_spread_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut Expression, SpreadExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_statement_expression_block_statement(args: *mut BlockStatement) -> *mut StatementExpression {
    Ast::add_node_statement_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_ptr_move::<BlockStatement, StatementExpression, Statement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_statement_expression_statement(args: *mut Statement) -> *mut StatementExpression {
    Ast::add_node_statement_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut Statement, StatementExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_string_literal_expression(args: *mut basic_string<i8>) -> *mut StringLiteralExpression {
    Ast::add_node_string_literal_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_string_move::<StringLiteralExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_tail_call_statement(args: *mut CallExpression) -> *mut TailCallStatement {
    Ast::add_node_tail_call_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<*mut CallExpression, TailCallStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_torque_builtin_declaration(
    args: bool,
    args_2: bool,
    args_3: *mut Identifier,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    mut args_6: bool,
    mut args_7: bool,
    args_8: *mut OptionalStringBasicString,
    mut args_9: optional<*mut Statement>,
) -> *mut TorqueBuiltinDeclaration {
    Ast::add_node::<TorqueBuiltinDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_torque_builtin_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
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

pub unsafe fn make_node_torque_macro_declaration<Args8: Copy>(
    args: bool,
    args_2: *mut Identifier,
    args_3: *mut OptionalStringBasicString,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut VectorLabelAndTypes,
    mut args_7: bool,
    mut args_8: bool,
    mut args_9: Args8,
) -> *mut TorqueMacroDeclaration
where
    *mut SourcePosition: MakeUnique_5<Args8>,
{
    Ast::add_node::<TorqueMacroDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique_5<Args8>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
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

pub unsafe fn make_node_try_label_expression_expression(
    args: *mut Expression,
    args_2: *mut TryHandler,
) -> *mut TryLabelExpression {
    Ast::add_node_try_label_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, TryHandler, TryLabelExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_try_label_expression_statement_expression(
    args: *mut StatementExpression,
    args_2: *mut TryHandler,
) -> *mut TryLabelExpression {
    Ast::add_node_try_label_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_try_label_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_type_alias_declaration(
    args: *mut Identifier,
    args_2: *mut TypeExpression,
) -> *mut TypeAliasDeclaration {
    Ast::add_node_type_alias_declaration(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Identifier, TypeExpression, TypeAliasDeclaration>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_union_type_expression_basic_type_expression(
    args: *mut BasicTypeExpression,
    args_2: *mut BasicTypeExpression,
) -> *mut UnionTypeExpression {
    Ast::add_node_union_type_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_union_type_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_union_type_expression_type_expression_basic_type_expression(
    args: *mut TypeExpression,
    args_2: *mut BasicTypeExpression,
) -> *mut UnionTypeExpression {
    Ast::add_node_union_type_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr_2::<TypeExpression, BasicTypeExpression, UnionTypeExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_union_type_expression_type_expression_type_expression(
    args: *mut TypeExpression,
    args_2: *mut TypeExpression,
) -> *mut UnionTypeExpression {
    Ast::add_node_union_type_expression(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<TypeExpression, TypeExpression, UnionTypeExpression>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_while_statement(args: *mut Expression, args_2: *mut Statement) -> *mut WhileStatement {
    Ast::add_node_while_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_ptr::<Expression, Statement, WhileStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

#[inline]
pub unsafe fn make_field_access_expression(
    object: *mut Expression,
    field: *mut basic_string<i8>,
) -> *mut FieldAccessExpression {
    rt::temp!(t, basic_string<i8>);
    make_node_field_access_expression(
        object,
        make_node_identifier_string({
            <basic_string<i8>>::construct_move(t.p(), field);
            t.live()
        }),
    )
}

#[inline]
pub unsafe fn make_identifier_expression_vector(
    namespace_qualification: *mut VectorStringAllocator,
    name: *mut basic_string<i8>,
    args: *mut VectorTypeExpression,
) -> *mut IdentifierExpression {
    rt::temp!(t, VectorStringAllocator);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorTypeExpression);
    make_node_identifier::<IdentifierExpression>(
        {
            *t.p() = VectorStringAllocator::new_move(namespace_qualification);
            t.live()
        },
        make_node_identifier_string({
            <basic_string<i8>>::construct_move(t_2.p(), name);
            t_2.live()
        }),
        {
            *t_3.p() = VectorTypeExpression::new_move(args);
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn make_identifier_expression(name: *mut basic_string<i8>) -> *mut IdentifierExpression {
    rt::temp!(t, VectorStringAllocator);
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, VectorTypeExpression);
    make_identifier_expression_vector(
        {
            *t.p() = VectorStringAllocator::new();
            t.live()
        },
        {
            <basic_string<i8>>::construct_move(t_2.p(), name);
            t_2.live()
        },
        {
            *t_3.p() = VectorTypeExpression::new();
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn make_call_expression(
    callee: *mut IdentifierExpression,
    arguments: *mut VectorExpressionPtrAllocator_2,
    labels: *mut VectorIdentifier_2,
) -> *mut CallExpression {
    make_node_ptr_vector::<IdentifierExpression, Expression, Identifier, CallExpression>(
        callee,
        &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(arguments)).0,
        &mut rt::scoped(VectorIdentifier_2::new_move(labels)).0,
    )
}

#[inline]
pub unsafe fn make_call_expression_string(
    callee: *mut basic_string<i8>,
    arguments: *mut VectorExpressionPtrAllocator_2,
    labels: *mut VectorIdentifier_2,
) -> *mut CallExpression {
    rt::temp!(t, basic_string<i8>);
    rt::temp!(t_2, VectorExpressionPtrAllocator_2);
    rt::temp!(t_3, VectorIdentifier_2);
    make_call_expression(
        make_identifier_expression({
            <basic_string<i8>>::construct_move(t.p(), callee);
            t.live()
        }),
        {
            *t_2.p() = VectorExpressionPtrAllocator_2::new_move(arguments);
            t_2.live()
        },
        {
            *t_3.p() = VectorIdentifier_2::new_move(labels);
            t_3.live()
        },
    )
}

#[inline]
pub unsafe fn make_const_declaration_statement(
    name: *mut basic_string<i8>,
    initializer: *mut Expression,
) -> *mut VarDeclarationStatement {
    rt::temp!(t, basic_string<i8>);
    make_node::<
        bool,
        *mut Identifier,
        optional<*mut TypeExpression>,
        *mut Expression,
        VarDeclarationStatement,
        optional<*mut TypeExpression>,
        *mut Expression,
    >(
        /* const_qualified= */ true,
        make_node_identifier_string({
            <basic_string<i8>>::construct_move(t.p(), name);
            t.live()
        }),
        optional::<*mut TypeExpression>::new_4(),
        initializer,
    )
}
