// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ast.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::map::MapSourceIdSet;
use crate::lib::memory::{
    NewWithPos, NewWithPosAndCall, NewWithPosAndCallee, NewWithPosAndCondition, NewWithPosAndIdentifier,
    NewWithPosAndIncludePath, NewWithPosAndIsConstexpr, NewWithPosAndKind, NewWithPosAndLeft, NewWithPosAndName,
    NewWithPosAndNameString, NewWithPosAndNamespaceQualification, NewWithPosAndTarget, allocator, default_delete,
    make_unique_with_args_0, make_unique_with_args_0_2, make_unique_with_args_0_identifier,
    make_unique_with_args_0_vector, make_unique_with_args_move_source_position, make_unique_with_args_ptr_move,
    make_unique_with_args_source_position, make_unique_with_args_source_position_2,
    make_unique_with_args_source_position_ptr, make_unique_with_args_source_position_ptr_2,
    make_unique_with_args_source_position_vector, make_unique_with_args_source_position_vector_2,
    make_unique_with_args_string_move, unique_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalAnnotationParameter, OptionalStringBasicString, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::string::{eq_str, string};
use crate::lib::tree::__tree_node_2;
use crate::lib::vector::{GenericParameters, LabelAndTypesVector, NameVector, VectorAstNode, vector};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags, StructFlags, bitand_4};
use crate::src::base::logging::check_eq;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::constants::{AbstractTypeFlag, FieldSynchronization, is_constexpr_name};
use crate::src::torque::copies::lib::memory::{
    make_unique_assignment_expression_identifier_expression, make_unique_block_statement,
    make_unique_class_declaration, make_unique_const_declaration, make_unique_extern_const_declaration,
    make_unique_external_builtin_declaration, make_unique_external_macro_declaration,
    make_unique_external_runtime_declaration, make_unique_identifier, make_unique_identifier_expression_identifier,
    make_unique_identifier_expression_string, make_unique_return_statement_expression,
    make_unique_return_statement_intrinsic_call_expression, make_unique_torque_builtin_declaration,
    make_unique_try_label_expression, make_unique_union_type_expression,
};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceId, SourcePosition};
use crate::src::torque::types::{ClassType, Type};
use crate::src::torque::utils::{MessageBuilder, error_with_arg};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode {
    pub vptr: Ptr<rt::Table>,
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
        Self { vptr: Ptr::new(rt::table!(AST_NODE_VTABLE)), kind, pos }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AstNodeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    unsafe fn destroy(this: *mut AstNode) { AstNode::destroy(&*this) }
}

pub static AST_NODE_VTABLE: rt::Const<(rt::VTable<AstNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: AstNodeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(Expression, base: AstNode);

impl Expression {
    #[inline]
    pub unsafe fn destroy(&self) { AstNode::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.vptr = Ptr::new(rt::table!(EXPRESSION_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Self>>) {
        ((*self.p().cast::<Ptr<ExpressionVtable>>()).visit_all_sub_expressions)(self.p().raw(), callback.raw())
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Self>>) {
        // TODO(szuend): Hoist this up to AstNode and make it a
        //               general Ast visitor.
    }
}

pub static EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque10ExpressionE", AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionVtable {
    pub destroy: unsafe fn(*mut Expression),
    pub delete: unsafe fn(*mut Expression),
    pub visit_all_sub_expressions: unsafe fn(*mut Expression, *mut function<*const __policy_storage, *mut Expression>),
}

impl rt::Destroy for Expression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Expression) { Expression::destroy(&*this) }
}

pub static EXPRESSION_VTABLE: rt::Const<(rt::VTable<ExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationExpression {
    pub base: Expression,
}

rt::derives!(LocationExpression, base: Expression);

impl LocationExpression {
    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: Expression::new(kind, pos) };
        this.vptr = Ptr::new(rt::table!(LOCATION_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if !AstNodeClassCheck::is_instance_of::<true, false>(node) {
            return Ptr::null();
        }
        node.cast()
    }
}

pub static LOCATION_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18LocationExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut LocationExpression) { LocationExpression::destroy(&*this) }
}

pub static LOCATION_EXPRESSION_VTABLE: rt::Const<(rt::VTable<LocationExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: LOCATION_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: LocationExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Expression).visit_all_sub_expressions(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpression {
    pub base: AstNode,
}

rt::derives!(TypeExpression, base: AstNode);

impl TypeExpression {
    #[inline]
    pub unsafe fn destroy(&self) { AstNode::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.vptr = Ptr::new(rt::table!(TYPE_EXPRESSION_VTABLE));
        this
    }
}

pub static TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14TypeExpressionE",
        AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeExpressionVtable {
    pub destroy: unsafe fn(*mut TypeExpression),
    pub delete: unsafe fn(*mut TypeExpression),
}

impl rt::Destroy for TypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeExpression) { TypeExpression::destroy(&*this) }
}

pub static TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<TypeExpressionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TypeExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
}

rt::derives!(Declaration, base: AstNode);

impl Declaration {
    #[inline]
    pub unsafe fn destroy(&self) { AstNode::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.vptr = Ptr::new(rt::table!(DECLARATION_VTABLE));
        this
    }
}

pub static DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11DeclarationE", AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationVtable {
    pub destroy: unsafe fn(*mut Declaration),
    pub delete: unsafe fn(*mut Declaration),
}

impl rt::Destroy for Declaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Declaration) { Declaration::destroy(&*this) }
}

pub static DECLARATION_VTABLE: rt::Const<(rt::VTable<DeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DeclarationVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: AstNode,
}

rt::derives!(Statement, base: AstNode);

impl Statement {
    #[inline]
    pub unsafe fn destroy(&self) { AstNode::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition) -> Self {
        let mut this = Self { base: AstNode::new(kind, pos) };
        this.vptr = Ptr::new(rt::table!(STATEMENT_VTABLE));
        this
    }
}

pub static STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(
    c"N2v88internal6torque9StatementE",
    AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementVtable {
    pub destroy: unsafe fn(*mut Statement),
    pub delete: unsafe fn(*mut Statement),
}

impl rt::Destroy for Statement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Statement) { Statement::destroy(&*this) }
}

pub static STATEMENT_VTABLE: rt::Const<(rt::VTable<StatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: StatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceDeclaration {
    pub base: Declaration,
    pub declarations: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub name: string,
}

rt::derives!(NamespaceDeclaration, base: Declaration);

impl NamespaceDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NamespaceDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NAMESPACE_DECLARATION_VTABLE));
        self.name.destroy();
        self.declarations.destroy_3();
        Declaration::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::NamespaceDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<string>,
        declarations: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            declarations: vector::new_move(declarations),
            name: string::new_copy(name),
        };
        this.vptr = Ptr::new(rt::table!(NAMESPACE_DECLARATION_VTABLE));
        this
    }
}

pub static NAMESPACE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20NamespaceDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: NAMESPACE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: NamespaceDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(NamespaceDeclaration as NewWithPosAndNameString<string, Ptr<Declaration>>: new(pos: SourcePosition, name: Ptr<string>, declarations: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) -> Self = Self::new);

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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            pos: other.pos,
            name: string::new_move(other.name.p()),
            constexpr_generates: string::new_move(other.constexpr_generates.p()),
            is_open: other.is_open,
            entries: vector::new_move(other.entries.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.entries.destroy_4();
        self.constexpr_generates.destroy();
        self.name.destroy();
    }
}

rt::forward!(EnumDescription as NewWithZone<Ptr<EnumDescription>, false, (), (), (), false>: new(other: Ptr<EnumDescription>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumDescriptionEntry {
    pub name: string,
    pub alias_entry: string,
}

impl EnumDescriptionEntry {
    #[inline]
    pub unsafe fn new(name: Ptr<string>, alias_entry: Ptr<string>) -> Self {
        Self { name: string::new_move(name), alias_entry: string::new_move(alias_entry) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: string::new_move(other.name.p()), alias_entry: string::new_move(other.alias_entry.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.alias_entry.destroy();
        self.name.destroy();
    }
}

impl EnumDescription {
    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<string>,
        constexpr_generates: Ptr<string>,
        is_open: bool,
        entries: Ptr<vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>>,
    ) -> Self {
        Self {
            pos,
            name: string::new_move(name),
            constexpr_generates: string::new_move(constexpr_generates),
            is_open,
            entries: vector::new_move(entries),
        }
    }
}

impl rt::Destroy for EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumDescription) { EnumDescription::destroy(&*this) }
}

rt::forward!(EnumDescriptionEntry as NewWithZone<Ptr<EnumDescriptionEntry>, false, (), (), (), false>: new(other: Ptr<EnumDescriptionEntry>) -> Self = Self::new_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ast {
    pub declarations: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub nodes: VectorAstNode,
    pub declared_imports: MapSourceIdSet,
    pub enum_descriptions: vector<EnumDescription, allocator<EnumDescription>>,
}

impl Ast {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().declarations = vector::new_move(other.declarations.p());
        self.m().nodes = VectorAstNode::new_move(other.nodes.p());
        self.declared_imports.construct_move(other.declared_imports.p());
        self.m().enum_descriptions = vector::new_move(other.enum_descriptions.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.enum_descriptions.destroy_4();
        self.declared_imports.destroy_2();
        self.nodes.destroy_4();
        self.declarations.destroy_3();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().declarations = vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::new();
        self.m().nodes = VectorAstNode::new();
        self.declared_imports.construct();
        self.m().enum_descriptions = vector::<EnumDescription, allocator<EnumDescription>>::new();
    }

    #[inline]
    pub unsafe fn declarations(&self) -> Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> {
        self.declarations.p()
    }

    #[inline]
    pub unsafe fn add_node<T: Copy>(&self, mut node: unique_ptr<T, default_delete<T>>) -> Ptr<T>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _node = rt::guard(node.p());
        let result: Ptr<T> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr(node.p())).0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_assume_type_impossible_expression(
        &self,
        mut node: unique_ptr<AssumeTypeImpossibleExpression, default_delete<AssumeTypeImpossibleExpression>>,
    ) -> Ptr<AssumeTypeImpossibleExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<AssumeTypeImpossibleExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_assume_type_impossible_expression(
                    node.p(),
                ),
            )
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_break_statement(
        &self,
        mut node: unique_ptr<BreakStatement, default_delete<BreakStatement>>,
    ) -> Ptr<BreakStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<BreakStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_break_statement(node.p()))
                .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_conditional_expression(
        &self,
        mut node: unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>,
    ) -> Ptr<ConditionalExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<ConditionalExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_conditional_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_const_declaration(
        &self,
        mut node: unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>,
    ) -> Ptr<ConstDeclaration> {
        let _node = rt::guard(node.p());
        let result: Ptr<ConstDeclaration> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_const_declaration(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_continue_statement(
        &self,
        mut node: unique_ptr<ContinueStatement, default_delete<ContinueStatement>>,
    ) -> Ptr<ContinueStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<ContinueStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_continue_statement(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_debug_statement(
        &self,
        mut node: unique_ptr<DebugStatement, default_delete<DebugStatement>>,
    ) -> Ptr<DebugStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<DebugStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_debug_statement(node.p()))
                .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_dereference_expression(
        &self,
        mut node: unique_ptr<DereferenceExpression, default_delete<DereferenceExpression>>,
    ) -> Ptr<DereferenceExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<DereferenceExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_dereference_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_element_access_expression(
        &self,
        mut node: unique_ptr<ElementAccessExpression, default_delete<ElementAccessExpression>>,
    ) -> Ptr<ElementAccessExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<ElementAccessExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_element_access_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_expression_statement(
        &self,
        mut node: unique_ptr<ExpressionStatement, default_delete<ExpressionStatement>>,
    ) -> Ptr<ExpressionStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<ExpressionStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_expression_statement(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_field_access_expression(
        &self,
        mut node: unique_ptr<FieldAccessExpression, default_delete<FieldAccessExpression>>,
    ) -> Ptr<FieldAccessExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<FieldAccessExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_field_access_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_floating_point_literal_expression(
        &self,
        mut node: unique_ptr<FloatingPointLiteralExpression, default_delete<FloatingPointLiteralExpression>>,
    ) -> Ptr<FloatingPointLiteralExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<FloatingPointLiteralExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_floating_point_literal_expression(
                    node.p(),
                ),
            )
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_increment_decrement_expression(
        &self,
        mut node: unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>,
    ) -> Ptr<IncrementDecrementExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<IncrementDecrementExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_increment_decrement_expression(
                    node.p(),
                ),
            )
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_integer_literal_expression(
        &self,
        mut node: unique_ptr<IntegerLiteralExpression, default_delete<IntegerLiteralExpression>>,
    ) -> Ptr<IntegerLiteralExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<IntegerLiteralExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_integer_literal_expression(node.p()),
            )
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_and_expression(
        &self,
        mut node: unique_ptr<LogicalAndExpression, default_delete<LogicalAndExpression>>,
    ) -> Ptr<LogicalAndExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<LogicalAndExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_logical_and_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_logical_or_expression(
        &self,
        mut node: unique_ptr<LogicalOrExpression, default_delete<LogicalOrExpression>>,
    ) -> Ptr<LogicalOrExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<LogicalOrExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_logical_or_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_precomputed_type_expression(
        &self,
        mut node: unique_ptr<PrecomputedTypeExpression, default_delete<PrecomputedTypeExpression>>,
    ) -> Ptr<PrecomputedTypeExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<PrecomputedTypeExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(
                unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_precomputed_type_expression(node.p()),
            )
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_return_statement(
        &self,
        mut node: unique_ptr<ReturnStatement, default_delete<ReturnStatement>>,
    ) -> Ptr<ReturnStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<ReturnStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_return_statement(node.p()))
                .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_spread_expression(
        &self,
        mut node: unique_ptr<SpreadExpression, default_delete<SpreadExpression>>,
    ) -> Ptr<SpreadExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<SpreadExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_spread_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_statement_expression(
        &self,
        mut node: unique_ptr<StatementExpression, default_delete<StatementExpression>>,
    ) -> Ptr<StatementExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<StatementExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_statement_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_string_literal_expression(
        &self,
        mut node: unique_ptr<StringLiteralExpression, default_delete<StringLiteralExpression>>,
    ) -> Ptr<StringLiteralExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<StringLiteralExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_string_literal_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_tail_call_statement(
        &self,
        mut node: unique_ptr<TailCallStatement, default_delete<TailCallStatement>>,
    ) -> Ptr<TailCallStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<TailCallStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_tail_call_statement(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_try_label_expression(
        &self,
        mut node: unique_ptr<TryLabelExpression, default_delete<TryLabelExpression>>,
    ) -> Ptr<TryLabelExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<TryLabelExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_try_label_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_type_alias_declaration(
        &self,
        mut node: unique_ptr<TypeAliasDeclaration, default_delete<TypeAliasDeclaration>>,
    ) -> Ptr<TypeAliasDeclaration> {
        let _node = rt::guard(node.p());
        let result: Ptr<TypeAliasDeclaration> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_type_alias_declaration(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_union_type_expression(
        &self,
        mut node: unique_ptr<UnionTypeExpression, default_delete<UnionTypeExpression>>,
    ) -> Ptr<UnionTypeExpression> {
        let _node = rt::guard(node.p());
        let result: Ptr<UnionTypeExpression> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_union_type_expression(
                node.p(),
            ))
            .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn add_node_while_statement(
        &self,
        mut node: unique_ptr<WhileStatement, default_delete<WhileStatement>>,
    ) -> Ptr<WhileStatement> {
        let _node = rt::guard(node.p());
        let result: Ptr<WhileStatement> = node.get();
        self.nodes.push_back_move_3(Ptr::to(
            &mut rt::scoped(unique_ptr::<AstNode, default_delete<AstNode>>::from_unique_ptr_while_statement(node.p()))
                .0,
        ));
        result
    }

    #[inline]
    pub unsafe fn declare_import_for_current_file(&self, import_id: SourceId) {
        self.declared_imports
            .index_copy_4(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get().source.p())
            .insert_copy_5::<__tree_node_2<SourceId>>(import_id.p());
    }

    #[inline]
    pub unsafe fn add_enum_description(&self, description: Ptr<EnumDescription>) {
        rt::scoped!(string, name = string::new_copy(description.name.p()));
        // DCHECK(!name.empty());
        // Suppress unused in release.
        // DCHECK_EQ(std::find_if(enum_descriptions.begin(), enum_descriptions.end(), f), enum_descriptions.end());
        self.enum_descriptions.push_back_move_5(description);
    }

    #[inline]
    pub unsafe fn enum_descriptions(&self) -> Ptr<vector<EnumDescription, allocator<EnumDescription>>> {
        self.enum_descriptions.p()
    }
}

impl rt::Destroy for Ast {
    #[inline(always)]
    unsafe fn destroy(this: *mut Ast) { Ast::destroy(&*this) }
}

rt::forward!(Ast as AddNodeBreakStatement<BreakStatement>: add_node(&self, node: unique_ptr<BreakStatement, default_delete<BreakStatement>>) -> Ptr<BreakStatement> = Self::add_node_break_statement);
rt::forward!(Ast as AddNode<ConditionalExpression>: add_node(&self, node: unique_ptr<ConditionalExpression, default_delete<ConditionalExpression>>) -> Ptr<ConditionalExpression> = Self::add_node_conditional_expression);
rt::forward!(Ast as AddNode<ConstDeclaration>: add_node(&self, node: unique_ptr<ConstDeclaration, default_delete<ConstDeclaration>>) -> Ptr<ConstDeclaration> = Self::add_node_const_declaration);
rt::forward!(Ast as AddNodeBreakStatement<ContinueStatement>: add_node(&self, node: unique_ptr<ContinueStatement, default_delete<ContinueStatement>>) -> Ptr<ContinueStatement> = Self::add_node_continue_statement);
rt::forward!(Ast as AddNode<IncrementDecrementExpression>: add_node(&self, node: unique_ptr<IncrementDecrementExpression, default_delete<IncrementDecrementExpression>>) -> Ptr<IncrementDecrementExpression> = Self::add_node_increment_decrement_expression);

pub static THIS_PARAMETER_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"this".as_ptr()));

