// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ast.h

use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::map::MapSourceIdSet;
use crate::lib::memory::{
    Delete, NewWithPos, NewWithPosAndCall, NewWithPosAndCallee, NewWithPosAndCondition, NewWithPosAndIdentifier,
    NewWithPosAndIncludePath, NewWithPosAndIsConstexpr, NewWithPosAndKind, NewWithPosAndLeft, NewWithPosAndName,
    NewWithPosAndNameString, NewWithPosAndNamespaceQualification, NewWithPosAndTarget, allocator, default_delete,
    make_unique_with_args_0, make_unique_with_args_0_2, make_unique_with_args_0_identifier,
    make_unique_with_args_0_vector, make_unique_with_args_move_source_position, make_unique_with_args_ptr_move,
    make_unique_with_args_source_position, make_unique_with_args_source_position_2,
    make_unique_with_args_source_position_ptr, make_unique_with_args_source_position_ptr_2,
    make_unique_with_args_source_position_vector, make_unique_with_args_source_position_vector_2,
    make_unique_with_args_string_move, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalAnnotationParameter, OptionalStringBasicString, optional};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::set::SetSourceId;
use crate::lib::string::{eq_str, string};
use crate::lib::vector::{GenericParameters, LabelAndTypesVector, NameVector, VectorAstNode, vector};
use crate::src::base::contextual::{Construct, ContextualVariable};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags, StructFlags, bitand_4};
use crate::src::base::logging::{cmp_eq_impl_bool, v8_fatal};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::constants::{AbstractTypeFlag, FieldSynchronization, is_constexpr_name};
use crate::src::torque::copies::lib::memory::{
    make_unique_assignment_expression_identifier_expression, make_unique_block_statement,
    make_unique_class_declaration, make_unique_const_declaration, make_unique_extern_const_declaration,
    make_unique_external_builtin_declaration, make_unique_external_macro_declaration,
    make_unique_external_runtime_declaration, make_unique_goto_statement, make_unique_identifier,
    make_unique_identifier_expression_identifier, make_unique_identifier_expression_string,
    make_unique_precomputed_type_expression, make_unique_return_statement_expression,
    make_unique_return_statement_intrinsic_call_expression, make_unique_torque_builtin_declaration,
    make_unique_try_label_expression, make_unique_union_type_expression,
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
        Self { vptr: rt::table!(AST_NODE_VTABLE), kind, pos }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AstNodeVtable)).delete)(this) }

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

rt::forward!(AstNode as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        this.base.vptr = rt::table!(EXPRESSION_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Self>,
    ) {
        ((**(this as *const *const ExpressionVtable)).visit_all_sub_expressions)(this, callback)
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
        this.base.base.vptr = rt::table!(LOCATION_EXPRESSION_VTABLE);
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
        this.base.vptr = rt::table!(TYPE_EXPRESSION_VTABLE);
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
        this.base.vptr = rt::table!(DECLARATION_VTABLE);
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
        this.base.vptr = rt::table!(STATEMENT_VTABLE);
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
    pub declarations: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub name: string,
}

impl NamespaceDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NamespaceDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(NAMESPACE_DECLARATION_VTABLE);
        string::destroy(&raw mut (*this).name);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).declarations);
        Declaration::destroy(this as *mut Declaration);
    }
}

rt::forward!(NamespaceDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl NamespaceDeclaration {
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
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut string,
        declarations: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            declarations: vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(declarations),
            name: string::new_copy(name),
        };
        this.base.base.vptr = rt::table!(NAMESPACE_DECLARATION_VTABLE);
        this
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

rt::forward!(NamespaceDeclaration as NewWithPosAndNameString<string, *mut Declaration>: new(pos: SourcePosition, name: *mut string, declarations: *mut vector<*mut Declaration, allocator<*mut Declaration>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescription {
    pub pos: SourcePosition,
    pub name: string,
    pub constexpr_generates: string,
    pub is_open: bool,
    pub entries: vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>,
}

impl EnumDescription {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            pos: (*other).pos,
            name: string::new_move(&raw mut (*other).name),
            constexpr_generates: string::new_move(&raw mut (*other).constexpr_generates),
            is_open: (*other).is_open,
            entries: vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::new_move(
                &raw mut (*other).entries,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::destroy_4(&raw mut (*this).entries);
        string::destroy(&raw mut (*this).constexpr_generates);
        string::destroy(&raw mut (*this).name);
    }
}

rt::forward!(EnumDescription as NewWithZone<*mut EnumDescription, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(EnumDescription as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescriptionEntry {
    pub name: string,
    pub alias_entry: string,
}

impl EnumDescriptionEntry {
    #[inline]
    pub unsafe fn new(name: *mut string, alias_entry: *mut string) -> Self {
        Self { name: string::new_move(name), alias_entry: string::new_move(alias_entry) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: string::new_move(&raw mut (*other).name),
            alias_entry: string::new_move(&raw mut (*other).alias_entry),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).alias_entry);
        string::destroy(&raw mut (*this).name);
    }
}

impl EnumDescription {
    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut string,
        constexpr_generates: *mut string,
        is_open: bool,
        entries: *mut vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>,
    ) -> Self {
        Self {
            pos,
            name: string::new_move(name),
            constexpr_generates: string::new_move(constexpr_generates),
            is_open,
            entries: vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::new_move(entries),
        }
    }
}

impl rt::Destroy for EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumDescription) { EnumDescription::destroy(this) }
}

rt::forward!(EnumDescriptionEntry as NewWithZone<*mut EnumDescriptionEntry, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(EnumDescriptionEntry as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ast {
    pub declarations: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub nodes: VectorAstNode,
    pub declared_imports: MapSourceIdSet,
    pub enum_descriptions: vector<EnumDescription, allocator<EnumDescription>>,
}

impl Ast {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).declarations =
            vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut (*other).declarations);
        (*this).nodes = VectorAstNode::new_move(&raw mut (*other).nodes);
        MapSourceIdSet::construct_move(&raw mut (*this).declared_imports, &raw mut (*other).declared_imports);
        (*this).enum_descriptions =
            vector::<EnumDescription, allocator<EnumDescription>>::new_move(&raw mut (*other).enum_descriptions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<EnumDescription, allocator<EnumDescription>>::destroy_4(&raw mut (*this).enum_descriptions);
        MapSourceIdSet::destroy_source_id(&raw mut (*this).declared_imports);
        VectorAstNode::destroy_4(&raw mut (*this).nodes);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).declarations);
    }
}