/// A Identifier is a string with a SourcePosition attached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: AstNode,
    pub value: string,
}

rt::derives!(Identifier, base: AstNode);

impl Identifier {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IdentifierVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(IDENTIFIER_VTABLE));
        self.value.destroy();
        AstNode::destroy(self);
    }

    pub const KIND: AstNodeKind = AstNodeKind::Identifier;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, identifier: Ptr<string>) -> Self {
        let mut this = Self { base: AstNode::new(Self::KIND, pos), value: string::new_move(identifier) };
        this.vptr = Ptr::new(rt::table!(IDENTIFIER_VTABLE));
        this
    }
}

pub static IDENTIFIER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque10IdentifierE", AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierVtable {
    pub destroy: unsafe fn(*mut Identifier),
    pub delete: unsafe fn(*mut Identifier),
}

pub static IDENTIFIER_VTABLE: rt::Const<(rt::VTable<IdentifierVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IDENTIFIER_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: IdentifierVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(Identifier as NewWithPosAndIdentifier: new(pos: SourcePosition, identifier: Ptr<string>) -> Self = Self::new);

#[inline]
pub unsafe fn print_identifier(os: Ptr<ostream>, id: Ptr<Identifier>) -> Ptr<ostream> { print_string(os, id.value.p()) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IdentifierExpression {
    pub base: LocationExpression,
    pub namespace_qualification: vector<string, allocator<string>>,
    pub name: Ptr<Identifier>,
    pub generic_arguments: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
}

rt::derives!(IdentifierExpression, base: LocationExpression);

impl IdentifierExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IdentifierExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTIFIER_EXPRESSION_VTABLE));
        self.generic_arguments.destroy_3();
        self.namespace_qualification.destroy_4();
        LocationExpression::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IdentifierExpression;

    #[inline]
    pub unsafe fn with_namespace_qualification(
        pos: SourcePosition,
        namespace_qualification: Ptr<vector<string, allocator<string>>>,
        name: Ptr<Identifier>,
        args: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    ) -> Self {
        let mut this = Self {
            base: LocationExpression::new(Self::KIND, pos),
            namespace_qualification: vector::new_move(namespace_qualification),
            name,
            generic_arguments: vector::new_move(args),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IDENTIFIER_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<Identifier>,
        args: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    ) -> Self {
        Self::with_namespace_qualification(
            pos,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            name,
            Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
        )
    }

    #[inline]
    pub unsafe fn is_this(&self) -> bool { eq_str(self.name.value.p(), *THIS_PARAMETER_NAME.p()) }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static IDENTIFIER_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IdentifierExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut IdentifierExpression) { IdentifierExpression::destroy(&*this) }
}

pub static IDENTIFIER_EXPRESSION_VTABLE: rt::Const<(rt::VTable<IdentifierExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: IDENTIFIER_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: IdentifierExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(IdentifierExpression as NewWithPosAndNamespaceQualification: new(pos: SourcePosition, namespace_qualification: Ptr<vector<string, allocator<string>>>, name: Ptr<Identifier>, args: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>) -> Self = Self::with_namespace_qualification);
rt::forward!(IdentifierExpression as NewWithPosAndName<Ptr<Identifier>, Ptr<TypeExpression>>: new(pos: SourcePosition, name: Ptr<Identifier>, args: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicCallExpression {
    pub base: Expression,
    pub name: Ptr<Identifier>,
    pub generic_arguments: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(IntrinsicCallExpression, base: Expression);

impl IntrinsicCallExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IntrinsicCallExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INTRINSIC_CALL_EXPRESSION_VTABLE));
        self.arguments.destroy_3();
        self.generic_arguments.destroy_3();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IntrinsicCallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<Identifier>,
        generic_arguments: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
        arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            name,
            generic_arguments: vector::new_move(generic_arguments),
            arguments: vector::new_move(arguments),
        };
        this.vptr = Ptr::new(rt::table!(INTRINSIC_CALL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        for argument in rt::values(self.arguments.begin_mut().__i, self.arguments.end_mut().__i) {
            argument.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        }
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static INTRINSIC_CALL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23IntrinsicCallExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: INTRINSIC_CALL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: IntrinsicCallExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(IntrinsicCallExpression as NewWithPosAndCallee<Identifier, TypeExpression, Expression>: new(pos: SourcePosition, name: Ptr<Identifier>, generic_arguments: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallMethodExpression {
    pub base: Expression,
    pub target: Ptr<Expression>,
    pub method: Ptr<IdentifierExpression>,
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
    pub labels: NameVector,
}

rt::derives!(CallMethodExpression, base: Expression);

impl CallMethodExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallMethodExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_METHOD_EXPRESSION_VTABLE));
        self.labels.destroy_3();
        self.arguments.destroy_3();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::CallMethodExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        target: Ptr<Expression>,
        method: Ptr<IdentifierExpression>,
        arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        labels: Ptr<NameVector>,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            target,
            method,
            arguments: vector::new_move(arguments),
            labels: NameVector::new_move(labels),
        };
        this.vptr = Ptr::new(rt::table!(CALL_METHOD_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.target.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.method.visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        for argument in rt::values(self.arguments.begin_mut().__i, self.arguments.end_mut().__i) {
            argument.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        }
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static CALL_METHOD_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20CallMethodExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: CALL_METHOD_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallMethodExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(CallMethodExpression as NewWithPosAndTarget<Ptr<Expression>, IdentifierExpression, Expression, Ptr<Identifier>>: new(pos: SourcePosition, target: Ptr<Expression>, method: Ptr<IdentifierExpression>, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>, labels: Ptr<NameVector>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    pub callee: Ptr<IdentifierExpression>,
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
    pub labels: NameVector,
}

rt::derives!(CallExpression, base: Expression);

impl CallExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_EXPRESSION_VTABLE));
        self.labels.destroy_3();
        self.arguments.destroy_3();
        Expression::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::CallExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        callee: Ptr<IdentifierExpression>,
        arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        labels: Ptr<NameVector>,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            callee,
            arguments: vector::new_move(arguments),
            labels: NameVector::new_move(labels),
        };
        this.vptr = Ptr::new(rt::table!(CALL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.callee.visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        for argument in rt::values(self.arguments.begin_mut().__i, self.arguments.end_mut().__i) {
            argument.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        }
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static CALL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14CallExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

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
    type_info: CALL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: CallExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
    },
},));

rt::forward!(CallExpression as NewWithPosAndCallee<IdentifierExpression, Expression, Identifier>: new(pos: SourcePosition, callee: Ptr<IdentifierExpression>, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>, labels: Ptr<NameVector>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndExpression {
    pub name: Ptr<Identifier>,
    pub expression: Ptr<Expression>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructExpression {
    pub base: Expression,
    pub type_: Ptr<TypeExpression>,
    pub initializers: vector<NameAndExpression, allocator<NameAndExpression>>,
}

rt::derives!(StructExpression, base: Expression);

impl StructExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StructExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRUCT_EXPRESSION_VTABLE));
        self.initializers.destroy_3();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::StructExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: Ptr<TypeExpression>,
        initializers: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>,
    ) -> Self {
        let mut this =
            Self { base: Expression::new(Self::KIND, pos), type_, initializers: vector::new_move(initializers) };
        this.vptr = Ptr::new(rt::table!(STRUCT_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        for initializer in rt::each(self.initializers.begin_mut().__i, self.initializers.end_mut().__i) {
            initializer
                .expression
                .dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        }
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static STRUCT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16StructExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    type_info: STRUCT_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: StructExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
    },
},));