rt::forward!(Ast as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Ast {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).declarations = vector::<*mut Declaration, allocator<*mut Declaration>>::new();
        (*this).nodes = VectorAstNode::new();
        MapSourceIdSet::construct(&raw mut (*this).declared_imports);
        (*this).enum_descriptions = vector::<EnumDescription, allocator<EnumDescription>>::new();
    }

    #[inline]
    pub unsafe fn declarations(this: *mut Self) -> *mut vector<*mut Declaration, allocator<*mut Declaration>> {
        &raw mut (*this).declarations
    }

    #[inline]
    pub unsafe fn add_node<T: Copy>(this: *mut Self, mut node: unique_ptr<T, default_delete<T>>) -> *mut T
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _node = rt::guard(&raw mut node);
        let result: *mut T = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr::<
                unique_ptr<T, default_delete<T>>,
                T,
            >(&raw mut node))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_assume_type_impossible_expression(
        this: *mut Self,
        mut node: unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>,
    ) -> *mut AssumeTypeImpossibleExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut AssumeTypeImpossibleExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_assume_type_impossible_expression(
                    &raw mut node,
                ),
            )
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_break_statement(
        this: *mut Self,
        mut node: unique_ptr<BreakStatement, default_delete<BreakStatement>>,
    ) -> *mut BreakStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut BreakStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_break_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_conditional_expression(
        this: *mut Self,
        mut node: unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>,
    ) -> *mut ConditionalExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConditionalExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_conditional_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_const_declaration(
        this: *mut Self,
        mut node: unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>,
    ) -> *mut ConstDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut ConstDeclaration = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_const_declaration(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_continue_statement(
        this: *mut Self,
        mut node: unique_ptr<ContinueStatement, default_delete<ContinueStatement>>,
    ) -> *mut ContinueStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ContinueStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_continue_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_debug_statement(
        this: *mut Self,
        mut node: unique_ptr<DebugStatement, default_delete<DebugStatement>>,
    ) -> *mut DebugStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut DebugStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_debug_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_dereference_expression(
        this: *mut Self,
        mut node: unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>,
    ) -> *mut DereferenceExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut DereferenceExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_dereference_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_element_access_expression(
        this: *mut Self,
        mut node: unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>,
    ) -> *mut ElementAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut ElementAccessExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_element_access_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_expression_statement(
        this: *mut Self,
        mut node: unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>,
    ) -> *mut ExpressionStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ExpressionStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_expression_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_field_access_expression(
        this: *mut Self,
        mut node: unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>,
    ) -> *mut FieldAccessExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FieldAccessExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_field_access_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_floating_point_literal_expression(
        this: *mut Self,
        mut node: unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>,
    ) -> *mut FloatingPointLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut FloatingPointLiteralExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_floating_point_literal_expression(
                    &raw mut node,
                ),
            )
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_increment_decrement_expression(
        this: *mut Self,
        mut node: unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>,
    ) -> *mut IncrementDecrementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IncrementDecrementExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_increment_decrement_expression(
                    &raw mut node,
                ),
            )
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_integer_literal_expression(
        this: *mut Self,
        mut node: unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>,
    ) -> *mut IntegerLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut IntegerLiteralExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_integer_literal_expression(
                    &raw mut node,
                ),
            )
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_and_expression(
        this: *mut Self,
        mut node: unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>,
    ) -> *mut LogicalAndExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalAndExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_logical_and_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_or_expression(
        this: *mut Self,
        mut node: unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>,
    ) -> *mut LogicalOrExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut LogicalOrExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_logical_or_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_precomputed_type_expression(
        this: *mut Self,
        mut node: unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>,
    ) -> *mut PrecomputedTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut PrecomputedTypeExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_precomputed_type_expression(
                    &raw mut node,
                ),
            )
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_return_statement(
        this: *mut Self,
        mut node: unique_ptr<ReturnStatement, default_delete<ReturnStatement>>,
    ) -> *mut ReturnStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut ReturnStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_return_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_spread_expression(
        this: *mut Self,
        mut node: unique_ptr<SpreadExpression, default_delete<SpreadExpression>>,
    ) -> *mut SpreadExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut SpreadExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_spread_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_statement_expression(
        this: *mut Self,
        mut node: unique_ptr<StatementExpression, default_delete<StatementExpression>>,
    ) -> *mut StatementExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StatementExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_statement_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_string_literal_expression(
        this: *mut Self,
        mut node: unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>,
    ) -> *mut StringLiteralExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut StringLiteralExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_string_literal_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_tail_call_statement(
        this: *mut Self,
        mut node: unique_ptr<TailCallStatement, default_delete<TailCallStatement>>,
    ) -> *mut TailCallStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut TailCallStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_tail_call_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_try_label_expression(
        this: *mut Self,
        mut node: unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>,
    ) -> *mut TryLabelExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut TryLabelExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_try_label_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_type_alias_declaration(
        this: *mut Self,
        mut node: unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>,
    ) -> *mut TypeAliasDeclaration {
        let _node = rt::guard(&raw mut node);
        let result: *mut TypeAliasDeclaration = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_type_alias_declaration(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_union_type_expression(
        this: *mut Self,
        mut node: unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>,
    ) -> *mut UnionTypeExpression {
        let _node = rt::guard(&raw mut node);
        let result: *mut UnionTypeExpression = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_union_type_expression(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn add_node_while_statement(
        this: *mut Self,
        mut node: unique_ptr<WhileStatement, default_delete<WhileStatement>>,
    ) -> *mut WhileStatement {
        let _node = rt::guard(&raw mut node);
        let result: *mut WhileStatement = node.get();
        VectorAstNode::push_back_move_5(
            &raw mut (*this).nodes,
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_while_statement(
                &raw mut node,
            ))
            .0,
        );
        result
    }

    #[inline]
    pub unsafe fn declare_import_for_current_file(this: *mut Self, import_id: SourceId) {
        SetSourceId::insert_copy_2(
            MapSourceIdSet::index_copy_source_id(
                &raw mut (*this).declared_imports,
                &raw const (*ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()).source,
            ),
            &raw const import_id,
        );
    }

    #[inline]
    pub unsafe fn add_enum_description(this: *mut Self, description: *mut EnumDescription) {
        rt::scoped!(string, name = string::new_copy(&raw const (*description).name));
        // Suppress unused in release.
        vector::<EnumDescription, allocator<EnumDescription>>::push_back_move_8(
            &raw mut (*this).enum_descriptions,
            description,
        );
    }

    #[inline]
    pub unsafe fn enum_descriptions(this: *mut Self) -> *mut vector<EnumDescription, allocator<EnumDescription>> {
        &raw mut (*this).enum_descriptions
    }
}

impl rt::Destroy for Ast {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ast) { Ast::destroy(this) }
}

rt::forward!(Ast as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(Ast as AddNodeBreakStatement<BreakStatement>: add_node(this: *mut Self, node: unique_ptr<BreakStatement, default_delete<BreakStatement>>) -> *mut BreakStatement = Self::add_node_break_statement);
rt::forward!(Ast as AddNode<ConditionalExpression>: add_node(this: *mut Self, node: unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>) -> *mut ConditionalExpression = Self::add_node_conditional_expression);
rt::forward!(Ast as AddNode<ConstDeclaration>: add_node(this: *mut Self, node: unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>) -> *mut ConstDeclaration = Self::add_node_const_declaration);
rt::forward!(Ast as AddNodeBreakStatement<ContinueStatement>: add_node(this: *mut Self, node: unique_ptr<ContinueStatement, default_delete<ContinueStatement>>) -> *mut ContinueStatement = Self::add_node_continue_statement);
rt::forward!(Ast as AddNode<IncrementDecrementExpression>: add_node(this: *mut Self, node: unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>) -> *mut IncrementDecrementExpression = Self::add_node_increment_decrement_expression);

pub static THIS_PARAMETER_NAME: rt::Const<*const i8> = rt::Const::new(c"this".as_ptr());

/// A Identifier is a string with a SourcePosition attached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: AstNode,
    pub value: string,
}

impl Identifier {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IdentifierVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(IDENTIFIER_VTABLE);
        string::destroy(&raw mut (*this).value);
        AstNode::destroy(this as *mut AstNode);
    }
}

rt::forward!(Identifier as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Identifier {
    pub const KIND: AstNodeKind = AstNodeKind::Identifier;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, identifier: *mut string) -> Self {
        let mut this = Self { base: AstNode::new(Self::KIND, pos), value: string::new_move(identifier) };
        this.base.vptr = rt::table!(IDENTIFIER_VTABLE);
        this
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

rt::forward!(Identifier as NewWithPosAndIdentifier: new(pos: SourcePosition, identifier: *mut string) -> Self = Self::new);

#[inline]
pub unsafe fn print_identifier(os: *mut ostream, id: *mut Identifier) -> *mut ostream {
    print_string(os, &raw const (*id).value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpression {
    pub base: LocationExpression,
    pub namespace_qualification: vector<string, allocator<string>>,
    pub name: *mut Identifier,
    pub generic_arguments: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
}

impl IdentifierExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IdentifierExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(IDENTIFIER_EXPRESSION_VTABLE);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).generic_arguments);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).namespace_qualification);
        LocationExpression::destroy(this as *mut LocationExpression);
    }
}

rt::forward!(IdentifierExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IdentifierExpression {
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
        namespace_qualification: *mut vector<string, allocator<string>>,
        name: *mut Identifier,
        args: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    ) -> Self {
        let mut this = Self {
            base: LocationExpression::new(Self::KIND, pos),
            namespace_qualification: vector::<string, allocator<string>>::new_move(namespace_qualification),
            name,
            generic_arguments: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(args),
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IDENTIFIER_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        args: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    ) -> Self {
        Self::with_namespace_qualification(
            pos,
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            name,
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(args)).0,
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
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(IdentifierExpression as NewWithPosAndNamespaceQualification: new(pos: SourcePosition, namespace_qualification: *mut vector<string, allocator<string>>, name: *mut Identifier, args: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) -> Self = Self::with_namespace_qualification);
rt::forward!(IdentifierExpression as NewWithPosAndName<*mut Identifier, *mut TypeExpression>: new(pos: SourcePosition, name: *mut Identifier, args: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpression {
    pub base: Expression,
    pub name: *mut Identifier,
    pub generic_arguments: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
}

impl IntrinsicCallExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IntrinsicCallExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(INTRINSIC_CALL_EXPRESSION_VTABLE);
        vector::<*mut Expression, allocator<*mut Expression>>::destroy_3(&raw mut (*this).arguments);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).generic_arguments);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(IntrinsicCallExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IntrinsicCallExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::IntrinsicCallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        generic_arguments: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            name,
            generic_arguments: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                generic_arguments,
            ),
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments),
        };
        this.base.base.vptr = rt::table!(INTRINSIC_CALL_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for argument in rt::values(
            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*this).arguments).__i,
            vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut (*this).arguments).__i,
        ) {
            Expression::dyn_visit_all_sub_expressions(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(IntrinsicCallExpression as NewWithPosAndCallee<Identifier, TypeExpression, Expression>: new(pos: SourcePosition, name: *mut Identifier, generic_arguments: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>, arguments: *mut vector<*mut Expression, allocator<*mut Expression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpression {
    pub base: Expression,
    pub target: *mut Expression,
    pub method: *mut IdentifierExpression,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
    pub labels: NameVector,
}

impl CallMethodExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallMethodExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALL_METHOD_EXPRESSION_VTABLE);
        NameVector::destroy_3(&raw mut (*this).labels);
        vector::<*mut Expression, allocator<*mut Expression>>::destroy_3(&raw mut (*this).arguments);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(CallMethodExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallMethodExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::CallMethodExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        target: *mut Expression,
        method: *mut IdentifierExpression,
        arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
        labels: *mut NameVector,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            target,
            method,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments),
            labels: NameVector::new_move(labels),
        };
        this.base.base.vptr = rt::table!(CALL_METHOD_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).target,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        IdentifierExpression::visit_all_sub_expressions(
            (*this).method,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        for argument in rt::values(
            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*this).arguments).__i,
            vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut (*this).arguments).__i,
        ) {
            Expression::dyn_visit_all_sub_expressions(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(CallMethodExpression as NewWithPosAndTarget<*mut Expression, IdentifierExpression, Expression, *mut Identifier>: new(pos: SourcePosition, target: *mut Expression, method: *mut IdentifierExpression, arguments: *mut vector<*mut Expression, allocator<*mut Expression>>, labels: *mut NameVector) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    pub callee: *mut IdentifierExpression,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
    pub labels: NameVector,
}

impl CallExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALL_EXPRESSION_VTABLE);
        NameVector::destroy_3(&raw mut (*this).labels);
        vector::<*mut Expression, allocator<*mut Expression>>::destroy_3(&raw mut (*this).arguments);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(CallExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallExpression {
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
        arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
        labels: *mut NameVector,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            callee,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments),
            labels: NameVector::new_move(labels),
        };
        this.base.base.vptr = rt::table!(CALL_EXPRESSION_VTABLE);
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
            vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(&raw mut (*this).arguments).__i,
            vector::<*mut Expression, allocator<*mut Expression>>::end_mut(&raw mut (*this).arguments).__i,
        ) {
            Expression::dyn_visit_all_sub_expressions(
                argument,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(CallExpression as NewWithPosAndCallee<IdentifierExpression, Expression, Identifier>: new(pos: SourcePosition, callee: *mut IdentifierExpression, arguments: *mut vector<*mut Expression, allocator<*mut Expression>>, labels: *mut NameVector) -> Self = Self::new);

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
    pub initializers: vector<NameAndExpression, allocator<NameAndExpression>>,
}

impl StructExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StructExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(STRUCT_EXPRESSION_VTABLE);
        vector::<NameAndExpression, allocator<NameAndExpression>>::destroy_3(&raw mut (*this).initializers);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(StructExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StructExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StructExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut vector<NameAndExpression, allocator<NameAndExpression>>,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            type_,
            initializers: vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(initializers),
        };
        this.base.base.vptr = rt::table!(STRUCT_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for initializer in rt::each(
            vector::<NameAndExpression, allocator<NameAndExpression>>::begin_mut(&raw mut (*this).initializers).__i,
            vector::<NameAndExpression, allocator<NameAndExpression>>::end_mut(&raw mut (*this).initializers).__i,
        ) {
            Expression::dyn_visit_all_sub_expressions(
                (*initializer).expression,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(StructExpression as NewWithPosAndName<*mut TypeExpression, NameAndExpression>: new(pos: SourcePosition, type_: *mut TypeExpression, initializers: *mut vector<NameAndExpression, allocator<NameAndExpression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalOrExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LogicalOrExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(LogicalOrExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LogicalOrExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalOrExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.base.base.vptr = rt::table!(LOGICAL_OR_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).left,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).right,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(LogicalOrExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpression {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalAndExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LogicalAndExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(LogicalAndExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LogicalAndExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalAndExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.base.base.vptr = rt::table!(LOGICAL_AND_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).left,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).right,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(LogicalAndExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, left: *mut Expression, right: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpression {
    pub base: Expression,
    pub spreadee: *mut Expression,
}

impl SpreadExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SpreadExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(SpreadExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SpreadExpression {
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
        this.base.base.vptr = rt::table!(SPREAD_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).spreadee,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(SpreadExpression as NewWithPosAndCall<*mut Expression>: new(pos: SourcePosition, spreadee: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub condition: *mut Expression,
    pub if_true: *mut Expression,
    pub if_false: *mut Expression,
}

impl ConditionalExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConditionalExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(ConditionalExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ConditionalExpression {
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
        this.base.base.vptr = rt::table!(CONDITIONAL_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).condition,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).if_true,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).if_false,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(ConditionalExpression as NewWithPosAndCondition<Expression, *mut Expression, *mut Expression>: new(pos: SourcePosition, condition: *mut Expression, if_true: *mut Expression, if_false: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpression {
    pub base: Expression,
    pub literal: string,
}

impl StringLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StringLiteralExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(STRING_LITERAL_EXPRESSION_VTABLE);
        string::destroy(&raw mut (*this).literal);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(StringLiteralExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StringLiteralExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StringLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, literal: *mut string) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), literal: string::new_move(literal) };
        this.base.base.vptr = rt::table!(STRING_LITERAL_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(StringLiteralExpression as NewWithPosAndIdentifier: new(pos: SourcePosition, literal: *mut string) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpression {
    pub base: Expression,
    pub value: IntegerLiteral,
}

impl IntegerLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IntegerLiteralExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(IntegerLiteralExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IntegerLiteralExpression {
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
        this.base.base.vptr = rt::table!(INTEGER_LITERAL_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(IntegerLiteralExpression as NewWithPosAndCall<IntegerLiteral>: new(pos: SourcePosition, value: IntegerLiteral) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpression {
    pub base: Expression,
    pub value: f64,
}

impl FloatingPointLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FloatingPointLiteralExpressionVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(FloatingPointLiteralExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FloatingPointLiteralExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::FloatingPointLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: f64) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), value };
        this.base.base.vptr = rt::table!(FLOATING_POINT_LITERAL_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(FloatingPointLiteralExpression as NewWithPosAndCall<f64>: new(pos: SourcePosition, value: f64) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpression {
    pub base: LocationExpression,
    pub array: *mut Expression,
    pub index: *mut Expression,
}

impl ElementAccessExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ElementAccessExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }
}

rt::forward!(ElementAccessExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ElementAccessExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ElementAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, array: *mut Expression, index: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), array, index };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(ELEMENT_ACCESS_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).array,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).index,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, &raw mut (*this).base.base);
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

rt::forward!(ElementAccessExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, array: *mut Expression, index: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpression {
    pub base: LocationExpression,
    pub object: *mut Expression,
    pub field: *mut Identifier,
}

impl FieldAccessExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FieldAccessExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }
}

rt::forward!(FieldAccessExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FieldAccessExpression {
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
        *(&raw mut this as *mut *const rt::Table) = rt::table!(FIELD_ACCESS_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).object,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, &raw mut (*this).base.base);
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

rt::forward!(FieldAccessExpression as NewWithPosAndLeft<Expression, Identifier>: new(pos: SourcePosition, object: *mut Expression, field: *mut Identifier) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpression {
    pub base: LocationExpression,
    pub reference: *mut Expression,
}

impl DereferenceExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DereferenceExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocationExpression::destroy(this as *mut LocationExpression); }
}

rt::forward!(DereferenceExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DereferenceExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::DereferenceExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, reference: *mut Expression) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), reference };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(DEREFERENCE_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).reference,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, &raw mut (*this).base.base);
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

rt::forward!(DereferenceExpression as NewWithPosAndCall<*mut Expression>: new(pos: SourcePosition, reference: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub location: *mut Expression,
    pub op: OptionalStringBasicString,
    pub value: *mut Expression,
}

impl AssignmentExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AssignmentExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ASSIGNMENT_EXPRESSION_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).op);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(AssignmentExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AssignmentExpression {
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

        (*this).base.base.vptr = rt::table!(ASSIGNMENT_EXPRESSION_VTABLE);
        (*this).location = location;
        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).op, op);
        (*this).value = value;
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).location,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        Expression::dyn_visit_all_sub_expressions(
            (*this).value,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const IncrementDecrementExpressionVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(IncrementDecrementExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IncrementDecrementExpression {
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
        this.base.base.vptr = rt::table!(INCREMENT_DECREMENT_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).location,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(IncrementDecrementExpression as NewWithPosAndCondition<Expression, IncrementDecrementOperator, bool>: new(pos: SourcePosition, location: *mut Expression, op: IncrementDecrementOperator, postfix: bool) -> Self = Self::new);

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const AssumeTypeImpossibleExpressionVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(AssumeTypeImpossibleExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AssumeTypeImpossibleExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AssumeTypeImpossibleExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, excluded_type: *mut TypeExpression, expression: *mut Expression) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), excluded_type, expression };
        this.base.base.vptr = rt::table!(ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        Expression::dyn_visit_all_sub_expressions(
            (*this).expression,
            &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
        );
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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

rt::forward!(AssumeTypeImpossibleExpression as NewWithPosAndLeft<TypeExpression, Expression>: new(pos: SourcePosition, excluded_type: *mut TypeExpression, expression: *mut Expression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub type_: *mut TypeExpression,
    pub initializers: vector<NameAndExpression, allocator<NameAndExpression>>,
    pub clear_padding: bool,
}

impl NewExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NewExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(NEW_EXPRESSION_VTABLE);
        vector::<NameAndExpression, allocator<NameAndExpression>>::destroy_3(&raw mut (*this).initializers);
        Expression::destroy(this as *mut Expression);
    }
}

rt::forward!(NewExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl NewExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::NewExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: *mut TypeExpression,
        initializers: *mut vector<NameAndExpression, allocator<NameAndExpression>>,
        clear_padding: bool,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            type_,
            initializers: vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(initializers),
            clear_padding,
        };
        this.base.base.vptr = rt::table!(NEW_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut Expression>,
    ) {
        for initializer in rt::each(
            vector::<NameAndExpression, allocator<NameAndExpression>>::begin_mut(&raw mut (*this).initializers).__i,
            vector::<NameAndExpression, allocator<NameAndExpression>>::end_mut(&raw mut (*this).initializers).__i,
        ) {
            Expression::dyn_visit_all_sub_expressions(
                (*initializer).expression,
                &mut rt::scoped(function::<*const __policy_storage, *mut Expression>::new_copy(callback)).0,
            );
        }
        function::<*const __policy_storage, *mut Expression>::call_2(callback, this as *mut Expression);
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
    pub names: NameVector,
    pub types: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    pub implicit_kind: ImplicitKind,
    pub implicit_kind_pos: SourcePosition,
    pub implicit_count: usize,
    pub has_varargs: bool,
    pub arguments_variable: string,
}

impl ParameterList {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            names: NameVector::new(),
            types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new(),
            implicit_kind: ImplicitKind::NoImplicit,
            implicit_kind_pos: SourcePosition::invalid(),
            implicit_count: 0,
            has_varargs: false,
            arguments_variable: string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            names: NameVector::new_copy_2(&raw const (*other).names),
            types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_copy_2(&raw const (*other).types),
            implicit_kind: (*other).implicit_kind,
            implicit_kind_pos: (*other).implicit_kind_pos,
            implicit_count: (*other).implicit_count,
            has_varargs: (*other).has_varargs,
            arguments_variable: string::new_copy(&raw const (*other).arguments_variable),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            names: NameVector::new_move(&raw mut (*other).names),
            types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut (*other).types),
            implicit_kind: (*other).implicit_kind,
            implicit_kind_pos: (*other).implicit_kind_pos,
            implicit_count: (*other).implicit_count,
            has_varargs: (*other).has_varargs,
            arguments_variable: string::new_move(&raw mut (*other).arguments_variable),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).arguments_variable);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).types);
        NameVector::destroy_3(&raw mut (*this).names);
    }
}

rt::forward!(ParameterList as NewWithZone<*mut ParameterList, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

impl ParameterList {
    #[inline]
    pub unsafe fn empty(ret: *mut Self) {
        *ret = Self {
            names: NameVector::new(),
            types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new(),
            implicit_kind: ImplicitKind::NoImplicit,
            implicit_kind_pos: SourcePosition::invalid(),
            implicit_count: 0,
            has_varargs: false,
            arguments_variable: string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)),
        };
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
    pub namespace_qualification: vector<string, allocator<string>>,
    pub is_constexpr: bool,
    pub name: *mut Identifier,
    pub generic_arguments: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
}

impl BasicTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BasicTypeExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(BASIC_TYPE_EXPRESSION_VTABLE);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).generic_arguments);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).namespace_qualification);
        TypeExpression::destroy(this as *mut TypeExpression);
    }
}