rt::forward!(StructExpression as NewWithPosAndName<Ptr<TypeExpression>, NameAndExpression>: new(pos: SourcePosition, type_: Ptr<TypeExpression>, initializers: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalOrExpression {
    pub base: Expression,
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(LogicalOrExpression, base: Expression);

impl LogicalOrExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LogicalOrExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalOrExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: Ptr<Expression>, right: Ptr<Expression>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.vptr = Ptr::new(rt::table!(LOGICAL_OR_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.left.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.right.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static LOGICAL_OR_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19LogicalOrExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: LOGICAL_OR_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: LogicalOrExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(LogicalOrExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, left: Ptr<Expression>, right: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalAndExpression {
    pub base: Expression,
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(LogicalAndExpression, base: Expression);

impl LogicalAndExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LogicalAndExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::LogicalAndExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, left: Ptr<Expression>, right: Ptr<Expression>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), left, right };
        this.vptr = Ptr::new(rt::table!(LOGICAL_AND_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.left.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.right.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static LOGICAL_AND_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20LogicalAndExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: LOGICAL_AND_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: LogicalAndExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(LogicalAndExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, left: Ptr<Expression>, right: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadExpression {
    pub base: Expression,
    pub spreadee: Ptr<Expression>,
}

rt::derives!(SpreadExpression, base: Expression);

impl SpreadExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SpreadExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::SpreadExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, spreadee: Ptr<Expression>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), spreadee };
        this.vptr = Ptr::new(rt::table!(SPREAD_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.spreadee.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static SPREAD_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16SpreadExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    type_info: SPREAD_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: SpreadExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
    },
},));

rt::forward!(SpreadExpression as NewWithPosAndCall<Ptr<Expression>>: new(pos: SourcePosition, spreadee: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub condition: Ptr<Expression>,
    pub if_true: Ptr<Expression>,
    pub if_false: Ptr<Expression>,
}

rt::derives!(ConditionalExpression, base: Expression);

impl ConditionalExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConditionalExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ConditionalExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        condition: Ptr<Expression>,
        if_true: Ptr<Expression>,
        if_false: Ptr<Expression>,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), condition, if_true, if_false };
        this.vptr = Ptr::new(rt::table!(CONDITIONAL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.condition.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.if_true.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.if_false.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static CONDITIONAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21ConditionalExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: CONDITIONAL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ConditionalExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(ConditionalExpression as NewWithPosAndCondition<Expression, Ptr<Expression>, Ptr<Expression>>: new(pos: SourcePosition, condition: Ptr<Expression>, if_true: Ptr<Expression>, if_false: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteralExpression {
    pub base: Expression,
    pub literal: string,
}

rt::derives!(StringLiteralExpression, base: Expression);

impl StringLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StringLiteralExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_LITERAL_EXPRESSION_VTABLE));
        self.literal.destroy();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::StringLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, literal: Ptr<string>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), literal: string::new_move(literal) };
        this.vptr = Ptr::new(rt::table!(STRING_LITERAL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static STRING_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23StringLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: STRING_LITERAL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: StringLiteralExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(StringLiteralExpression as NewWithPosAndIdentifier: new(pos: SourcePosition, literal: Ptr<string>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteralExpression {
    pub base: Expression,
    pub value: IntegerLiteral,
}

rt::derives!(IntegerLiteralExpression, base: Expression);

impl IntegerLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IntegerLiteralExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IntegerLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: IntegerLiteral) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), value };
        this.vptr = Ptr::new(rt::table!(INTEGER_LITERAL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static INTEGER_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24IntegerLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: INTEGER_LITERAL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: IntegerLiteralExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(IntegerLiteralExpression as NewWithPosAndCall<IntegerLiteral>: new(pos: SourcePosition, value: IntegerLiteral) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPointLiteralExpression {
    pub base: Expression,
    pub value: f64,
}

rt::derives!(FloatingPointLiteralExpression, base: Expression);

impl FloatingPointLiteralExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FloatingPointLiteralExpressionVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::FloatingPointLiteralExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: f64) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), value };
        this.vptr = Ptr::new(rt::table!(FLOATING_POINT_LITERAL_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static FLOATING_POINT_LITERAL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30FloatingPointLiteralExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: FLOATING_POINT_LITERAL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: FloatingPointLiteralExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(FloatingPointLiteralExpression as NewWithPosAndCall<f64>: new(pos: SourcePosition, value: f64) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessExpression {
    pub base: LocationExpression,
    pub array: Ptr<Expression>,
    pub index: Ptr<Expression>,
}

rt::derives!(ElementAccessExpression, base: LocationExpression);

impl ElementAccessExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ElementAccessExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { LocationExpression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ElementAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, array: Ptr<Expression>, index: Ptr<Expression>) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), array, index };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ELEMENT_ACCESS_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.array.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.index.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call(self.base.base.p());
    }
}

pub static ELEMENT_ACCESS_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23ElementAccessExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: ELEMENT_ACCESS_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ElementAccessExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(ElementAccessExpression as NewWithPosAndLeft<Expression, Expression>: new(pos: SourcePosition, array: Ptr<Expression>, index: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessExpression {
    pub base: LocationExpression,
    pub object: Ptr<Expression>,
    pub field: Ptr<Identifier>,
}

rt::derives!(FieldAccessExpression, base: LocationExpression);

impl FieldAccessExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FieldAccessExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { LocationExpression::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::FieldAccessExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, object: Ptr<Expression>, field: Ptr<Identifier>) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), object, field };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_ACCESS_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.object.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call(self.base.base.p());
    }
}

pub static FIELD_ACCESS_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21FieldAccessExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: FIELD_ACCESS_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: FieldAccessExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(FieldAccessExpression as NewWithPosAndLeft<Expression, Identifier>: new(pos: SourcePosition, object: Ptr<Expression>, field: Ptr<Identifier>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DereferenceExpression {
    pub base: LocationExpression,
    pub reference: Ptr<Expression>,
}

rt::derives!(DereferenceExpression, base: LocationExpression);

impl DereferenceExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DereferenceExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { LocationExpression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::DereferenceExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, reference: Ptr<Expression>) -> Self {
        let mut this = Self { base: LocationExpression::new(Self::KIND, pos), reference };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEREFERENCE_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.reference.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call(self.base.base.p());
    }
}

pub static DEREFERENCE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21DereferenceExpressionE",
        LOCATION_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: DEREFERENCE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: DereferenceExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(DereferenceExpression as NewWithPosAndCall<Ptr<Expression>>: new(pos: SourcePosition, reference: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub location: Ptr<Expression>,
    pub op: OptionalStringBasicString,
    pub value: Ptr<Expression>,
}

rt::derives!(AssignmentExpression, base: Expression);

impl AssignmentExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AssignmentExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASSIGNMENT_EXPRESSION_VTABLE));
        self.op.destroy();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::AssignmentExpression;

    #[inline]
    pub unsafe fn construct(&self, pos: SourcePosition, location: Ptr<Expression>, value: Ptr<Expression>) {
        self.construct_with_op(
            pos,
            location,
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_nullopt_t(NULLOPT)).0),
            value,
        );
    }

    #[inline]
    pub unsafe fn construct_with_op(
        &self,
        pos: SourcePosition,
        location: Ptr<Expression>,
        op: Ptr<OptionalStringBasicString>,
        value: Ptr<Expression>,
    ) {
        *self.p().cast::<Expression>().m() = Expression::new(Self::KIND, pos);

        self.m().vptr = Ptr::new(rt::table!(ASSIGNMENT_EXPRESSION_VTABLE));
        self.m().location = location;
        self.op.construct_move_optional_move(op);
        self.m().value = value;
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.location.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        self.value.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static ASSIGNMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20AssignmentExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
    unsafe fn destroy(this: *mut AssignmentExpression) { AssignmentExpression::destroy(&*this) }
}

pub static ASSIGNMENT_EXPRESSION_VTABLE: rt::Const<(rt::VTable<AssignmentExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ASSIGNMENT_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: AssignmentExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

impl IncrementDecrementOperator {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Increment as i32 || number > Self::Decrement as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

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
    pub location: Ptr<Expression>,
    pub op: IncrementDecrementOperator,
    pub postfix: bool,
}

rt::derives!(IncrementDecrementExpression, base: Expression);

impl IncrementDecrementExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<IncrementDecrementExpressionVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IncrementDecrementExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        location: Ptr<Expression>,
        op: IncrementDecrementOperator,
        postfix: bool,
    ) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), location, op, postfix };
        this.vptr = Ptr::new(rt::table!(INCREMENT_DECREMENT_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.location.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static INCREMENT_DECREMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque28IncrementDecrementExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: INCREMENT_DECREMENT_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: IncrementDecrementExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(IncrementDecrementExpression as NewWithPosAndCondition<Expression, IncrementDecrementOperator, bool>: new(pos: SourcePosition, location: Ptr<Expression>, op: IncrementDecrementOperator, postfix: bool) -> Self = Self::new);

/// This expression is only used in the desugaring of typeswitch, and it allows
/// to bake in the static information that certain types are impossible at a
/// certain position in the control flow.
/// The result type is the type of {expression} minus the provided type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssumeTypeImpossibleExpression {
    pub base: Expression,
    pub excluded_type: Ptr<TypeExpression>,
    pub expression: Ptr<Expression>,
}

rt::derives!(AssumeTypeImpossibleExpression, base: Expression);

impl AssumeTypeImpossibleExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<AssumeTypeImpossibleExpressionVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::AssumeTypeImpossibleExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, excluded_type: Ptr<TypeExpression>, expression: Ptr<Expression>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), excluded_type, expression };
        this.vptr = Ptr::new(rt::table!(ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        self.expression.dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque30AssumeTypeImpossibleExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: ASSUME_TYPE_IMPOSSIBLE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: AssumeTypeImpossibleExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
        },
    },));

rt::forward!(AssumeTypeImpossibleExpression as NewWithPosAndLeft<TypeExpression, Expression>: new(pos: SourcePosition, excluded_type: Ptr<TypeExpression>, expression: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub type_: Ptr<TypeExpression>,
    pub initializers: vector<NameAndExpression, allocator<NameAndExpression>>,
    pub clear_padding: bool,
}

rt::derives!(NewExpression, base: Expression);

impl NewExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NewExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(NEW_EXPRESSION_VTABLE));
        self.initializers.destroy_3();
        Expression::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::NewExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        type_: Ptr<TypeExpression>,
        initializers: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>,
        clear_padding: bool,
    ) -> Self {
        let mut this = Self {
            base: Expression::new(Self::KIND, pos),
            type_,
            initializers: vector::new_move(initializers),
            clear_padding,
        };
        this.vptr = Ptr::new(rt::table!(NEW_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_all_sub_expressions(&self, callback: Ptr<function<*const __policy_storage, *mut Expression>>) {
        for initializer in rt::each(self.initializers.begin_mut().__i, self.initializers.end_mut().__i) {
            initializer
                .expression
                .dyn_visit_all_sub_expressions(Ptr::to(&mut rt::scoped(function::new_copy(callback)).0));
        }
        callback.call::<Ptr<Expression>>(self.p().cast());
    }
}

pub static NEW_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque13NewExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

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
    type_info: NEW_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: NewExpressionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_all_sub_expressions: |p0, p1| unsafe { (*p0).visit_all_sub_expressions(Ptr::new(p1)) },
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
    pub types: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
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
            types: vector::new(),
            implicit_kind: ImplicitKind::NoImplicit,
            implicit_kind_pos: SourcePosition::invalid(),
            implicit_count: 0,
            has_varargs: false,
            arguments_variable: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            names: NameVector::new_move(other.names.p()),
            types: vector::new_move(other.types.p()),
            implicit_kind: other.implicit_kind,
            implicit_kind_pos: other.implicit_kind_pos,
            implicit_count: other.implicit_count,
            has_varargs: other.has_varargs,
            arguments_variable: string::new_move(other.arguments_variable.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            names: NameVector::new_copy_2(other.names.p()),
            types: vector::new_copy_2(other.types.p()),
            implicit_kind: other.implicit_kind,
            implicit_kind_pos: other.implicit_kind_pos,
            implicit_count: other.implicit_count,
            has_varargs: other.has_varargs,
            arguments_variable: string::new_copy(other.arguments_variable.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.arguments_variable.destroy();
        self.types.destroy_3();
        self.names.destroy_3();
    }
}

rt::forward!(ParameterList as NewWithZone<Ptr<ParameterList>, false, (), (), (), false>: new(other: Ptr<ParameterList>) -> Self = Self::new_move);

impl ParameterList {
    #[inline]
    pub unsafe fn empty(ret: Ptr<Self>) {
        *ret.m() = Self {
            names: NameVector::new(),
            types: vector::new(),
            implicit_kind: ImplicitKind::NoImplicit,
            implicit_kind_pos: SourcePosition::invalid(),
            implicit_count: 0,
            has_varargs: false,
            arguments_variable: string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)),
        };
    }
}

impl rt::Destroy for ParameterList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterList) { ParameterList::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpression {
    pub base: TypeExpression,
    pub namespace_qualification: vector<string, allocator<string>>,
    pub is_constexpr: bool,
    pub name: Ptr<Identifier>,
    pub generic_arguments: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
}

rt::derives!(BasicTypeExpression, base: TypeExpression);

impl BasicTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BasicTypeExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASIC_TYPE_EXPRESSION_VTABLE));
        self.generic_arguments.destroy_3();
        self.namespace_qualification.destroy_4();
        TypeExpression::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    pub const KIND: AstNodeKind = AstNodeKind::BasicTypeExpression;

    #[inline]
    pub unsafe fn with_namespace_qualification(
        pos: SourcePosition,
        namespace_qualification: Ptr<vector<string, allocator<string>>>,
        name: Ptr<Identifier>,
        generic_arguments: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    ) -> Self {
        let mut this = Self {
            base: TypeExpression::new(Self::KIND, pos),
            namespace_qualification: vector::new_move(namespace_qualification),
            is_constexpr: is_constexpr_name(name.value.to_basic_string_view()),
            name,
            generic_arguments: vector::new_move(generic_arguments),
        };
        this.vptr = Ptr::new(rt::table!(BASIC_TYPE_EXPRESSION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: Ptr<Identifier>) -> Self {
        Self::with_namespace_qualification(
            pos,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
            name,
            Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
        )
    }
}

pub static BASIC_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19BasicTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTypeExpressionVtable {
    pub destroy: unsafe fn(*mut BasicTypeExpression),
    pub delete: unsafe fn(*mut BasicTypeExpression),
}

impl rt::Destroy for BasicTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTypeExpression) { BasicTypeExpression::destroy(&*this) }
}

pub static BASIC_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<BasicTypeExpressionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BASIC_TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BasicTypeExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(BasicTypeExpression as NewWithPosAndNamespaceQualification: new(pos: SourcePosition, namespace_qualification: Ptr<vector<string, allocator<string>>>, name: Ptr<Identifier>, generic_arguments: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>) -> Self = Self::with_namespace_qualification);
rt::forward!(BasicTypeExpression as NewWithPosAndCall<Ptr<Identifier>>: new(pos: SourcePosition, name: Ptr<Identifier>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeExpression {
    pub base: TypeExpression,
    pub parameters: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    pub return_type: Ptr<TypeExpression>,
}

rt::derives!(FunctionTypeExpression, base: TypeExpression);

impl FunctionTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FunctionTypeExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_TYPE_EXPRESSION_VTABLE));
        self.parameters.destroy_3();
        TypeExpression::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    pub const KIND: AstNodeKind = AstNodeKind::FunctionTypeExpression;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        parameters: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
        return_type: Ptr<TypeExpression>,
    ) -> Self {
        let mut this =
            Self { base: TypeExpression::new(Self::KIND, pos), parameters: vector::new_move(parameters), return_type };
        this.vptr = Ptr::new(rt::table!(FUNCTION_TYPE_EXPRESSION_VTABLE));
        this
    }
}

pub static FUNCTION_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22FunctionTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: FUNCTION_TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: FunctionTypeExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(FunctionTypeExpression as NewWithPosAndIncludePath<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>, Ptr<TypeExpression>>: new(pos: SourcePosition, parameters: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>, return_type: Ptr<TypeExpression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrecomputedTypeExpression {
    pub base: TypeExpression,
    pub type_: Ptr<Type>,
}

rt::derives!(PrecomputedTypeExpression, base: TypeExpression);

impl PrecomputedTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PrecomputedTypeExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TypeExpression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::PrecomputedTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, type_: Ptr<Type>) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::KIND, pos), type_ };
        this.vptr = Ptr::new(rt::table!(PRECOMPUTED_TYPE_EXPRESSION_VTABLE));
        this
    }
}

pub static PRECOMPUTED_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25PrecomputedTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: PRECOMPUTED_TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: PrecomputedTypeExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(PrecomputedTypeExpression as NewWithPosAndCall<Ptr<Type>>: new(pos: SourcePosition, type_: Ptr<Type>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnionTypeExpression {
    pub base: TypeExpression,
    pub a: Ptr<TypeExpression>,
    pub b: Ptr<TypeExpression>,
}

rt::derives!(UnionTypeExpression, base: TypeExpression);

impl UnionTypeExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnionTypeExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TypeExpression::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    pub const KIND: AstNodeKind = AstNodeKind::UnionTypeExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, a: Ptr<TypeExpression>, b: Ptr<TypeExpression>) -> Self {
        let mut this = Self { base: TypeExpression::new(Self::KIND, pos), a, b };
        this.vptr = Ptr::new(rt::table!(UNION_TYPE_EXPRESSION_VTABLE));
        this
    }
}

pub static UNION_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19UnionTypeExpressionE",
        TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: UNION_TYPE_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: UnionTypeExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(UnionTypeExpression as NewWithPosAndLeft<TypeExpression, TypeExpression>: new(pos: SourcePosition, a: Ptr<TypeExpression>, b: Ptr<TypeExpression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: Ptr<Expression>,
}

rt::derives!(ExpressionStatement, base: Statement);

impl ExpressionStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExpressionStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ExpressionStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, expression: Ptr<Expression>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), expression };
        this.vptr = Ptr::new(rt::table!(EXPRESSION_STATEMENT_VTABLE));
        this
    }
}

pub static EXPRESSION_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19ExpressionStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: EXPRESSION_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ExpressionStatementVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(ExpressionStatement as NewWithPosAndCall<Ptr<Expression>>: new(pos: SourcePosition, expression: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub condition: Ptr<Expression>,
    pub is_constexpr: bool,
    pub if_true: Ptr<Statement>,
    pub if_false: optional_2<Ptr<Statement>>,
}

rt::derives!(IfStatement, base: Statement);

impl IfStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IfStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IfStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        is_constexpr: bool,
        condition: Ptr<Expression>,
        if_true: Ptr<Statement>,
        if_false: optional_2<Ptr<Statement>>,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), condition, is_constexpr, if_true, if_false };
        this.vptr = Ptr::new(rt::table!(IF_STATEMENT_VTABLE));
        this
    }
}

pub static IF_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11IfStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementVtable {
    pub destroy: unsafe fn(*mut IfStatement),
    pub delete: unsafe fn(*mut IfStatement),
}

pub static IF_STATEMENT_VTABLE: rt::Const<(rt::VTable<IfStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: IF_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: IfStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(IfStatement as NewWithPosAndIsConstexpr<Expression, Ptr<Statement>, Statement>: new(pos: SourcePosition, is_constexpr: bool, condition: Ptr<Expression>, if_true: Ptr<Statement>, if_false: optional_2<Ptr<Statement>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub condition: Ptr<Expression>,
    pub body: Ptr<Statement>,
}

rt::derives!(WhileStatement, base: Statement);

impl WhileStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WhileStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::WhileStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, condition: Ptr<Expression>, body: Ptr<Statement>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), condition, body };
        this.vptr = Ptr::new(rt::table!(WHILE_STATEMENT_VTABLE));
        this
    }
}

pub static WHILE_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14WhileStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatementVtable {
    pub destroy: unsafe fn(*mut WhileStatement),
    pub delete: unsafe fn(*mut WhileStatement),
}

pub static WHILE_STATEMENT_VTABLE: rt::Const<(rt::VTable<WhileStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: WHILE_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: WhileStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(WhileStatement as NewWithPosAndLeft<Expression, Statement>: new(pos: SourcePosition, condition: Ptr<Expression>, body: Ptr<Statement>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchCase {
    pub pos: SourcePosition,
    pub name: optional_2<Ptr<Identifier>>,
    pub type_: Ptr<TypeExpression>,
    pub block: Ptr<Statement>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeswitchStatement {
    pub base: Statement,
    pub expr: Ptr<Expression>,
    pub cases: vector<TypeswitchCase, allocator<TypeswitchCase>>,
}

rt::derives!(TypeswitchStatement, base: Statement);

impl TypeswitchStatement {
    #[inline]
    // DCHECK_EQ(node->kind, kKind);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    pub value: optional_2<Ptr<Expression>>,
}

rt::derives!(ReturnStatement, base: Statement);

impl ReturnStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ReturnStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ReturnStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, value: optional_2<Ptr<Expression>>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), value };
        this.vptr = Ptr::new(rt::table!(RETURN_STATEMENT_VTABLE));
        this
    }
}

pub static RETURN_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15ReturnStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatementVtable {
    pub destroy: unsafe fn(*mut ReturnStatement),
    pub delete: unsafe fn(*mut ReturnStatement),
}

pub static RETURN_STATEMENT_VTABLE: rt::Const<(rt::VTable<ReturnStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RETURN_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ReturnStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ReturnStatement as NewWithPosAndCall<optional_2<Ptr<Expression>>>: new(pos: SourcePosition, value: optional_2<Ptr<Expression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatement {
    pub base: Statement,
    pub kind: DebugStatementKind,
}

rt::derives!(DebugStatement, base: Statement);

impl DebugStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DebugStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DebugStatementKind {
    Unreachable,
    Debug,
}

impl DebugStatement {
    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::DebugStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, kind: DebugStatementKind) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), kind };
        this.vptr = Ptr::new(rt::table!(DEBUG_STATEMENT_VTABLE));
        this
    }
}

pub static DEBUG_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14DebugStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStatementVtable {
    pub destroy: unsafe fn(*mut DebugStatement),
    pub delete: unsafe fn(*mut DebugStatement),
}

pub static DEBUG_STATEMENT_VTABLE: rt::Const<(rt::VTable<DebugStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: DEBUG_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: DebugStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(DebugStatement as NewWithPosAndCall<DebugStatementKind>: new(pos: SourcePosition, kind: DebugStatementKind) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatement {
    pub base: Statement,
    pub kind: AssertKind,
    pub expression: Ptr<Expression>,
    pub source: string,
}

rt::derives!(AssertStatement, base: Statement);

impl AssertStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AssertStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ASSERT_STATEMENT_VTABLE));
        self.source.destroy();
        Statement::destroy(self);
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
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::AssertStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, kind: AssertKind, expression: Ptr<Expression>, source: Ptr<string>) -> Self {
        let mut this =
            Self { base: Statement::new(Self::KIND, pos), kind, expression, source: string::new_move(source) };
        this.vptr = Ptr::new(rt::table!(ASSERT_STATEMENT_VTABLE));
        this
    }
}

pub static ASSERT_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15AssertStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertStatementVtable {
    pub destroy: unsafe fn(*mut AssertStatement),
    pub delete: unsafe fn(*mut AssertStatement),
}

pub static ASSERT_STATEMENT_VTABLE: rt::Const<(rt::VTable<AssertStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ASSERT_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: AssertStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(AssertStatement as NewWithPosAndKind<AssertKind, Expression>: new(pos: SourcePosition, kind: AssertKind, expression: Ptr<Expression>, source: Ptr<string>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallStatement {
    pub base: Statement,
    pub call: Ptr<CallExpression>,
}

rt::derives!(TailCallStatement, base: Statement);

impl TailCallStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TailCallStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::TailCallStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, call: Ptr<CallExpression>) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), call };
        this.vptr = Ptr::new(rt::table!(TAIL_CALL_STATEMENT_VTABLE));
        this
    }
}

pub static TAIL_CALL_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17TailCallStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TAIL_CALL_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TailCallStatementVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(TailCallStatement as NewWithPosAndCall<Ptr<CallExpression>>: new(pos: SourcePosition, call: Ptr<CallExpression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VarDeclarationStatement {
    pub base: Statement,
    pub const_qualified: bool,
    pub name: Ptr<Identifier>,
    pub type_: optional_2<Ptr<TypeExpression>>,
    pub initializer: optional_2<Ptr<Expression>>,
}

rt::derives!(VarDeclarationStatement, base: Statement);

impl VarDeclarationStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<VarDeclarationStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::VarDeclarationStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        const_qualified: bool,
        name: Ptr<Identifier>,
        type_: optional_2<Ptr<TypeExpression>>,
        initializer: optional_2<Ptr<Expression>>,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), const_qualified, name, type_, initializer };
        this.vptr = Ptr::new(rt::table!(VAR_DECLARATION_STATEMENT_VTABLE));
        this
    }
}

pub static VAR_DECLARATION_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23VarDeclarationStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: VAR_DECLARATION_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: VarDeclarationStatementVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(VarDeclarationStatement as NewWithPosAndIsConstexpr<Identifier, optional_2<Ptr<TypeExpression>>, Expression>: new(pos: SourcePosition, const_qualified: bool, name: Ptr<Identifier>, type_: optional_2<Ptr<TypeExpression>>, initializer: optional_2<Ptr<Expression>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
}

rt::derives!(BreakStatement, base: Statement);

impl BreakStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BreakStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::BreakStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.vptr = Ptr::new(rt::table!(BREAK_STATEMENT_VTABLE));
        this
    }
}

pub static BREAK_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14BreakStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatementVtable {
    pub destroy: unsafe fn(*mut BreakStatement),
    pub delete: unsafe fn(*mut BreakStatement),
}

pub static BREAK_STATEMENT_VTABLE: rt::Const<(rt::VTable<BreakStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BREAK_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: BreakStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(BreakStatement as NewWithPos: new(pos: SourcePosition) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
}

rt::derives!(ContinueStatement, base: Statement);

impl ContinueStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ContinueStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ContinueStatement;

    #[inline]
    pub unsafe fn new(pos: SourcePosition) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos) };
        this.vptr = Ptr::new(rt::table!(CONTINUE_STATEMENT_VTABLE));
        this
    }
}

pub static CONTINUE_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ContinueStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: CONTINUE_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ContinueStatementVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(ContinueStatement as NewWithPos: new(pos: SourcePosition) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatement {
    pub base: Statement,
    pub label: Ptr<Identifier>,
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(GotoStatement, base: Statement);

impl GotoStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GotoStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GOTO_STATEMENT_VTABLE));
        self.arguments.destroy_3();
        Statement::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::GotoStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        label: Ptr<Identifier>,
        arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ) -> Self {
        let mut this = Self { base: Statement::new(Self::KIND, pos), label, arguments: vector::new_copy_2(arguments) };
        this.vptr = Ptr::new(rt::table!(GOTO_STATEMENT_VTABLE));
        this
    }
}

pub static GOTO_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque13GotoStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GotoStatementVtable {
    pub destroy: unsafe fn(*mut GotoStatement),
    pub delete: unsafe fn(*mut GotoStatement),
}

pub static GOTO_STATEMENT_VTABLE: rt::Const<(rt::VTable<GotoStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: GOTO_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: GotoStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(GotoStatement as NewWithPosAndLeft<Identifier, vector<Ptr<Expression>, allocator<Ptr<Expression>>>>: new(pos: SourcePosition, label: Ptr<Identifier>, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatement {
    pub base: Statement,
    pub var_declaration: optional_2<Ptr<VarDeclarationStatement>>,
    pub test: optional_2<Ptr<Expression>>,
    pub action: optional_2<Ptr<Statement>>,
    pub body: Ptr<Statement>,
}

rt::derives!(ForLoopStatement, base: Statement);

impl ForLoopStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ForLoopStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Statement::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ForLoopStatement;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        declaration: optional_2<Ptr<Statement>>,
        test: optional_2<Ptr<Expression>>,
        action: optional_2<Ptr<Statement>>,
        body: Ptr<Statement>,
    ) {
        *self.p().cast::<Statement>().m() = Statement::new(Self::KIND, pos);

        self.m().vptr = Ptr::new(rt::table!(FOR_LOOP_STATEMENT_VTABLE));
        self.m().var_declaration = optional_2::<Ptr<VarDeclarationStatement>>::new();
        self.m().test = test;
        self.m().action = action;
        self.m().body = body;
        if declaration.to_bool() {
            self.m().var_declaration = optional_2::<Ptr<VarDeclarationStatement>>::from_value(
                VarDeclarationStatement::cast((*declaration.deref_mut()).cast()),
            );
        }
    }
}

pub static FOR_LOOP_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ForLoopStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForLoopStatementVtable {
    pub destroy: unsafe fn(*mut ForLoopStatement),
    pub delete: unsafe fn(*mut ForLoopStatement),
}

pub static FOR_LOOP_STATEMENT_VTABLE: rt::Const<(rt::VTable<ForLoopStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: FOR_LOOP_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ForLoopStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandler {
    pub base: AstNode,
    pub handler_kind: HandlerKind,
    pub label: Ptr<Identifier>,
    pub parameters: ParameterList,
    pub body: Ptr<Statement>,
}

rt::derives!(TryHandler, base: AstNode);

impl TryHandler {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TryHandlerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRY_HANDLER_VTABLE));
        self.parameters.destroy();
        AstNode::destroy(self);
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
        &self,
        pos: SourcePosition,
        handler_kind: HandlerKind,
        label: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        body: Ptr<Statement>,
    ) {
        *self.p().cast::<AstNode>().m() = AstNode::new(Self::KIND, pos);
        self.m().vptr = Ptr::new(rt::table!(TRY_HANDLER_VTABLE));
        self.m().handler_kind = handler_kind;
        self.m().label = label;
        self.m().parameters = ParameterList::new_copy(parameters);
        self.m().body = body;
    }
}