rt::forward!(BasicTypeExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BasicTypeExpression {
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
        namespace_qualification: *mut vector<string, allocator<string>>,
        name: *mut Identifier,
        generic_arguments: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::KIND, pos),
            namespace_qualification: vector::<string, allocator<string>>::new_move(namespace_qualification),
            is_constexpr: is_constexpr_name(string::to_string_view(&raw const (*name).value)),
            name,
            generic_arguments: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                generic_arguments,
            ),
        };
        this.base.base.vptr = rt::table!(BASIC_TYPE_EXPRESSION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier) -> Self {
        Self::with_namespace_qualification(
            pos,
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            name,
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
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

rt::forward!(BasicTypeExpression as NewWithPosAndNamespaceQualification: new(pos: SourcePosition, namespace_qualification: *mut vector<string, allocator<string>>, name: *mut Identifier, generic_arguments: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) -> Self = Self::with_namespace_qualification);
rt::forward!(BasicTypeExpression as NewWithPosAndCall<*mut Identifier>: new(pos: SourcePosition, name: *mut Identifier) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpression {
    pub base: TypeExpression,
    pub parameters: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    pub return_type: *mut TypeExpression,
}

impl FunctionTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const FunctionTypeExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FUNCTION_TYPE_EXPRESSION_VTABLE);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).parameters);
        TypeExpression::destroy(this as *mut TypeExpression);
    }
}

rt::forward!(FunctionTypeExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FunctionTypeExpression {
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
        parameters: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        return_type: *mut TypeExpression,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::KIND, pos),
            parameters: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(parameters),
            return_type,
        };
        this.base.base.vptr = rt::table!(FUNCTION_TYPE_EXPRESSION_VTABLE);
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

rt::forward!(FunctionTypeExpression as NewWithPosAndIncludePath<vector<*mut TypeExpression, allocator<*mut TypeExpression>>, *mut TypeExpression>: new(pos: SourcePosition, parameters: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>, return_type: *mut TypeExpression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpression {
    pub base: TypeExpression,
    pub type_: *const Type,
}

impl PrecomputedTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PrecomputedTypeExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeExpression::destroy(this as *mut TypeExpression); }
}

rt::forward!(PrecomputedTypeExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PrecomputedTypeExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::PrecomputedTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, type_: *const Type) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::KIND, pos), type_ };
        this.base.base.vptr = rt::table!(PRECOMPUTED_TYPE_EXPRESSION_VTABLE);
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

rt::forward!(PrecomputedTypeExpression as NewWithPosAndCall<*const Type>: new(pos: SourcePosition, type_: *const Type) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpression {
    pub base: TypeExpression,
    pub a: *mut TypeExpression,
    pub b: *mut TypeExpression,
}

impl UnionTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UnionTypeExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeExpression::destroy(this as *mut TypeExpression); }
}