pub static TRY_HANDLER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque10TryHandlerE", AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryHandlerVtable {
    pub destroy: unsafe fn(*mut TryHandler),
    pub delete: unsafe fn(*mut TryHandler),
}

pub static TRY_HANDLER_VTABLE: rt::Const<(rt::VTable<TryHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TRY_HANDLER_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TryHandlerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementExpression {
    pub base: Expression,
    pub statement: Ptr<Statement>,
}

rt::derives!(StatementExpression, base: Expression);

impl StatementExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StatementExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::StatementExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, statement: Ptr<Statement>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), statement };
        this.vptr = Ptr::new(rt::table!(STATEMENT_EXPRESSION_VTABLE));
        this
    }
}

pub static STATEMENT_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19StatementExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: STATEMENT_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: StatementExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Expression).visit_all_sub_expressions(Ptr::new(p1))
            },
        },
    },));

rt::forward!(StatementExpression as NewWithPosAndCall<Ptr<Statement>>: new(pos: SourcePosition, statement: Ptr<Statement>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryLabelExpression {
    pub base: Expression,
    pub try_expression: Ptr<Expression>,
    pub label_block: Ptr<TryHandler>,
}

rt::derives!(TryLabelExpression, base: Expression);

impl TryLabelExpression {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TryLabelExpressionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Expression::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::TryLabelExpression;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, try_expression: Ptr<Expression>, label_block: Ptr<TryHandler>) -> Self {
        let mut this = Self { base: Expression::new(Self::KIND, pos), try_expression, label_block };
        this.vptr = Ptr::new(rt::table!(TRY_LABEL_EXPRESSION_VTABLE));
        this
    }
}

pub static TRY_LABEL_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18TryLabelExpressionE",
        EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TRY_LABEL_EXPRESSION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TryLabelExpressionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_all_sub_expressions: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Expression).visit_all_sub_expressions(Ptr::new(p1))
            },
        },
    },));

rt::forward!(TryLabelExpression as NewWithPosAndLeft<Expression, TryHandler>: new(pos: SourcePosition, try_expression: Ptr<Expression>, label_block: Ptr<TryHandler>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub deferred: bool,
    pub statements: vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
}

rt::derives!(BlockStatement, base: Statement);

impl BlockStatement {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BlockStatementVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BLOCK_STATEMENT_VTABLE));
        self.statements.destroy_3();
        Statement::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::BlockStatement;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        deferred: bool,
        statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) -> Self {
        let mut this =
            Self { base: Statement::new(Self::KIND, pos), deferred, statements: vector::new_move(statements) };
        this.vptr = Ptr::new(rt::table!(BLOCK_STATEMENT_VTABLE));
        this
    }
}

pub static BLOCK_STATEMENT_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque14BlockStatementE",
        STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatementVtable {
    pub destroy: unsafe fn(*mut BlockStatement),
    pub delete: unsafe fn(*mut BlockStatement),
}

pub static BLOCK_STATEMENT_VTABLE: rt::Const<(rt::VTable<BlockStatementVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: BLOCK_STATEMENT_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: BlockStatementVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(BlockStatement as NewWithPosAndName<bool, Ptr<Statement>>: new(pos: SourcePosition, deferred: bool, statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclaration {
    pub base: Declaration,
    pub name: Ptr<Identifier>,
}

rt::derives!(TypeDeclaration, base: Declaration);

impl TypeDeclaration {
    #[inline]
    pub unsafe fn destroy(&self) { Declaration::destroy(self); }

    #[inline]
    pub unsafe fn new(kind: AstNodeKind, pos: SourcePosition, name: Ptr<Identifier>) -> Self {
        let mut this = Self { base: Declaration::new(kind, pos), name };
        this.vptr = Ptr::new(rt::table!(TYPE_DECLARATION_VTABLE));
        this
    }
}

pub static TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque15TypeDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDeclarationVtable {
    pub destroy: unsafe fn(*mut TypeDeclaration),
    pub delete: unsafe fn(*mut TypeDeclaration),
}

impl rt::Destroy for TypeDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeDeclaration) { TypeDeclaration::destroy(&*this) }
}

pub static TYPE_DECLARATION_VTABLE: rt::Const<(rt::VTable<TypeDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: TypeDeclarationVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub extends: optional_2<Ptr<TypeExpression>>,
    pub generates: OptionalStringBasicString,
}

rt::derives!(AbstractTypeDeclaration, base: TypeDeclaration);

impl AbstractTypeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AbstractTypeDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ABSTRACT_TYPE_DECLARATION_VTABLE));
        self.generates.destroy();
        TypeDeclaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::AbstractTypeDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        name: Ptr<Identifier>,
        flags: AbstractTypeFlags,
        extends: optional_2<Ptr<TypeExpression>>,
        generates: Ptr<OptionalStringBasicString>,
    ) {
        *self.p().cast::<TypeDeclaration>().m() = TypeDeclaration::new(Self::KIND, pos, name);

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ABSTRACT_TYPE_DECLARATION_VTABLE));
        self.m().flags = flags;
        self.m().extends = extends;
        self.generates.construct_move_optional_move(generates);

        check_eq!(
            is_constexpr_name(name.value.to_basic_string_view()),
            !bitand_4(flags, AbstractTypeFlag::Constexpr).not(),
            c"IsConstexprName(name->value) == !!(flags & AbstractTypeFlag::kConstexpr)"
        );
    }

    #[inline]
    pub unsafe fn is_constexpr(&self) -> bool { bitand_4(self.flags, AbstractTypeFlag::Constexpr).to_mask_type() != 0 }

    #[inline]
    pub unsafe fn is_transient(&self) -> bool { bitand_4(self.flags, AbstractTypeFlag::Transient).to_mask_type() != 0 }
}

pub static ABSTRACT_TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque23AbstractTypeDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: ABSTRACT_TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: AbstractTypeDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAliasDeclaration {
    pub base: TypeDeclaration,
    pub type_: Ptr<TypeExpression>,
}

rt::derives!(TypeAliasDeclaration, base: TypeDeclaration);

impl TypeAliasDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TypeAliasDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TypeDeclaration::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::TypeAliasDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, name: Ptr<Identifier>, type_: Ptr<TypeExpression>) -> Self {
        let mut this = Self { base: TypeDeclaration::new(Self::KIND, pos, name), type_ };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TYPE_ALIAS_DECLARATION_VTABLE));
        this
    }
}

pub static TYPE_ALIAS_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20TypeAliasDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TYPE_ALIAS_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TypeAliasDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(TypeAliasDeclaration as NewWithPosAndLeft<Identifier, TypeExpression>: new(pos: SourcePosition, name: Ptr<Identifier>, type_: Ptr<TypeExpression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameAndTypeExpression {
    pub name: Ptr<Identifier>,
    pub type_: Ptr<TypeExpression>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImplicitParameters {
    pub kind: Ptr<Identifier>,
    pub parameters: vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
}

impl ImplicitParameters {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { kind: other.kind, parameters: vector::new_move(other.parameters.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parameters.destroy_3(); }
}

rt::forward!(ImplicitParameters as NewWithZone<Ptr<ImplicitParameters>, false, (), (), (), false>: new(other: Ptr<ImplicitParameters>) -> Self = Self::new_move);

impl rt::Destroy for ImplicitParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImplicitParameters) { ImplicitParameters::destroy(&*this) }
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
    pub offset: optional_2<i32>,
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { condition: string::new_move(other.condition.p()), type_: other.type_ }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { condition: string::new_copy(other.condition.p()), type_: other.type_ }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.condition.assign_str_str_2(other.condition.p());
        self.m().type_ = other.type_;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.condition.destroy(); }
}

rt::forward!(ConditionalAnnotation as NewWithZone<Ptr<ConditionalAnnotation>, false, (), (), (), false>: new(other: Ptr<ConditionalAnnotation>) -> Self = Self::new_move);

impl rt::Destroy for ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionalAnnotation) { ConditionalAnnotation::destroy(&*this) }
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            string_value: string::new_move(other.string_value.p()),
            int_value: other.int_value,
            is_int: other.is_int,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            string_value: string::new_copy(other.string_value.p()),
            int_value: other.int_value,
            is_int: other.is_int,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.string_value.destroy(); }
}

rt::forward!(AnnotationParameter as NewWithZone<Ptr<AnnotationParameter>, false, (), (), (), false>: new(other: Ptr<AnnotationParameter>) -> Self = Self::new_move);

impl rt::Destroy for AnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationParameter) { AnnotationParameter::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Annotation {
    pub name: Ptr<Identifier>,
    pub param: OptionalAnnotationParameter,
}

impl Annotation {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().name = other.name;
        self.param.construct_move_optional_move(other.param.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.param.destroy(); }
}

impl rt::Destroy for Annotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut Annotation) { Annotation::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldIndexInfo {
    /// The expression that can compute how many items are in the indexed field.
    pub expr: Ptr<Expression>,
    /// Whether the field was declared as optional, meaning it can only hold zero
    /// or one values, and thus should not require an index expression to access.
    pub optional: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassFieldExpression {
    pub name_and_type: NameAndTypeExpression,
    pub index: optional_3<ClassFieldIndexInfo>,
    pub conditions: vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>,
    pub custom_weak_marking: bool,
    pub const_qualified: bool,
    pub synchronization: FieldSynchronization,
}

impl ClassFieldExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            name_and_type: other.name_and_type,
            index: other.index,
            conditions: vector::new_copy_3(other.conditions.p()),
            custom_weak_marking: other.custom_weak_marking,
            const_qualified: other.const_qualified,
            synchronization: other.synchronization,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name_and_type: other.name_and_type,
            index: other.index,
            conditions: vector::new_move(other.conditions.p()),
            custom_weak_marking: other.custom_weak_marking,
            const_qualified: other.const_qualified,
            synchronization: other.synchronization,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().name_and_type = other.name_and_type;
        self.m().index = other.index;
        self.conditions.assign_value_vector_3(other.conditions.p());
        self.m().custom_weak_marking = other.custom_weak_marking;
        self.m().const_qualified = other.const_qualified;
        self.m().synchronization = other.synchronization;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.conditions.destroy_4(); }
}

rt::forward!(ClassFieldExpression as NewWithZone<Ptr<ClassFieldExpression>, false, (), (), (), false>: new(other: Ptr<ClassFieldExpression>) -> Self = Self::new_copy);

impl rt::Destroy for ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClassFieldExpression) { ClassFieldExpression::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabelAndTypes {
    pub name: Ptr<Identifier>,
    pub types: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
}

impl LabelAndTypes {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: other.name, types: vector::new_move(other.types.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.types.destroy_3(); }
}

rt::forward!(LabelAndTypes as NewWithZone<Ptr<LabelAndTypes>, false, (), (), (), false>: new(other: Ptr<LabelAndTypes>) -> Self = Self::new_move);

impl rt::Destroy for LabelAndTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypes) { LabelAndTypes::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclaration {
    pub base: Declaration,
    pub transitioning: bool,
    pub name: Ptr<Identifier>,
    pub parameters: ParameterList,
    pub return_type: Ptr<TypeExpression>,
    pub labels: LabelAndTypesVector,
}

rt::derives!(CallableDeclaration, base: Declaration);

impl CallableDeclaration {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALLABLE_DECLARATION_VTABLE));
        self.labels.destroy_4();
        self.parameters.destroy();
        Declaration::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: AstNodeKind,
        pos: SourcePosition,
        transitioning: bool,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        labels: Ptr<LabelAndTypesVector>,
    ) {
        *self.p().cast::<Declaration>().m() = Declaration::new(kind, pos);

        self.m().vptr = Ptr::new(rt::table!(CALLABLE_DECLARATION_VTABLE));
        self.m().transitioning = transitioning;
        self.m().name = name;
        self.m().parameters = ParameterList::new_move(parameters);

        self.m().return_type = return_type;
        self.m().labels = LabelAndTypesVector::new_move(labels);
    }
}

pub static CALLABLE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque19CallableDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableDeclarationVtable {
    pub destroy: unsafe fn(*mut CallableDeclaration),
    pub delete: unsafe fn(*mut CallableDeclaration),
}

impl rt::Destroy for CallableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallableDeclaration) { CallableDeclaration::destroy(&*this) }
}

pub static CALLABLE_DECLARATION_VTABLE: rt::Const<(rt::VTable<CallableDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CallableDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclaration {
    pub base: CallableDeclaration,
    pub op: OptionalStringBasicString,
}

rt::derives!(MacroDeclaration, base: CallableDeclaration);

impl MacroDeclaration {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_DECLARATION_VTABLE));
        self.op.destroy();
        CallableDeclaration::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if !AstNodeClassCheck::is_instance_of::<false, true>(node) {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: AstNodeKind,
        pos: SourcePosition,
        transitioning: bool,
        name: Ptr<Identifier>,
        op: Ptr<OptionalStringBasicString>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        labels: Ptr<LabelAndTypesVector>,
    ) {
        CallableDeclaration::construct(
            self,
            kind,
            pos,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new_move(labels)).0),
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_DECLARATION_VTABLE));
        self.op.construct_move_optional_move(op);

        if matches!(parameters.implicit_kind, ImplicitKind::JSImplicit) {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_with_arg::<Ptr<[i8; 62]>, [i8; 62]>(
                        t.p(),
                        Ptr::new(rt::literal(b"Cannot use \"js-implicit\" with macros, use \"implicit\" instead.\0")),
                    );
                    t.live()
                })
                .position(parameters.implicit_kind_pos);
            }
        }
    }
}

pub static MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16MacroDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroDeclarationVtable {
    pub destroy: unsafe fn(*mut MacroDeclaration),
    pub delete: unsafe fn(*mut MacroDeclaration),
}