rt::forward!(UnionTypeExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UnionTypeExpression {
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
        this.base.base.vptr = rt::table!(UNION_TYPE_EXPRESSION_VTABLE);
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

rt::forward!(UnionTypeExpression as NewWithPosAndLeft<TypeExpression, TypeExpression>: new(pos: SourcePosition, a: *mut TypeExpression, b: *mut TypeExpression) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
}

impl ExpressionStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExpressionStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(ExpressionStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExpressionStatement {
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
        this.base.base.vptr = rt::table!(EXPRESSION_STATEMENT_VTABLE);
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

rt::forward!(ExpressionStatement as NewWithPosAndCall<*mut Expression>: new(pos: SourcePosition, expression: *mut Expression) -> Self = Self::new);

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IfStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(IfStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IfStatement {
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
        this.base.base.vptr = rt::table!(IF_STATEMENT_VTABLE);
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

rt::forward!(IfStatement as NewWithPosAndIsConstexpr<Expression, *mut Statement, Statement>: new(pos: SourcePosition, is_constexpr: bool, condition: *mut Expression, if_true: *mut Statement, if_false: optional<*mut Statement>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub condition: *mut Expression,
    pub body: *mut Statement,
}

impl WhileStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const WhileStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(WhileStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl WhileStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::WhileStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, condition: *mut Expression, body: *mut Statement) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), condition, body };
        this.base.base.vptr = rt::table!(WHILE_STATEMENT_VTABLE);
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

rt::forward!(WhileStatement as NewWithPosAndLeft<Expression, Statement>: new(pos: SourcePosition, condition: *mut Expression, body: *mut Statement) -> Self = Self::new);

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
    pub cases: vector<TypeswitchCase, allocator<TypeswitchCase>>,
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ReturnStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(ReturnStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ReturnStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ReturnStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: optional<*mut Expression>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), value };
        this.base.base.vptr = rt::table!(RETURN_STATEMENT_VTABLE);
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

rt::forward!(ReturnStatement as NewWithPosAndCall<optional<*mut Expression>>: new(pos: SourcePosition, value: optional<*mut Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatement {
    pub base: Statement,
    pub kind: DebugStatementKind,
}

impl DebugStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DebugStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(DebugStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        this.base.base.vptr = rt::table!(DEBUG_STATEMENT_VTABLE);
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

rt::forward!(DebugStatement as NewWithPosAndCall<DebugStatementKind>: new(pos: SourcePosition, kind: DebugStatementKind) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatement {
    pub base: Statement,
    pub kind: AssertKind,
    pub expression: *mut Expression,
    pub source: string,
}

impl AssertStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AssertStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ASSERT_STATEMENT_VTABLE);
        string::destroy(&raw mut (*this).source);
        Statement::destroy(this as *mut Statement);
    }
}

rt::forward!(AssertStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub unsafe fn new(pos: SourcePosition, kind: AssertKind, expression: *mut Expression, source: *mut string) -> Self {
        let mut this =
            Self { base: Statement::new(Self::KIND, pos), kind, expression, source: string::new_move(source) };
        this.base.base.vptr = rt::table!(ASSERT_STATEMENT_VTABLE);
        this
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

rt::forward!(AssertStatement as NewWithPosAndKind<AssertKind, Expression>: new(pos: SourcePosition, kind: AssertKind, expression: *mut Expression, source: *mut string) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatement {
    pub base: Statement,
    pub call: *mut CallExpression,
}

impl TailCallStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TailCallStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(TailCallStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TailCallStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TailCallStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, call: *mut CallExpression) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), call };
        this.base.base.vptr = rt::table!(TAIL_CALL_STATEMENT_VTABLE);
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

rt::forward!(TailCallStatement as NewWithPosAndCall<*mut CallExpression>: new(pos: SourcePosition, call: *mut CallExpression) -> Self = Self::new);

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const VarDeclarationStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(VarDeclarationStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl VarDeclarationStatement {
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
        this.base.base.vptr = rt::table!(VAR_DECLARATION_STATEMENT_VTABLE);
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

rt::forward!(VarDeclarationStatement as NewWithPosAndIsConstexpr<Identifier, optional<*mut TypeExpression>, Expression>: new(pos: SourcePosition, const_qualified: bool, name: *mut Identifier, type_: optional<*mut TypeExpression>, initializer: optional<*mut Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
}

impl BreakStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BreakStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(BreakStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BreakStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::BreakStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.base.base.vptr = rt::table!(BREAK_STATEMENT_VTABLE);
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

rt::forward!(BreakStatement as NewWithPos: new(pos: SourcePosition) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
}

impl ContinueStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ContinueStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(ContinueStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ContinueStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ContinueStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.base.base.vptr = rt::table!(CONTINUE_STATEMENT_VTABLE);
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

rt::forward!(ContinueStatement as NewWithPos: new(pos: SourcePosition) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatement {
    pub base: Statement,
    pub label: *mut Identifier,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
}

impl GotoStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GotoStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(GOTO_STATEMENT_VTABLE);
        vector::<*mut Expression, allocator<*mut Expression>>::destroy_3(&raw mut (*this).arguments);
        Statement::destroy(this as *mut Statement);
    }
}

rt::forward!(GotoStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl GotoStatement {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GotoStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        label: *mut Identifier,
        arguments: *const vector<*mut Expression, allocator<*mut Expression>>,
    ) -> Self {
        let mut this = Self {
            base: Statement::new(Self::KIND, pos),
            label,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_copy_2(arguments),
        };
        this.base.base.vptr = rt::table!(GOTO_STATEMENT_VTABLE);
        this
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ForLoopStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Statement::destroy(this as *mut Statement); }
}

rt::forward!(ForLoopStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ForLoopStatement {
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

        (*this).base.base.vptr = rt::table!(FOR_LOOP_STATEMENT_VTABLE);
        (*this).var_declaration = optional::<*mut VarDeclarationStatement>::new_2();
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TryHandlerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRY_HANDLER_VTABLE);
        ParameterList::destroy(&raw mut (*this).parameters);
        AstNode::destroy(this as *mut AstNode);
    }
}

rt::forward!(TryHandler as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        (*this).base.vptr = rt::table!(TRY_HANDLER_VTABLE);
        (*this).handler_kind = handler_kind;
        (*this).label = label;
        (*this).parameters = ParameterList::new_copy(parameters);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StatementExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(StatementExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StatementExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::StatementExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, statement: *mut Statement) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), statement };
        this.base.base.vptr = rt::table!(STATEMENT_EXPRESSION_VTABLE);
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

rt::forward!(StatementExpression as NewWithPosAndCall<*mut Statement>: new(pos: SourcePosition, statement: *mut Statement) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpression {
    pub base: Expression,
    pub try_expression: *mut Expression,
    pub label_block: *mut TryHandler,
}

impl TryLabelExpression {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TryLabelExpressionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Expression::destroy(this as *mut Expression); }
}

rt::forward!(TryLabelExpression as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TryLabelExpression {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TryLabelExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, try_expression: *mut Expression, label_block: *mut TryHandler) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), try_expression, label_block };
        this.base.base.vptr = rt::table!(TRY_LABEL_EXPRESSION_VTABLE);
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

rt::forward!(TryLabelExpression as NewWithPosAndLeft<Expression, TryHandler>: new(pos: SourcePosition, try_expression: *mut Expression, label_block: *mut TryHandler) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub deferred: bool,
    pub statements: vector<*mut Statement, allocator<*mut Statement>>,
}

impl BlockStatement {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BlockStatementVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(BLOCK_STATEMENT_VTABLE);
        vector::<*mut Statement, allocator<*mut Statement>>::destroy_3(&raw mut (*this).statements);
        Statement::destroy(this as *mut Statement);
    }
}

rt::forward!(BlockStatement as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BlockStatement {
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
    pub unsafe fn new(
        pos: SourcePosition,
        deferred: bool,
        statements: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) -> Self {
        let mut this = Self {
            base: Statement::new(Self::KIND, pos),
            deferred,
            statements: vector::<*mut Statement, allocator<*mut Statement>>::new_move(statements),
        };
        this.base.base.vptr = rt::table!(BLOCK_STATEMENT_VTABLE);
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

rt::forward!(BlockStatement as NewWithPosAndName<bool, *mut Statement>: new(pos: SourcePosition, deferred: bool, statements: *mut vector<*mut Statement, allocator<*mut Statement>>) -> Self = Self::new);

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
        this.base.base.vptr = rt::table!(TYPE_DECLARATION_VTABLE);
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
    pub flags: AbstractTypeFlags,
    pub extends: optional<*mut TypeExpression>,
    pub generates: OptionalStringBasicString,
}

impl AbstractTypeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AbstractTypeDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(ABSTRACT_TYPE_DECLARATION_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).generates);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }
}

rt::forward!(AbstractTypeDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AbstractTypeDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::AbstractTypeDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        name: *mut Identifier,
        flags: AbstractTypeFlags,
        extends: optional<*mut TypeExpression>,
        generates: *mut OptionalStringBasicString,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = rt::table!(ABSTRACT_TYPE_DECLARATION_VTABLE);
        (*this).flags = flags;
        (*this).extends = extends;
        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).generates, generates);

        let _cmp: bool = cmp_eq_impl_bool(
            is_constexpr_name(string::to_string_view(&raw const (*name).value)),
            !bitand_4::<AbstractTypeFlag, i32>(flags, AbstractTypeFlag::Constexpr).not(),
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TypeAliasDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TypeDeclaration::destroy(this as *mut TypeDeclaration); }
}

rt::forward!(TypeAliasDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TypeAliasDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::TypeAliasDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression) -> Self {
        let mut this = Self { base: TypeDeclaration::new(Self::KIND, pos, name), type_ };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(TYPE_ALIAS_DECLARATION_VTABLE);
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

rt::forward!(TypeAliasDeclaration as NewWithPosAndLeft<Identifier, TypeExpression>: new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression) -> Self = Self::new);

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
    pub parameters: vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
}

impl ImplicitParameters {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            kind: (*other).kind,
            parameters: vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(
                &raw mut (*other).parameters,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::destroy_3(&raw mut (*this).parameters);
    }
}

rt::forward!(ImplicitParameters as NewWithZone<*mut ImplicitParameters, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ImplicitParameters as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub condition: string,
    pub type_: ConditionalAnnotationType,
}

impl ConditionalAnnotation {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { condition: string::new_copy(&raw const (*other).condition), type_: (*other).type_ }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { condition: string::new_move(&raw mut (*other).condition), type_: (*other).type_ }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        string::assign_str_str_2(&raw mut (*this).condition, &raw const (*other).condition);
        (*this).type_ = (*other).type_;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).condition); }
}