impl rt::Destroy for MacroDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut MacroDeclaration) { MacroDeclaration::destroy(&*this) }
}

pub static MACRO_DECLARATION_VTABLE: rt::Const<(rt::VTable<MacroDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MACRO_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: MacroDeclarationVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalMacroDeclaration {
    pub base: MacroDeclaration,
    pub external_assembler_name: string,
}

rt::derives!(ExternalMacroDeclaration, base: MacroDeclaration);

impl ExternalMacroDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternalMacroDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_MACRO_DECLARATION_VTABLE));
        self.external_assembler_name.destroy();
        MacroDeclaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalMacroDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        external_assembler_name: Ptr<string>,
        name: Ptr<Identifier>,
        op: Ptr<OptionalStringBasicString>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        labels: Ptr<LabelAndTypesVector>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::construct(
                self,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    t.p().construct_move_optional_move(op);
                    t.live()
                },
                {
                    *t_2.p().m() = ParameterList::new_move(parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p().m() = LabelAndTypesVector::new_move(labels);
                    t_3.live()
                },
            );
        }

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_MACRO_DECLARATION_VTABLE));
        self.m().external_assembler_name = string::new_move(external_assembler_name);
    }
}

pub static EXTERNAL_MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24ExternalMacroDeclarationE",
        MACRO_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: EXTERNAL_MACRO_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ExternalMacroDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicDeclaration {
    pub base: CallableDeclaration,
}

rt::derives!(IntrinsicDeclaration, base: CallableDeclaration);

impl IntrinsicDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IntrinsicDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CallableDeclaration::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::IntrinsicDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
    ) {
        CallableDeclaration::construct(
            self,
            Self::KIND,
            pos,
            false,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new()).0),
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTRINSIC_DECLARATION_VTABLE));
        if !matches!(parameters.implicit_kind, ImplicitKind::NoImplicit) {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 43]>, [i8; 43]>(
                    t.p(),
                    Ptr::new(rt::literal(b"Intinsics cannot have implicit parameters.\0")),
                );
                t.live();
            }
        }
    }
}

pub static INTRINSIC_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque20IntrinsicDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: INTRINSIC_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: IntrinsicDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMacroDeclaration {
    pub base: MacroDeclaration,
    pub export_to_csa: bool,
    pub supports_tsa: bool,
    pub body: optional_2<Ptr<Statement>>,
}

rt::derives!(TorqueMacroDeclaration, base: MacroDeclaration);

impl TorqueMacroDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TorqueMacroDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MacroDeclaration::destroy(self); }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::TorqueMacroDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        name: Ptr<Identifier>,
        op: Ptr<OptionalStringBasicString>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        labels: Ptr<LabelAndTypesVector>,
        export_to_csa: bool,
        supports_tsa: bool,
        body: optional_2<Ptr<Statement>>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            MacroDeclaration::construct(
                self,
                Self::KIND,
                pos,
                transitioning,
                name,
                {
                    t.p().construct_move_optional_move(op);
                    t.live()
                },
                {
                    *t_2.p().m() = ParameterList::new_move(parameters);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p().m() = LabelAndTypesVector::new_move(labels);
                    t_3.live()
                },
            );
        }
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TORQUE_MACRO_DECLARATION_VTABLE));
        self.m().export_to_csa = export_to_csa;
        self.m().supports_tsa = supports_tsa;
        self.m().body = body;
    }
}

pub static TORQUE_MACRO_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22TorqueMacroDeclarationE",
        MACRO_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TORQUE_MACRO_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TorqueMacroDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclaration {
    pub base: CallableDeclaration,
    pub javascript_linkage: bool,
}

rt::derives!(BuiltinDeclaration, base: CallableDeclaration);

impl BuiltinDeclaration {
    #[inline]
    pub unsafe fn destroy(&self) { CallableDeclaration::destroy(self); }

    #[inline]
    // DCHECK(AstNodeClassCheck::is_instance_of<T>(node));
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    #[inline]
    pub unsafe fn construct(
        &self,
        kind: AstNodeKind,
        pos: SourcePosition,
        javascript_linkage: bool,
        transitioning: bool,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
    ) {
        CallableDeclaration::construct(
            self,
            kind,
            pos,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new()).0),
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BUILTIN_DECLARATION_VTABLE));
        self.m().javascript_linkage = javascript_linkage;
        if matches!(parameters.implicit_kind, ImplicitKind::JSImplicit) && !javascript_linkage {
            {
                rt::temp!(t, MessageBuilder);
                error_with_arg::<Ptr<[i8; 120]>, [i8; 120]>(t.p(), Ptr::new(rt::literal(b"\"js-implicit\" is for implicit parameters passed according to the JavaScript calling convention. Use \"implicit\" instead.\0")));
                t.live();
            }
        }
        if matches!(parameters.implicit_kind, ImplicitKind::Implicit) && javascript_linkage {
            {
                rt::temp!(t, MessageBuilder);
                ({
                    error_with_arg::<Ptr<[i8; 112]>, [i8; 112]>(t.p(), Ptr::new(rt::literal(b"The JavaScript calling convention implicitly passes a fixed set of values. Use \"js-implicit\" to refer to those.\0")));
                    t.live()
                }).position(parameters.implicit_kind_pos);
            }
        }
    }
}

pub static BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque18BuiltinDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinDeclarationVtable {
    pub destroy: unsafe fn(*mut BuiltinDeclaration),
    pub delete: unsafe fn(*mut BuiltinDeclaration),
}

impl rt::Destroy for BuiltinDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinDeclaration) { BuiltinDeclaration::destroy(&*this) }
}

pub static BUILTIN_DECLARATION_VTABLE: rt::Const<(rt::VTable<BuiltinDeclarationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: BUILTIN_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BuiltinDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalBuiltinDeclaration {
    pub base: BuiltinDeclaration,
}

rt::derives!(ExternalBuiltinDeclaration, base: BuiltinDeclaration);

impl ExternalBuiltinDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternalBuiltinDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BuiltinDeclaration::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalBuiltinDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
    ) {
        BuiltinDeclaration::construct(
            self,
            Self::KIND,
            pos,
            javascript_linkage,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_BUILTIN_DECLARATION_VTABLE));
    }
}

pub static EXTERNAL_BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalBuiltinDeclarationE",
        BUILTIN_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: EXTERNAL_BUILTIN_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ExternalBuiltinDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub body: optional_2<Ptr<Statement>>,
}

rt::derives!(TorqueBuiltinDeclaration, base: CallableDeclaration);

impl TorqueBuiltinDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TorqueBuiltinDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TORQUE_BUILTIN_DECLARATION_VTABLE));
        self.use_counter_name.destroy();
        self.p().cast::<BuiltinDeclaration>().destroy();
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::TorqueBuiltinDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        javascript_linkage: bool,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        has_custom_interface_descriptor: bool,
        supports_tsa: bool,
        use_counter_name: Ptr<OptionalStringBasicString>,
        body: optional_2<Ptr<Statement>>,
    ) {
        self.p().cast::<BuiltinDeclaration>().construct(
            Self::KIND,
            pos,
            javascript_linkage,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TORQUE_BUILTIN_DECLARATION_VTABLE));
        self.m().has_custom_interface_descriptor = has_custom_interface_descriptor;
        self.m().supports_tsa = supports_tsa;
        self.use_counter_name.construct_copy(use_counter_name);
        self.m().body = body;
    }
}

pub static TORQUE_BUILTIN_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque24TorqueBuiltinDeclarationE",
        BUILTIN_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: TORQUE_BUILTIN_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: TorqueBuiltinDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalRuntimeDeclaration {
    pub base: CallableDeclaration,
}

rt::derives!(ExternalRuntimeDeclaration, base: CallableDeclaration);

impl ExternalRuntimeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternalRuntimeDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CallableDeclaration::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ExternalRuntimeDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        name: Ptr<Identifier>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
    ) {
        CallableDeclaration::construct(
            self,
            Self::KIND,
            pos,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_copy(parameters)).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new()).0),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EXTERNAL_RUNTIME_DECLARATION_VTABLE));
    }
}

pub static EXTERNAL_RUNTIME_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26ExternalRuntimeDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: EXTERNAL_RUNTIME_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ExternalRuntimeDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclaration {
    pub base: Declaration,
    pub name: Ptr<Identifier>,
    pub type_: Ptr<TypeExpression>,
    pub expression: Ptr<Expression>,
}

rt::derives!(ConstDeclaration, base: Declaration);

impl ConstDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConstDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Declaration::destroy(self); }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ConstDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<Identifier>,
        type_: Ptr<TypeExpression>,
        expression: Ptr<Expression>,
    ) -> Self {
        let mut this = Self { base: Declaration::new(Self::KIND, pos), name, type_, expression };
        this.vptr = Ptr::new(rt::table!(CONST_DECLARATION_VTABLE));
        this
    }
}

pub static CONST_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ConstDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstDeclarationVtable {
    pub destroy: unsafe fn(*mut ConstDeclaration),
    pub delete: unsafe fn(*mut ConstDeclaration),
}

pub static CONST_DECLARATION_VTABLE: rt::Const<(rt::VTable<ConstDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CONST_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ConstDeclarationVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ConstDeclaration as NewWithPosAndCondition<Identifier, Ptr<TypeExpression>, Ptr<Expression>>: new(pos: SourcePosition, name: Ptr<Identifier>, type_: Ptr<TypeExpression>, expression: Ptr<Expression>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericParameter {
    pub name: Ptr<Identifier>,
    pub constraint: optional_2<Ptr<TypeExpression>>,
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
    pub declaration: Ptr<CallableDeclaration>,
}

rt::derives!(GenericCallableDeclaration, base: Declaration);

impl GenericCallableDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GenericCallableDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GENERIC_CALLABLE_DECLARATION_VTABLE));
        self.generic_parameters.destroy_3();
        Declaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::GenericCallableDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: Ptr<GenericParameters>,
        declaration: Ptr<CallableDeclaration>,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: GenericParameters::new_move(generic_parameters),
            declaration,
        };
        this.vptr = Ptr::new(rt::table!(GENERIC_CALLABLE_DECLARATION_VTABLE));
        this
    }
}

pub static GENERIC_CALLABLE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque26GenericCallableDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: GENERIC_CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: GenericCallableDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(GenericCallableDeclaration as NewWithPosAndIncludePath<GenericParameters, Ptr<CallableDeclaration>>: new(pos: SourcePosition, generic_parameters: Ptr<GenericParameters>, declaration: Ptr<CallableDeclaration>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericTypeDeclaration {
    pub base: Declaration,
    pub generic_parameters: GenericParameters,
    pub declaration: Ptr<TypeDeclaration>,
}

rt::derives!(GenericTypeDeclaration, base: Declaration);

impl GenericTypeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GenericTypeDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GENERIC_TYPE_DECLARATION_VTABLE));
        self.generic_parameters.destroy_3();
        Declaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::GenericTypeDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        generic_parameters: Ptr<GenericParameters>,
        declaration: Ptr<TypeDeclaration>,
    ) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            generic_parameters: GenericParameters::new_move(generic_parameters),
            declaration,
        };
        this.vptr = Ptr::new(rt::table!(GENERIC_TYPE_DECLARATION_VTABLE));
        this
    }
}

pub static GENERIC_TYPE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22GenericTypeDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: GENERIC_TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: GenericTypeDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(GenericTypeDeclaration as NewWithPosAndIncludePath<GenericParameters, Ptr<TypeDeclaration>>: new(pos: SourcePosition, generic_parameters: Ptr<GenericParameters>, declaration: Ptr<TypeDeclaration>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpecializationDeclaration {
    pub base: CallableDeclaration,
    pub generic_parameters: vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
    pub body: Ptr<Statement>,
}

rt::derives!(SpecializationDeclaration, base: CallableDeclaration);

impl SpecializationDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SpecializationDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPECIALIZATION_DECLARATION_VTABLE));
        self.generic_parameters.destroy_3();
        CallableDeclaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::SpecializationDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        transitioning: bool,
        name: Ptr<Identifier>,
        generic_parameters: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
        parameters: Ptr<ParameterList>,
        return_type: Ptr<TypeExpression>,
        labels: Ptr<LabelAndTypesVector>,
        body: Ptr<Statement>,
    ) {
        CallableDeclaration::construct(
            self,
            Self::KIND,
            pos,
            transitioning,
            name,
            Ptr::to(&mut rt::scoped(ParameterList::new_move(parameters)).0),
            return_type,
            Ptr::to(&mut rt::scoped(LabelAndTypesVector::new_move(labels)).0),
        );

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SPECIALIZATION_DECLARATION_VTABLE));
        self.m().generic_parameters = vector::new_move(generic_parameters);
        self.m().body = body;
    }
}

pub static SPECIALIZATION_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25SpecializationDeclarationE",
        CALLABLE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: SPECIALIZATION_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: SpecializationDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternConstDeclaration {
    pub base: Declaration,
    pub name: Ptr<Identifier>,
    pub type_: Ptr<TypeExpression>,
    pub literal: string,
}

rt::derives!(ExternConstDeclaration, base: Declaration);

impl ExternConstDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExternConstDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXTERN_CONST_DECLARATION_VTABLE));
        self.literal.destroy();
        Declaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ExternConstDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        name: Ptr<Identifier>,
        type_: Ptr<TypeExpression>,
        literal: Ptr<string>,
    ) -> Self {
        let mut this =
            Self { base: Declaration::new(Self::KIND, pos), name, type_, literal: string::new_move(literal) };
        this.vptr = Ptr::new(rt::table!(EXTERN_CONST_DECLARATION_VTABLE));
        this
    }
}

pub static EXTERN_CONST_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque22ExternConstDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: EXTERN_CONST_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ExternConstDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(ExternConstDeclaration as NewWithPosAndKind<Ptr<Identifier>, TypeExpression>: new(pos: SourcePosition, name: Ptr<Identifier>, type_: Ptr<TypeExpression>, literal: Ptr<string>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructDeclaration {
    pub base: TypeDeclaration,
    pub flags: StructFlags,
    pub methods: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub fields: vector<StructFieldExpression, allocator<StructFieldExpression>>,
}

rt::derives!(StructDeclaration, base: TypeDeclaration);

impl StructDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StructDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_DECLARATION_VTABLE));
        self.fields.destroy_3();
        self.methods.destroy_3();
        TypeDeclaration::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::StructDeclaration;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        flags: StructFlags,
        name: Ptr<Identifier>,
        methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
        fields: Ptr<vector<StructFieldExpression, allocator<StructFieldExpression>>>,
    ) -> Self {
        let mut this = Self {
            base: TypeDeclaration::new(Self::KIND, pos, name),
            flags,
            methods: vector::new_move(methods),
            fields: vector::new_move(fields),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRUCT_DECLARATION_VTABLE));
        this
    }
}

pub static STRUCT_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17StructDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: STRUCT_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: StructDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(StructDeclaration as NewWithPosAndTarget<StructFlags, Identifier, Declaration, StructFieldExpression>: new(pos: SourcePosition, flags: StructFlags, name: Ptr<Identifier>, methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>, fields: Ptr<vector<StructFieldExpression, allocator<StructFieldExpression>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldStructDeclaration {
    pub base: TypeDeclaration,
    pub parent: Ptr<TypeExpression>,
    pub fields: vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
    /// C++ scope (class or nested struct) where the hand-written
    /// `base::BitField<...>` typedefs live, harvested from `@cppScope('...')`.
    /// Empty means no C++ counterpart; Torque emits no drift asserts.
    pub cpp_scope: OptionalStringBasicString,
}

rt::derives!(BitFieldStructDeclaration, base: TypeDeclaration);

impl BitFieldStructDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BitFieldStructDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_FIELD_STRUCT_DECLARATION_VTABLE));
        self.cpp_scope.destroy();
        self.fields.destroy_3();
        TypeDeclaration::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::BitFieldStructDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        name: Ptr<Identifier>,
        parent: Ptr<TypeExpression>,
        fields: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
        cpp_scope: Ptr<OptionalStringBasicString>,
    ) {
        *self.p().cast::<TypeDeclaration>().m() = TypeDeclaration::new(Self::KIND, pos, name);

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_FIELD_STRUCT_DECLARATION_VTABLE));
        self.m().parent = parent;
        self.m().fields = vector::new_move(fields);

        self.cpp_scope.construct_move_optional_move(cpp_scope);
    }
}

pub static BIT_FIELD_STRUCT_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque25BitFieldStructDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: BIT_FIELD_STRUCT_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: BitFieldStructDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: AstNode,
    pub methods: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub fields: vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
}

rt::derives!(ClassBody, base: AstNode);

impl ClassBody {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ClassBodyVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CLASS_BODY_VTABLE));
        self.fields.destroy_4();
        self.methods.destroy_3();
        AstNode::destroy(self);
    }

    pub const KIND: AstNodeKind = AstNodeKind::ClassBody;

    #[inline]
    pub unsafe fn new(
        pos: SourcePosition,
        methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
        fields: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    ) -> Self {
        let mut this = Self {
            base: AstNode::new(Self::KIND, pos),
            methods: vector::new_move(methods),
            fields: vector::new_move(fields),
        };
        this.vptr = Ptr::new(rt::table!(CLASS_BODY_VTABLE));
        this
    }
}

pub static CLASS_BODY_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque9ClassBodyE", AST_NODE_TYPE_INFO.p().raw() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBodyVtable {
    pub destroy: unsafe fn(*mut ClassBody),
    pub delete: unsafe fn(*mut ClassBody),
}

pub static CLASS_BODY_VTABLE: rt::Const<(rt::VTable<ClassBodyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_BODY_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ClassBodyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ClassBody as NewWithPosAndNameString<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>, ClassFieldExpression>: new(pos: SourcePosition, methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>, fields: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base: TypeDeclaration,
    pub flags: ClassFlags,
    pub super_: Ptr<TypeExpression>,
    pub generates: OptionalStringBasicString,
    pub methods: vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
    pub fields: vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    pub instance_type_constraints: InstanceTypeConstraints,
}

rt::derives!(ClassDeclaration, base: TypeDeclaration);

impl ClassDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ClassDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CLASS_DECLARATION_VTABLE));
        self.fields.destroy_4();
        self.methods.destroy_3();
        self.generates.destroy();
        TypeDeclaration::destroy(self);
    }

    #[inline]
    pub unsafe fn dynamic_cast(node: Ptr<AstNode>) -> Ptr<Self> {
        if node.is_null() {
            return Ptr::null();
        }
        if node.kind != Self::KIND {
            return Ptr::null();
        }
        node.cast()
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::ClassDeclaration;

    #[inline]
    pub unsafe fn construct(
        &self,
        pos: SourcePosition,
        name: Ptr<Identifier>,
        flags: ClassFlags,
        super_: Ptr<TypeExpression>,
        generates: Ptr<OptionalStringBasicString>,
        methods: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
        fields: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
        instance_type_constraints: InstanceTypeConstraints,
    ) {
        *self.p().cast::<TypeDeclaration>().m() = TypeDeclaration::new(Self::KIND, pos, name);

        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CLASS_DECLARATION_VTABLE));
        self.m().flags = flags;
        self.m().super_ = super_;
        self.generates.construct_move_optional_move(generates);

        self.m().methods = vector::new_move(methods);

        self.m().fields = vector::new_move(fields);
        self.m().instance_type_constraints = instance_type_constraints;
    }
}

pub static CLASS_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque16ClassDeclarationE",
        TYPE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclarationVtable {
    pub destroy: unsafe fn(*mut ClassDeclaration),
    pub delete: unsafe fn(*mut ClassDeclaration),
}

pub static CLASS_DECLARATION_VTABLE: rt::Const<(rt::VTable<ClassDeclarationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CLASS_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ClassDeclarationVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(CppIncludeDeclaration, base: Declaration);

impl CppIncludeDeclaration {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CppIncludeDeclarationVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CPP_INCLUDE_DECLARATION_VTABLE));
        self.include_path.destroy();
        Declaration::destroy(self);
    }

    #[inline]
    // DCHECK_EQ(node->kind, KIND);
    pub unsafe fn cast(node: Ptr<AstNode>) -> Ptr<Self> { node.cast() }

    pub const KIND: AstNodeKind = AstNodeKind::CppIncludeDeclaration;

    #[inline]
    pub unsafe fn new(pos: SourcePosition, include_path: Ptr<string>, include_selector: IncludeSelector) -> Self {
        let mut this = Self {
            base: Declaration::new(Self::KIND, pos),
            include_path: string::new_move(include_path),
            include_selector,
        };
        this.vptr = Ptr::new(rt::table!(CPP_INCLUDE_DECLARATION_VTABLE));
        this
    }
}

pub static CPP_INCLUDE_DECLARATION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque21CppIncludeDeclarationE",
        DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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
        type_info: CPP_INCLUDE_DECLARATION_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: CppIncludeDeclarationVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(CppIncludeDeclaration as NewWithPosAndIncludePath<string, IncludeSelector>: new(pos: SourcePosition, include_path: Ptr<string>, include_selector: IncludeSelector) -> Self = Self::new);