rt::forward!(ConditionalAnnotation as NewWithZone<*const ConditionalAnnotation, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ConditionalAnnotation as NewWithZone<*mut ConditionalAnnotation, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ConditionalAnnotation as AssignMove<*const ConditionalAnnotation, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(ConditionalAnnotation as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalAnnotation) { ConditionalAnnotation::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationParameter {
    pub string_value: string,
    pub int_value: i32,
    pub is_int: bool,
}

impl AnnotationParameter {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            string_value: string::new_copy(&raw const (*other).string_value),
            int_value: (*other).int_value,
            is_int: (*other).is_int,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            string_value: string::new_move(&raw mut (*other).string_value),
            int_value: (*other).int_value,
            is_int: (*other).is_int,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).string_value); }
}

rt::forward!(AnnotationParameter as NewWithZone<*const AnnotationParameter, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(AnnotationParameter as NewWithZone<*mut AnnotationParameter, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(AnnotationParameter as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationParameter) { AnnotationParameter::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Annotation {
    pub name: *mut Identifier,
    pub param: OptionalAnnotationParameter,
}

impl Annotation {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).name = (*other).name;
        OptionalAnnotationParameter::construct_move_optional_move(&raw mut (*this).param, &raw mut (*other).param);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalAnnotationParameter::destroy(&raw mut (*this).param); }
}

rt::forward!(Annotation as ConstructMove<*mut Annotation, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(Annotation as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub conditions: vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub synchronization: FieldSynchronization,
}

impl ClassFieldExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            name_and_type: (*other).name_and_type,
            index: (*other).index,
            conditions: vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new_copy_3(
                &raw const (*other).conditions,
            ),
            custom_weak_marking: (*other).custom_weak_marking,
            const_qualified: (*other).const_qualified,
            synchronization: (*other).synchronization,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name_and_type: (*other).name_and_type,
            index: (*other).index,
            conditions: vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new_move(
                &raw mut (*other).conditions,
            ),
            custom_weak_marking: (*other).custom_weak_marking,
            const_qualified: (*other).const_qualified,
            synchronization: (*other).synchronization,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).name_and_type = (*other).name_and_type;
        (*this).index = (*other).index;
        vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::assign_x_vector_3(
            &raw mut (*this).conditions,
            &raw const (*other).conditions,
        );
        (*this).custom_weak_marking = (*other).custom_weak_marking;
        (*this).const_qualified = (*other).const_qualified;
        (*this).synchronization = (*other).synchronization;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::destroy_4(&raw mut (*this).conditions);
    }
}

rt::forward!(ClassFieldExpression as NewWithZone<*const ClassFieldExpression, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ClassFieldExpression as NewWithZone<*mut ClassFieldExpression, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ClassFieldExpression as AssignMove<*const ClassFieldExpression, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(ClassFieldExpression as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldExpression) { ClassFieldExpression::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelAndTypes {
    pub name: *mut Identifier,
    pub types: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
}

impl LabelAndTypes {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: (*other).name,
            types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut (*other).types),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).types);
    }
}

rt::forward!(LabelAndTypes as NewWithZone<*mut LabelAndTypes, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(LabelAndTypes as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub labels: LabelAndTypesVector,
}

impl CallableDeclaration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALLABLE_DECLARATION_VTABLE);
        LabelAndTypesVector::destroy_4(&raw mut (*this).labels);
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
        labels: *mut LabelAndTypesVector,
    ) {
        *(this as *mut Declaration) = Declaration::new(kind, pos);

        (*this).base.base.vptr = rt::table!(CALLABLE_DECLARATION_VTABLE);
        (*this).transitioning = transitioning;
        (*this).name = name;
        (*this).parameters = ParameterList::new_move(parameters);

        (*this).return_type = return_type;
        (*this).labels = LabelAndTypesVector::new_move(labels);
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
        *(this as *mut *const rt::Table) = rt::table!(MACRO_DECLARATION_VTABLE);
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
        labels: *mut LabelAndTypesVector,
    ) {
        CallableDeclaration::construct(
            this as *mut CallableDeclaration,
            kind,
            pos,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new_move(labels)).0,
        );

        *(this as *mut *const rt::Table) = rt::table!(MACRO_DECLARATION_VTABLE);
        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).op, op);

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
    pub external_assembler_name: string,
}

impl ExternalMacroDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternalMacroDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(EXTERNAL_MACRO_DECLARATION_VTABLE);
        string::destroy(&raw mut (*this).external_assembler_name);
        MacroDeclaration::destroy(this as *mut MacroDeclaration);
    }
}

rt::forward!(ExternalMacroDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternalMacroDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalMacroDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        external_assembler_name: *mut string,
        name: *mut Identifier,
        op: *mut OptionalStringBasicString,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::construct(
                this as *mut MacroDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_move_optional_move(t.p(), op);
                    t.live()
                },
                {
                    *t_2.p() = ParameterList::new_move(parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new_move(labels);
                    t_3.live()
                },
            );
        }

        *(this as *mut *const rt::Table) = rt::table!(EXTERNAL_MACRO_DECLARATION_VTABLE);
        (*this).external_assembler_name = string::new_move(external_assembler_name);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const IntrinsicDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallableDeclaration::destroy(this as *mut CallableDeclaration); }
}

rt::forward!(IntrinsicDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl IntrinsicDeclaration {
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
        CallableDeclaration::construct(
            this as *mut CallableDeclaration,
            Self::KIND,
            pos,
            false,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new()).0,
        );

        *(this as *mut *const rt::Table) = rt::table!(INTRINSIC_DECLARATION_VTABLE);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TorqueMacroDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MacroDeclaration::destroy(this as *mut MacroDeclaration); }
}

rt::forward!(TorqueMacroDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TorqueMacroDeclaration {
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
        labels: *mut LabelAndTypesVector,
        export_to_csa: bool,
        supports_tsa: bool,
        body: optional<*mut Statement>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::construct(
                this as *mut MacroDeclaration,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_move_optional_move(t.p(), op);
                    t.live()
                },
                {
                    *t_2.p() = ParameterList::new_move(parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new_move(labels);
                    t_3.live()
                },
            );
        }
        *(this as *mut *const rt::Table) = rt::table!(TORQUE_MACRO_DECLARATION_VTABLE);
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
        CallableDeclaration::construct(
            this as *mut CallableDeclaration,
            kind,
            pos,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new()).0,
        );

        *(this as *mut *const rt::Table) = rt::table!(BUILTIN_DECLARATION_VTABLE);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalBuiltinDeclarationVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BuiltinDeclaration::destroy(this as *mut BuiltinDeclaration); }
}

rt::forward!(ExternalBuiltinDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternalBuiltinDeclaration {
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
        BuiltinDeclaration::construct(
            this as *mut BuiltinDeclaration,
            Self::KIND,
            pos,
            javascript_linkage,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
        );
        *(this as *mut *const rt::Table) = rt::table!(EXTERNAL_BUILTIN_DECLARATION_VTABLE);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TorqueBuiltinDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(TORQUE_BUILTIN_DECLARATION_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).use_counter_name);
        BuiltinDeclaration::destroy(this as *mut BuiltinDeclaration);
    }
}

rt::forward!(TorqueBuiltinDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TorqueBuiltinDeclaration {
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
        BuiltinDeclaration::construct(
            this as *mut BuiltinDeclaration,
            Self::KIND,
            pos,
            javascript_linkage,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
        );

        *(this as *mut *const rt::Table) = rt::table!(TORQUE_BUILTIN_DECLARATION_VTABLE);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExternalRuntimeDeclarationVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallableDeclaration::destroy(this as *mut CallableDeclaration); }
}

rt::forward!(ExternalRuntimeDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternalRuntimeDeclaration {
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
        CallableDeclaration::construct(
            this as *mut CallableDeclaration,
            Self::KIND,
            pos,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_copy(parameters)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new()).0,
        );
        *(this as *mut *const rt::Table) = rt::table!(EXTERNAL_RUNTIME_DECLARATION_VTABLE);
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConstDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Declaration::destroy(this as *mut Declaration); }
}

rt::forward!(ConstDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ConstDeclaration {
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
        this.base.base.vptr = rt::table!(CONST_DECLARATION_VTABLE);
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

rt::forward!(ConstDeclaration as NewWithPosAndCondition<Identifier, *mut TypeExpression, *mut Expression>: new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression, expression: *mut Expression) -> Self = Self::new);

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
    pub generic_parameters: GenericParameters,
    pub declaration: *mut CallableDeclaration,
}

impl GenericCallableDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const GenericCallableDeclarationVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(GENERIC_CALLABLE_DECLARATION_VTABLE);
        GenericParameters::destroy_3(&raw mut (*this).generic_parameters);
        Declaration::destroy(this as *mut Declaration);
    }
}

rt::forward!(GenericCallableDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl GenericCallableDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GenericCallableDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut GenericParameters,
        declaration: *mut CallableDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: GenericParameters::new_move(generic_parameters),
            declaration,
        };
        this.base.base.vptr = rt::table!(GENERIC_CALLABLE_DECLARATION_VTABLE);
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

rt::forward!(GenericCallableDeclaration as NewWithPosAndIncludePath<GenericParameters, *mut CallableDeclaration>: new(pos: SourcePosition, generic_parameters: *mut GenericParameters, declaration: *mut CallableDeclaration) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclaration {
    pub base: Declaration,
    pub generic_parameters: GenericParameters,
    pub declaration: *mut TypeDeclaration,
}

impl GenericTypeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const GenericTypeDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(GENERIC_TYPE_DECLARATION_VTABLE);
        GenericParameters::destroy_3(&raw mut (*this).generic_parameters);
        Declaration::destroy(this as *mut Declaration);
    }
}

rt::forward!(GenericTypeDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl GenericTypeDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::GenericTypeDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: *mut GenericParameters,
        declaration: *mut TypeDeclaration,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: GenericParameters::new_move(generic_parameters),
            declaration,
        };
        this.base.base.vptr = rt::table!(GENERIC_TYPE_DECLARATION_VTABLE);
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

rt::forward!(GenericTypeDeclaration as NewWithPosAndIncludePath<GenericParameters, *mut TypeDeclaration>: new(pos: SourcePosition, generic_parameters: *mut GenericParameters, declaration: *mut TypeDeclaration) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclaration {
    pub base: CallableDeclaration,
    pub generic_parameters: vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    pub body: *mut Statement,
}

impl SpecializationDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SpecializationDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(SPECIALIZATION_DECLARATION_VTABLE);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).generic_parameters);
        CallableDeclaration::destroy(this as *mut CallableDeclaration);
    }
}

rt::forward!(SpecializationDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SpecializationDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::SpecializationDeclaration;

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        pos: SourcePosition,
        transitioning: bool,
        name: *mut Identifier,
        generic_parameters: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        parameters: *mut ParameterList,
        return_type: *mut TypeExpression,
        labels: *mut LabelAndTypesVector,
        body: *mut Statement,
    ) {
        CallableDeclaration::construct(
            this as *mut CallableDeclaration,
            Self::KIND,
            pos,
            transitioning,
            name,
            &mut rt::scoped(ParameterList::new_move(parameters)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new_move(labels)).0,
        );

        *(this as *mut *const rt::Table) = rt::table!(SPECIALIZATION_DECLARATION_VTABLE);
        (*this).generic_parameters =
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(generic_parameters);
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
    pub literal: string,
}

impl ExternConstDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExternConstDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(EXTERN_CONST_DECLARATION_VTABLE);
        string::destroy(&raw mut (*this).literal);
        Declaration::destroy(this as *mut Declaration);
    }
}

rt::forward!(ExternConstDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExternConstDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::ExternConstDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: *mut Identifier,
        type_: *mut TypeExpression,
        literal: *mut string,
    ) -> Self {
        let mut this =
            Self { base: Declaration::new(Self::KIND, pos), name, type_, literal: string::new_move(literal) };
        this.base.base.vptr = rt::table!(EXTERN_CONST_DECLARATION_VTABLE);
        this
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

rt::forward!(ExternConstDeclaration as NewWithPosAndKind<*mut Identifier, TypeExpression>: new(pos: SourcePosition, name: *mut Identifier, type_: *mut TypeExpression, literal: *mut string) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclaration {
    pub base: TypeDeclaration,
    pub flags: StructFlags,
    pub methods: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub fields: vector<StructFieldExpression, allocator<StructFieldExpression>>,
}

impl StructDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StructDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(STRUCT_DECLARATION_VTABLE);
        vector::<StructFieldExpression, allocator<StructFieldExpression>>::destroy_3(&raw mut (*this).fields);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).methods);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }
}

rt::forward!(StructDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StructDeclaration {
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
        flags: StructFlags,
        name: *mut Identifier,
        methods: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
        fields: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>,
    ) -> Self {
        let mut this = Self {
            base: TypeDeclaration::new(Self::KIND, pos, name),
            flags,
            methods: vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(methods),
            fields: vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(fields),
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(STRUCT_DECLARATION_VTABLE);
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

rt::forward!(StructDeclaration as NewWithPosAndTarget<StructFlags, Identifier, Declaration, StructFieldExpression>: new(pos: SourcePosition, flags: StructFlags, name: *mut Identifier, methods: *mut vector<*mut Declaration, allocator<*mut Declaration>>, fields: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclaration {
    pub base: TypeDeclaration,
    pub parent: *mut TypeExpression,
    pub fields: vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
    /// C++ scope (class or nested struct) where the hand-written
    /// `base::BitField<...>` typedefs live, harvested from `@cppScope('...')`.
    /// Empty means no C++ counterpart; Torque emits no drift asserts.
    pub cpp_scope: OptionalStringBasicString,
}

impl BitFieldStructDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BitFieldStructDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(BIT_FIELD_STRUCT_DECLARATION_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).cpp_scope);
        vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::destroy_3(&raw mut (*this).fields);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }
}

rt::forward!(BitFieldStructDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BitFieldStructDeclaration {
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
        fields: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
        cpp_scope: *mut OptionalStringBasicString,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = rt::table!(BIT_FIELD_STRUCT_DECLARATION_VTABLE);
        (*this).parent = parent;
        (*this).fields = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(fields);

        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).cpp_scope, cpp_scope);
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
    pub methods: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub fields: vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
}

impl ClassBody {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ClassBodyVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CLASS_BODY_VTABLE);
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::destroy_4(&raw mut (*this).fields);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).methods);
        AstNode::destroy(this as *mut AstNode);
    }
}

rt::forward!(ClassBody as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ClassBody {
    pub const KIND: AstNodeKind = AstNodeKind::ClassBody;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        methods: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
        fields: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    ) -> Self {
        let mut this = Self {
            base: AstNode::new(Self::KIND, pos),
            methods: vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(methods),
            fields: vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(fields),
        };
        this.base.vptr = rt::table!(CLASS_BODY_VTABLE);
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

rt::forward!(ClassBody as NewWithPosAndNameString<vector<*mut Declaration, allocator<*mut Declaration>>, ClassFieldExpression>: new(pos: SourcePosition, methods: *mut vector<*mut Declaration, allocator<*mut Declaration>>, fields: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base: TypeDeclaration,
    pub flags: ClassFlags,
    pub super_: *mut TypeExpression,
    pub generates: OptionalStringBasicString,
    pub methods: vector<*mut Declaration, allocator<*mut Declaration>>,
    pub fields: vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    pub instance_type_constraints: InstanceTypeConstraints,
}

impl ClassDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ClassDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(CLASS_DECLARATION_VTABLE);
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::destroy_4(&raw mut (*this).fields);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).methods);
        OptionalStringBasicString::destroy(&raw mut (*this).generates);
        TypeDeclaration::destroy(this as *mut TypeDeclaration);
    }
}

rt::forward!(ClassDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ClassDeclaration {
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
        flags: ClassFlags,
        super_: *mut TypeExpression,
        generates: *mut OptionalStringBasicString,
        methods: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
        fields: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
        instance_type_constraints: InstanceTypeConstraints,
    ) {
        *(this as *mut TypeDeclaration) = TypeDeclaration::new(Self::KIND, pos, name);

        *(this as *mut *const rt::Table) = rt::table!(CLASS_DECLARATION_VTABLE);
        (*this).flags = flags;
        (*this).super_ = super_;
        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).generates, generates);

        (*this).methods = vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(methods);

        (*this).fields = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(fields);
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
    pub include_path: string,
    pub include_selector: IncludeSelector,
}

impl CppIncludeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CppIncludeDeclarationVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CPP_INCLUDE_DECLARATION_VTABLE);
        string::destroy(&raw mut (*this).include_path);
        Declaration::destroy(this as *mut Declaration);
    }
}

rt::forward!(CppIncludeDeclaration as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CppIncludeDeclaration {
    #[inline]
    pub unsafe fn cast(node: *mut AstNode) -> *mut Self { node as *mut Self }

    pub const KIND: AstNodeKind = AstNodeKind::CppIncludeDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, include_path: *mut string, include_selector: IncludeSelector) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            include_path: string::new_move(include_path),
            include_selector,
        };
        this.base.base.vptr = rt::table!(CPP_INCLUDE_DECLARATION_VTABLE);
        this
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

rt::forward!(CppIncludeDeclaration as NewWithPosAndIncludePath<string, IncludeSelector>: new(pos: SourcePosition, include_path: *mut string, include_selector: IncludeSelector) -> Self = Self::new);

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