impl AstNodeClassCheck {
    pub unsafe fn is_instance_of<const N: bool, const M: bool>(node: Ptr<AstNode>) -> bool {
        match node.kind {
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
pub unsafe fn is_deferred(stmt: Ptr<Statement>) -> bool {
    let block: Ptr<BlockStatement> = BlockStatement::dynamic_cast(stmt.cast());
    if !block.is_null() {
        return block.deferred;
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentAst {
    pub _empty: u8,
}

pub trait AddNodeBreakStatement<T>: Sized {
    unsafe fn add_node(&self, node: unique_ptr<T, default_delete<T>>) -> Ptr<T>;
}

pub trait AddNode<T>: Sized {
    unsafe fn add_node(&self, node: unique_ptr<T, default_delete<T>>) -> Ptr<T>;
}

pub unsafe fn make_node<T_2: Copy, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, T: Copy, U: Copy>(
    args: Args0,
    args_2: Args1,
    args_3: T,
    args_4: U,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    Ptr<SourcePosition>: MakeUniqueIdentifierExpression<Args0, Args1, T, U, T_2, Args2, Args3>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(
        <Ptr<SourcePosition> as MakeUniqueIdentifierExpression<Args0, Args1, T, U, T_2, Args2, Args3>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
        ),
    )
}

pub unsafe fn make_node_ptr_3<T_2: Copy, Args0: Copy, T: Copy>(
    args: Args0,
    args_2: Ptr<T>,
    args_3: Ptr<string>,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    T_2: NewWithPosAndKind<Args0, T>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(make_unique_with_args_0_2::<T_2, _, _>(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
        args_3,
    ))
}

pub unsafe fn make_node_ptr_2<T_2: Copy, Args1: Copy, Args2: Copy, T: Copy>(
    args: Ptr<T>,
    args_2: Ptr<Args1>,
    mut args_3: Args2,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    Ptr<SourcePosition>: MakeUnique<T, Args1, Args2, T_2, Ptr<T>>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(<Ptr<SourcePosition> as MakeUnique<
        T,
        Args1,
        Args2,
        T_2,
        Ptr<T>,
    >>::make_unique(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
        args_3.p(),
    ))
}

pub unsafe fn make_node_assignment_expression(
    args: Ptr<Expression>,
    args_2: Ptr<IdentifierExpression>,
) -> Ptr<AssignmentExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<AssignmentExpression>(
        make_unique_assignment_expression_identifier_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_assume_type_impossible_expression(
    args: Ptr<TypeExpression>,
    args_2: Ptr<Expression>,
) -> Ptr<AssumeTypeImpossibleExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_assume_type_impossible_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_identifier<T: Copy>(
    args: Ptr<vector<string, allocator<string>>>,
    mut args_2: Ptr<Identifier>,
    args_3: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
) -> Ptr<T>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    T: NewWithPosAndNamespaceQualification,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T>(make_unique_with_args_0_identifier::<T>(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2.p(),
        args_3,
    ))
}

pub unsafe fn make_node_basic_type_expression(args: Ptr<Identifier>) -> Ptr<BasicTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<BasicTypeExpression>(
        make_unique_with_args_move_source_position::<BasicTypeExpression, _>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_vector_2<T_2: Copy, Args0: Copy, T: Copy>(
    args: Args0,
    args_2: Ptr<vector<T, allocator<T>>>,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    T_2: NewWithPosAndName<Args0, T>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(make_unique_with_args_source_position_vector::<
        T_2,
        _,
        _,
    >(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub unsafe fn make_node_block_statement() -> Ptr<BlockStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<BlockStatement>(make_unique_block_statement(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
    ))
}

pub unsafe fn make_node_2<T: Copy>() -> Ptr<T>
where
    Ast: AddNodeBreakStatement<T>,
    T: NewWithPos,
{
    <Ast as AddNodeBreakStatement<T>>::add_node(
        &ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_source_position::<T>(ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()),
    )
}

pub unsafe fn make_node_ptr_vector<T_2: Copy, T: Copy, U: Copy, V: Copy>(
    args: Ptr<T>,
    args_2: Ptr<vector<Ptr<U>, allocator<Ptr<U>>>>,
    args_3: Ptr<vector<Ptr<V>, allocator<Ptr<V>>>>,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    vector<Ptr<U>, allocator<Ptr<U>>>: rt::Destroy,
    vector<Ptr<V>, allocator<Ptr<V>>>: rt::Destroy,
    T_2: NewWithPosAndCallee<T, U, V>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(make_unique_with_args_0_vector::<T_2, _, _, _>(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
        args_3,
    ))
}

pub unsafe fn make_node_vector<T_2: Copy, Args0: Copy, T: Copy>(
    args: Ptr<Args0>,
    args_2: Ptr<vector<T, allocator<T>>>,
) -> Ptr<T_2>
where
    unique_ptr<T_2, default_delete<T_2>>: rt::Destroy,
    Args0: rt::Destroy + NewWithZone<Ptr<Args0>, false, (), (), (), false>,
    vector<T, allocator<T>>: rt::Destroy,
    T_2: NewWithPosAndNameString<Args0, T>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T_2>(make_unique_with_args_source_position_vector_2::<
        T_2,
        _,
        _,
    >(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub unsafe fn make_node_class_declaration(
    args: Ptr<Identifier>,
    args_2: ClassFlags,
    args_3: Ptr<TypeExpression>,
    args_4: Ptr<OptionalStringBasicString>,
    args_5: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
    args_6: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    mut args_7: InstanceTypeConstraints,
) -> Ptr<ClassDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<ClassDeclaration>(make_unique_class_declaration(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7.p(),
    ))
}

pub unsafe fn make_node_ptr<T_2: Copy, Args1: Copy, Args2: Copy, T: Copy>(
    args: Ptr<T>,
    args_2: Args1,
    args_3: Args2,
) -> Ptr<T_2>
where
    Ast: AddNode<T_2>,
    T_2: NewWithPosAndCondition<T, Args1, Args2>,
{
    <Ast as AddNode<T_2>>::add_node(
        &ContextualVariable::<CurrentAst, Ast>::get(),
        make_unique_with_args_0::<T_2, _, _, _>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
        ),
    )
}

pub unsafe fn make_node_const_declaration(
    args: Ptr<Identifier>,
    args_2: Ptr<TypeExpression>,
    args_3: Ptr<IntrinsicCallExpression>,
) -> Ptr<ConstDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_const_declaration(make_unique_const_declaration(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
        args_3,
    ))
}

pub unsafe fn make_node_3<T: Copy, Args0: Copy, Args1: Copy>(args: Ptr<Args0>, mut args_2: Args1) -> Ptr<T>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Args0: rt::Destroy + NewWithZone<Ptr<Args0>, false, (), (), (), false>,
    T: NewWithPosAndIncludePath<Args0, Args1>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<T>(make_unique_with_args_source_position_2::<T, _, _>(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2.p(),
    ))
}

pub unsafe fn make_node_debug_statement(args: DebugStatementKind) -> Ptr<DebugStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_debug_statement(make_unique_with_args_move_source_position(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_dereference_expression(args: Ptr<Expression>) -> Ptr<DereferenceExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_dereference_expression(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_element_access_expression_expression(
    args: Ptr<Expression>,
    args_2: Ptr<Expression>,
) -> Ptr<ElementAccessExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_element_access_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_element_access_expression_identifier_expression(
    args: Ptr<Expression>,
    args_2: Ptr<IdentifierExpression>,
) -> Ptr<ElementAccessExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_element_access_expression(
        make_unique_with_args_source_position_ptr_2(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_expression_statement_ptr<T: Copy>(args: Ptr<T>) -> Ptr<ExpressionStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_expression_statement(make_unique_with_args_ptr_move(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_expression_statement_expression(args: Ptr<Expression>) -> Ptr<ExpressionStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_expression_statement(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_extern_const_declaration(
    args: Ptr<Identifier>,
    args_2: Ptr<BasicTypeExpression>,
    args_3: Ptr<string>,
) -> Ptr<ExternConstDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<ExternConstDeclaration>(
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
    args_3: Ptr<Identifier>,
    args_4: Ptr<ParameterList>,
    mut args_5: Ptr<TypeExpression>,
) -> Ptr<ExternalBuiltinDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<ExternalBuiltinDeclaration>(
        make_unique_external_builtin_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
            args_5.p(),
        ),
    )
}

pub unsafe fn make_node_external_macro_declaration(
    args: bool,
    args_2: Ptr<string>,
    mut args_3: Ptr<Identifier>,
    args_4: Ptr<OptionalStringBasicString>,
    args_5: Ptr<ParameterList>,
    mut args_6: Ptr<TypeExpression>,
    args_7: Ptr<LabelAndTypesVector>,
) -> Ptr<ExternalMacroDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<ExternalMacroDeclaration>(
        make_unique_external_macro_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3.p(),
            args_4,
            args_5,
            args_6.p(),
            args_7,
        ),
    )
}

pub unsafe fn make_node_external_runtime_declaration(
    args: bool,
    args_2: Ptr<Identifier>,
    args_3: Ptr<ParameterList>,
    mut args_4: Ptr<TypeExpression>,
) -> Ptr<ExternalRuntimeDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<ExternalRuntimeDeclaration>(
        make_unique_external_runtime_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4.p(),
        ),
    )
}

pub unsafe fn make_node_field_access_expression(
    args: Ptr<Expression>,
    args_2: Ptr<Identifier>,
) -> Ptr<FieldAccessExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_field_access_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_floating_point_literal_expression(args: f64) -> Ptr<FloatingPointLiteralExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_floating_point_literal_expression(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_goto_statement(
    args: Ptr<Identifier>,
    args_2: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<GotoStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<GotoStatement>(make_unique_with_args_source_position_ptr::<
        GotoStatement,
        _,
        _,
    >(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub unsafe fn make_node_identifier_str(args: Ptr<i8>) -> Ptr<Identifier> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<Identifier>(make_unique_identifier(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_identifier_string(args: Ptr<string>) -> Ptr<Identifier> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<Identifier>(
        make_unique_with_args_string_move::<Identifier>(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_identifier_expression_string(
    args: Ptr<vector<string, allocator<string>>>,
    mut args_2: Ptr<Identifier>,
) -> Ptr<IdentifierExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<IdentifierExpression>(
        make_unique_identifier_expression_string(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2.p(),
        ),
    )
}

pub unsafe fn make_node_identifier_expression_identifier(args: Ptr<Identifier>) -> Ptr<IdentifierExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<IdentifierExpression>(
        make_unique_identifier_expression_identifier(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_integer_literal_expression(args: IntegerLiteral) -> Ptr<IntegerLiteralExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_integer_literal_expression(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_logical_and_expression(
    args: Ptr<Expression>,
    args_2: Ptr<Expression>,
) -> Ptr<LogicalAndExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_logical_and_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_logical_or_expression(
    args: Ptr<Expression>,
    args_2: Ptr<Expression>,
) -> Ptr<LogicalOrExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_logical_or_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_precomputed_type_expression_type(args: Ptr<Type>) -> Ptr<PrecomputedTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_precomputed_type_expression(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_precomputed_type_expression_class_type(args: Ptr<ClassType>) -> Ptr<PrecomputedTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_precomputed_type_expression(make_unique_with_args_ptr_move(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_return_statement_expression_optional(
    args: optional_2<Ptr<Expression>>,
) -> Ptr<ReturnStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_return_statement(make_unique_with_args_move_source_position(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_return_statement_expression(args: Ptr<Expression>) -> Ptr<ReturnStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_return_statement(make_unique_return_statement_expression(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_return_statement_intrinsic_call_expression(
    args: Ptr<IntrinsicCallExpression>,
) -> Ptr<ReturnStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_return_statement(
        make_unique_return_statement_intrinsic_call_expression(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_specialization_declaration<T: Copy>(
    args: bool,
    args_2: Ptr<Identifier>,
    args_3: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    args_4: Ptr<ParameterList>,
    mut args_5: Ptr<TypeExpression>,
    args_6: Ptr<LabelAndTypesVector>,
    mut args_7: Ptr<T>,
) -> Ptr<SpecializationDeclaration>
where
    Ptr<SourcePosition>: MakeUniqueBool<T, Ptr<T>>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<SpecializationDeclaration>(
        <Ptr<SourcePosition> as MakeUniqueBool<T, Ptr<T>>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
            args_5.p(),
            args_6,
            args_7.p(),
        ),
    )
}

pub unsafe fn make_node_spread_expression(args: Ptr<Expression>) -> Ptr<SpreadExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_spread_expression(make_unique_with_args_move_source_position(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_statement_expression_block_statement(args: Ptr<BlockStatement>) -> Ptr<StatementExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_statement_expression(make_unique_with_args_ptr_move(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_statement_expression_statement(args: Ptr<Statement>) -> Ptr<StatementExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_statement_expression(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_string_literal_expression(args: Ptr<string>) -> Ptr<StringLiteralExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_string_literal_expression(make_unique_with_args_string_move(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
    ))
}

pub unsafe fn make_node_tail_call_statement(args: Ptr<CallExpression>) -> Ptr<TailCallStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_tail_call_statement(
        make_unique_with_args_move_source_position(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
        ),
    )
}

pub unsafe fn make_node_torque_builtin_declaration(
    args: bool,
    args_2: bool,
    args_3: Ptr<Identifier>,
    args_4: Ptr<ParameterList>,
    mut args_5: Ptr<TypeExpression>,
    mut args_6: bool,
    mut args_7: bool,
    args_8: Ptr<OptionalStringBasicString>,
    mut args_9: optional_2<Ptr<Statement>>,
) -> Ptr<TorqueBuiltinDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<TorqueBuiltinDeclaration>(
        make_unique_torque_builtin_declaration(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
            args_5.p(),
            args_6.p(),
            args_7.p(),
            args_8,
            args_9.p(),
        ),
    )
}

pub unsafe fn make_node_torque_macro_declaration<Args8: Copy>(
    args: bool,
    args_2: Ptr<Identifier>,
    args_3: Ptr<OptionalStringBasicString>,
    args_4: Ptr<ParameterList>,
    mut args_5: Ptr<TypeExpression>,
    args_6: Ptr<LabelAndTypesVector>,
    mut args_7: bool,
    mut args_8: bool,
    mut args_9: Args8,
) -> Ptr<TorqueMacroDeclaration>
where
    Ptr<SourcePosition>: MakeUniqueBoolString<Args8>,
{
    ContextualVariable::<CurrentAst, Ast>::get().add_node::<TorqueMacroDeclaration>(
        <Ptr<SourcePosition> as MakeUniqueBoolString<Args8>>::make_unique(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
            args_3,
            args_4,
            args_5.p(),
            args_6,
            args_7.p(),
            args_8.p(),
            args_9.p(),
        ),
    )
}

pub unsafe fn make_node_try_label_expression_expression(
    args: Ptr<Expression>,
    args_2: Ptr<TryHandler>,
) -> Ptr<TryLabelExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_try_label_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_try_label_expression_statement_expression(
    args: Ptr<StatementExpression>,
    args_2: Ptr<TryHandler>,
) -> Ptr<TryLabelExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_try_label_expression(make_unique_try_label_expression(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub unsafe fn make_node_type_alias_declaration(
    args: Ptr<Identifier>,
    args_2: Ptr<TypeExpression>,
) -> Ptr<TypeAliasDeclaration> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_type_alias_declaration(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_union_type_expression_basic_type_expression(
    args: Ptr<BasicTypeExpression>,
    args_2: Ptr<BasicTypeExpression>,
) -> Ptr<UnionTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_union_type_expression(make_unique_union_type_expression(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub unsafe fn make_node_union_type_expression_type_expression_basic_type_expression(
    args: Ptr<TypeExpression>,
    args_2: Ptr<BasicTypeExpression>,
) -> Ptr<UnionTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_union_type_expression(
        make_unique_with_args_source_position_ptr_2(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_union_type_expression_type_expression_type_expression(
    args: Ptr<TypeExpression>,
    args_2: Ptr<TypeExpression>,
) -> Ptr<UnionTypeExpression> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_union_type_expression(
        make_unique_with_args_source_position_ptr(
            ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            args,
            args_2,
        ),
    )
}

pub unsafe fn make_node_while_statement(args: Ptr<Expression>, args_2: Ptr<Statement>) -> Ptr<WhileStatement> {
    ContextualVariable::<CurrentAst, Ast>::get().add_node_while_statement(make_unique_with_args_source_position_ptr(
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        args,
        args_2,
    ))
}

pub trait MakeUniqueIdentifierExpression<_Args1, _Args2, T, U, _Tp, _Args3, _Args4>: Sized {
    unsafe fn make_unique(
        __args: Ptr<SourcePosition>,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: T,
        __args_5: U,
    ) -> unique_ptr<_Tp, default_delete<_Tp>>;
}

pub trait MakeUnique<T, _Args2, _Args3, _Tp, _Args1>: Sized {
    unsafe fn make_unique(
        __args: Ptr<SourcePosition>,
        __args_2: _Args1,
        __args_3: Ptr<_Args2>,
        __args_4: Ptr<_Args3>,
    ) -> unique_ptr<_Tp, default_delete<_Tp>>;
}

pub trait MakeUniqueBool<T, _Args7>: Sized {
    unsafe fn make_unique(
        __args: Ptr<SourcePosition>,
        __args_2: bool,
        __args_3: Ptr<Identifier>,
        __args_4: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
        __args_5: Ptr<ParameterList>,
        __args_6: Ptr<Ptr<TypeExpression>>,
        __args_7: Ptr<LabelAndTypesVector>,
        __args_8: Ptr<_Args7>,
    ) -> unique_ptr<SpecializationDeclaration, default_delete<SpecializationDeclaration>>;
}

pub trait MakeUniqueBoolString<_Args9>: Sized {
    unsafe fn make_unique(
        __args: Ptr<SourcePosition>,
        __args_2: bool,
        __args_3: Ptr<Identifier>,
        __args_4: Ptr<OptionalStringBasicString>,
        __args_5: Ptr<ParameterList>,
        __args_6: Ptr<Ptr<TypeExpression>>,
        __args_7: Ptr<LabelAndTypesVector>,
        __args_8: Ptr<bool>,
        __args_9: Ptr<bool>,
        __args_10: Ptr<_Args9>,
    ) -> unique_ptr<TorqueMacroDeclaration, default_delete<TorqueMacroDeclaration>>;
}

#[inline]
pub unsafe fn make_field_access_expression(object: Ptr<Expression>, field: Ptr<string>) -> Ptr<FieldAccessExpression> {
    make_node_field_access_expression(
        object,
        make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_move(field)).0)),
    )
}

#[inline]
pub unsafe fn make_identifier_expression_vector(
    namespace_qualification: Ptr<vector<string, allocator<string>>>,
    name: Ptr<string>,
    args: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
) -> Ptr<IdentifierExpression> {
    make_node_identifier::<IdentifierExpression>(
        Ptr::to(&mut rt::scoped(vector::new_move(namespace_qualification)).0),
        make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_move(name)).0)),
        Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
    )
}

#[inline]
pub unsafe fn make_identifier_expression(name: Ptr<string>) -> Ptr<IdentifierExpression> {
    make_identifier_expression_vector(
        Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        Ptr::to(&mut rt::scoped(string::new_move(name)).0),
        Ptr::to(&mut rt::scoped(vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::new()).0),
    )
}

#[inline]
pub unsafe fn make_call_expression(
    callee: Ptr<IdentifierExpression>,
    arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    labels: Ptr<NameVector>,
) -> Ptr<CallExpression> {
    make_node_ptr_vector::<CallExpression, _, _, _>(
        callee,
        Ptr::to(&mut rt::scoped(vector::new_move(arguments)).0),
        Ptr::to(&mut rt::scoped(NameVector::new_move(labels)).0),
    )
}

#[inline]
pub unsafe fn make_call_expression_string(
    callee: Ptr<string>,
    arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    labels: Ptr<NameVector>,
) -> Ptr<CallExpression> {
    make_call_expression(
        make_identifier_expression(Ptr::to(&mut rt::scoped(string::new_move(callee)).0)),
        Ptr::to(&mut rt::scoped(vector::new_move(arguments)).0),
        Ptr::to(&mut rt::scoped(NameVector::new_move(labels)).0),
    )
}

#[inline]
pub unsafe fn make_const_declaration_statement(
    name: Ptr<string>,
    initializer: Ptr<Expression>,
) -> Ptr<VarDeclarationStatement> {
    make_node::<VarDeclarationStatement, _, Ptr<Identifier>, _, _, optional_2<Ptr<TypeExpression>>, _>(
        /* const_qualified= */ true,
        make_node_identifier_string(Ptr::to(&mut rt::scoped(string::new_move(name)).0)),
        optional_2::<Ptr<TypeExpression>>::new(),
        initializer,
    )
}