pub trait AddNodeBreakStatement<T>: Sized {
    unsafe fn add_node(this: *mut Ast, node: unique_ptr<T, default_delete<T>>) -> *mut T;
}

pub trait AddNode<T>: Sized {
    unsafe fn add_node(this: *mut Ast, node: unique_ptr<T, default_delete<T>>) -> *mut T;
}

pub unsafe fn make_node<Args0: Copy, Args1: Copy, T: Copy, U: Copy, T_2: Copy, Args2: Copy, Args3: Copy>(
    args: Args0,
    args_2: Args1,
    args_3: T,
    args_4: U,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    *mut SourcePosition: MakeUniqueIdentifierExpression<Args0, Args1, T, U, T_2, Args2, Args3>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUniqueIdentifierExpression<Args0, Args1, T, U, T_2, Args2, Args3>>::make_unique(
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
    args_3: *mut string,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    T_2: NewWithPosAndKind<Args0, T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0_2::<Args0, T, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_ptr_2<T: Copy, Args1: Copy, Args2: Copy, T_2: Copy>(
    args: *mut T,
    args_2: *mut Args1,
    mut args_3: Args2,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    *mut SourcePosition: MakeUnique<T, Args1, Args2, T_2, *mut T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUnique<T, Args1, Args2, T_2, *mut T>>::make_unique(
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
    args: *mut vector<string, allocator<string>>,
    mut args_2: *mut Identifier,
    args_3: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
) -> *mut T
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    T: NewWithPosAndNamespaceQualification,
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

pub unsafe fn make_node_vector_2<Args0: Copy, T: Copy, T_2: Copy>(
    args: Args0,
    args_2: *mut vector<T, allocator<T>>,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    T_2: NewWithPosAndName<Args0, T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_vector::<Args0, T, T_2>(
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
    Ast: AddNodeBreakStatement<T>,
    T: NewWithPos,
{
    <Ast as AddNodeBreakStatement<T>>::add_node(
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
    T_2: NewWithPosAndCallee<T, U, V>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0_vector::<T, U, V, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_vector<Args0: Copy, T: Copy, T_2: Copy>(
    args: *mut Args0,
    args_2: *mut vector<T, allocator<T>>,
) -> *mut T_2
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    Args0: rt::Destroy + NewWithZone<*mut Args0, (), false, (), (), false>,
    vector<T, allocator<T>>: rt::Destroy,
    T_2: NewWithPosAndNameString<Args0, T>,
{
    Ast::add_node::<T_2>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_vector_2::<Args0, T, T_2>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_class_declaration(
    args: *mut Identifier,
    args_2: ClassFlags,
    args_3: *mut TypeExpression,
    args_4: *mut OptionalStringBasicString,
    args_5: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    args_6: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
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

pub unsafe fn make_node_ptr<T: Copy, Args1: Copy, Args2: Copy, T_2: Copy>(
    args: *mut T,
    args_2: Args1,
    args_3: Args2,
) -> *mut T_2
where
    Ast: AddNode<T_2>,
    T_2: NewWithPosAndCondition<T, Args1, Args2>,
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
    Args0: rt::Destroy + NewWithZone<*mut Args0, (), false, (), (), false>,
    T: NewWithPosAndIncludePath<Args0, Args1>,
{
    Ast::add_node::<T>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position_2::<Args0, Args1, T>(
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
    args_3: *mut string,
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
    args_2: *mut string,
    mut args_3: *mut Identifier,
    args_4: *mut OptionalStringBasicString,
    args_5: *mut ParameterList,
    mut args_6: *mut TypeExpression,
    args_7: *mut LabelAndTypesVector,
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
    args_2: *mut vector<*mut Expression, allocator<*mut Expression>>,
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

pub unsafe fn make_node_identifier_string(args: *mut string) -> *mut Identifier {
    Ast::add_node::<Identifier>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_string_move::<Identifier>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_identifier_expression_string(
    args: *mut vector<string, allocator<string>>,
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

pub unsafe fn make_node_return_statement_expression_optional(args: optional<*mut Expression>) -> *mut ReturnStatement {
    Ast::add_node_return_statement(
        ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_move_source_position::<optional<*mut Expression>, ReturnStatement>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_return_statement_expression(args: *mut Expression) -> *mut ReturnStatement {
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
    args_3: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    args_4: *mut ParameterList,
    mut args_5: *mut TypeExpression,
    args_6: *mut LabelAndTypesVector,
    mut args_7: *mut T,
) -> *mut SpecializationDeclaration
where
    *mut SourcePosition: MakeUniqueBool<T, *mut T>,
{
    Ast::add_node::<SpecializationDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUniqueBool<T, *mut T>>::make_unique(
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

pub unsafe fn make_node_string_literal_expression(args: *mut string) -> *mut StringLiteralExpression {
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
    args_6: *mut LabelAndTypesVector,
    mut args_7: bool,
    mut args_8: bool,
    mut args_9: Args8,
) -> *mut TorqueMacroDeclaration
where
    *mut SourcePosition: MakeUniqueBoolString<Args8>,
{
    Ast::add_node::<TorqueMacroDeclaration>(
        ContextualVariable::<CurrentAst, Ast>::get(),
        <*mut SourcePosition as MakeUniqueBoolString<Args8>>::make_unique(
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

pub trait MakeUniqueIdentifierExpression<_Args1, _Args2, T, U, _Tp, _Args3, _Args4>: Sized {
    unsafe fn make_unique(
        __args: *mut SourcePosition,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: T,
        __args_5: U,
    ) -> unique_ptr<_Tp, default_delete<_Tp>>;
}

pub trait MakeUnique<T, _Args2, _Args3, _Tp, _Args1>: Sized {
    unsafe fn make_unique(
        __args: *mut SourcePosition,
        __args_2: _Args1,
        __args_3: *mut _Args2,
        __args_4: *mut _Args3,
    ) -> unique_ptr<_Tp, default_delete<_Tp>>;
}

pub trait MakeUniqueBool<T, _Args7>: Sized {
    unsafe fn make_unique(
        __args: *mut SourcePosition,
        __args_2: bool,
        __args_3: *mut Identifier,
        __args_4: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        __args_5: *mut ParameterList,
        __args_6: *mut *mut TypeExpression,
        __args_7: *mut LabelAndTypesVector,
        __args_8: *mut _Args7,
    ) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>>;
}

pub trait MakeUniqueBoolString<_Args9>: Sized {
    unsafe fn make_unique(
        __args: *mut SourcePosition,
        __args_2: bool,
        __args_3: *mut Identifier,
        __args_4: *mut OptionalStringBasicString,
        __args_5: *mut ParameterList,
        __args_6: *mut *mut TypeExpression,
        __args_7: *mut LabelAndTypesVector,
        __args_8: *mut bool,
        __args_9: *mut bool,
        __args_10: *mut _Args9,
    ) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>;
}

#[inline]
pub unsafe fn make_field_access_expression(object: *mut Expression, field: *mut string) -> *mut FieldAccessExpression {
    make_node_field_access_expression(object, make_node_identifier_string(&mut rt::scoped(string::new_move(field)).0))
}

#[inline]
pub unsafe fn make_identifier_expression_vector(
    namespace_qualification: *mut vector<string, allocator<string>>,
    name: *mut string,
    args: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
) -> *mut IdentifierExpression {
    make_node_identifier::<IdentifierExpression>(
        &mut rt::scoped(vector::<string, allocator<string>>::new_move(namespace_qualification)).0,
        make_node_identifier_string(&mut rt::scoped(string::new_move(name)).0),
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(args)).0,
    )
}

#[inline]
pub unsafe fn make_identifier_expression(name: *mut string) -> *mut IdentifierExpression {
    make_identifier_expression_vector(
        &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
        &mut rt::scoped(string::new_move(name)).0,
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
    )
}

#[inline]
pub unsafe fn make_call_expression(
    callee: *mut IdentifierExpression,
    arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
    labels: *mut NameVector,
) -> *mut CallExpression {
    make_node_ptr_vector::<IdentifierExpression, Expression, Identifier, CallExpression>(
        callee,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments)).0,
        &mut rt::scoped(NameVector::new_move(labels)).0,
    )
}

#[inline]
pub unsafe fn make_call_expression_string(
    callee: *mut string,
    arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
    labels: *mut NameVector,
) -> *mut CallExpression {
    make_call_expression(
        make_identifier_expression(&mut rt::scoped(string::new_move(callee)).0),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments)).0,
        &mut rt::scoped(NameVector::new_move(labels)).0,
    )
}

#[inline]
pub unsafe fn make_const_declaration_statement(
    name: *mut string,
    initializer: *mut Expression,
) -> *mut VarDeclarationStatement {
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
        make_node_identifier_string(&mut rt::scoped(string::new_move(name)).0),
        optional::<*mut TypeExpression>::new_2(),
        initializer,
    )
}
