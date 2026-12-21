// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast.cc, src/ast/ast.h

use std::marker::PhantomData;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_extension::Extension;
use crate::lib::forward_list::{ForwardListAstRawString, ne};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::vector::vector;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12, BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_14,
    BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8,
    BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::base::bounds::is_in_range_node_type;
use crate::src::base::hashing::hash64;
use crate::src::base::hashmap::{DEFAULT_HASH_MAP_CAPACITY, HashEqualityThenKeyMatcher, TemplateHashMapImplLiteral};
use crate::src::base::logging::{check_eq, unreachable};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::pointer_with_payload::PointerWithPayload;
use crate::src::base::threaded_list::Next;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::common::globals::{
    AllocationHint, AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, LanguageMode, LookupHoistingMode, MAX_UINT32,
    NO_SOURCE_POSITION, RELAXED_LOAD, RELEASE_STORE, VariableKind, VariableMode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmiInternalizedString, Handle, HandleScope, Handle_2, direct_handle_tagged,
    direct_handle_tagged_local_isolate, handle,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::interpreter::prototype_assignment_sequence_builder::BuildValue;
use crate::src::numbers::conversions::{
    bigint_literal_isolate, bigint_literal_local_isolate, double_to_smi_integer, double_to_uint32_if_equal_to_self,
};
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, is_double_elements_kind, is_smi_or_object_elements_kind,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::function_kind::{FunctionKind, is_accessor_function, is_concise_method};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_uninitialized_hole_object};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::double_to_boolean;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{NewWithKind, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::get_more_general_elements_kind, src::objects::elements_kind::is_fast_elements_kind,
    src::objects::function_kind::is_resumable_function,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNode {
    pub position: i32,
    pub bit_field: u32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AstNodeNodeType {
    /// ,
    VariableDeclaration,
    /// ,
    FunctionDeclaration,
    /// ,
    DoWhileStatement,
    /// ,
    WhileStatement,
    /// ,
    ForStatement,
    /// ,
    ForInStatement,
    /// ,
    ForOfStatement,
    /// ,
    Block,
    /// ,
    SwitchStatement,
    /// ,
    ExpressionStatement,
    /// ,
    EmptyStatement,
    /// ,
    SloppyBlockFunctionStatement,
    /// ,
    IfStatement,
    /// ,
    ContinueStatement,
    /// ,
    BreakStatement,
    /// ,
    ReturnStatement,
    /// ,
    WithStatement,
    /// ,
    TryCatchStatement,
    /// ,
    TryFinallyStatement,
    /// ,
    DebuggerStatement,
    /// ,
    InitializeClassMembersStatement,
    /// ,
    InitializeClassStaticElementsStatement,
    /// ,
    AutoAccessorGetterBody,
    /// ,
    AutoAccessorSetterBody,
    /// ,
    RegExpLiteral,
    /// ,
    ObjectLiteral,
    /// ,
    ArrayLiteral,
    /// ,
    Assignment,
    /// ,
    Await,
    /// ,
    BinaryOperation,
    /// ,
    NaryOperation,
    /// ,
    Call,
    /// ,
    SuperCallForwardArgs,
    /// ,
    CallNew,
    /// ,
    CallRuntime,
    /// ,
    ClassLiteral,
    /// ,
    CompareOperation,
    /// ,
    CompoundAssignment,
    /// ,
    ConditionalChain,
    /// ,
    Conditional,
    /// ,
    CountOperation,
    /// ,
    EmptyParentheses,
    /// ,
    FunctionLiteral,
    /// ,
    GetTemplateObject,
    /// ,
    ImportCallExpression,
    /// ,
    Literal,
    /// ,
    NativeFunctionLiteral,
    /// ,
    OptionalChain,
    /// ,
    Property,
    /// ,
    Spread,
    /// ,
    SuperCallReference,
    /// ,
    SuperPropertyReference,
    /// ,
    TemplateLiteral,
    /// ,
    ThisExpression,
    /// ,
    Throw,
    /// ,
    UnaryOperation,
    /// ,
    VariableProxy,
    /// ,
    Yield,
    /// ,
    YieldStar,
    FailureExpression,
}

impl AstNodeNodeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::FailureExpression as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl AstNode {
    #[inline]
    pub unsafe fn node_type(self) -> AstNodeNodeType { <BitField<AstNodeNodeType, 0, 6>>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn position(self) -> i32 { self.position }

    #[inline]
    pub unsafe fn new(position: i32, type_: AstNodeNodeType) -> Self {
        Self { position, bit_field: <BitField<AstNodeNodeType, 0, 6>>::encode(type_) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: AstNode,
}

rt::derives!(Statement, base: AstNode);

impl Statement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNodeNodeType) -> Self { Self { base: AstNode::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: AstNode,
}

rt::derives!(Expression, base: AstNode);

impl Expression {
    /// True if either null literal or undefined literal.
    #[inline]
    pub unsafe fn is_null_or_undefined_literal(&self) -> bool { self.is_null_literal() || self.is_undefined_literal() }

    #[inline]
    pub unsafe fn is_pattern(&self) -> bool {
        const { assert!(AstNodeNodeType::ObjectLiteral as i32 + 1 == AstNodeNodeType::ArrayLiteral as i32) };
        is_in_range_node_type(self.node_type(), AstNodeNodeType::ObjectLiteral, AstNodeNodeType::ArrayLiteral)
    }

    #[inline]
    pub unsafe fn is_parenthesized(self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn mark_parenthesized(&self) {
        self.m().bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_6 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn clear_parenthesized(&self) {
        self.m().bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_6 },
        >(self.bit_field, false);
    }

    #[inline]
    // DCHECK(!is_parenthesized());
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: AstNode::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureExpression {
    pub base: Expression,
}

rt::derives!(FailureExpression, base: Expression);

impl FailureExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NO_SOURCE_POSITION, AstNodeNodeType::FailureExpression) }
    }
}

/// V8's notion of BreakableStatement does not correspond to the notion of
/// BreakableStatement in ECMAScript. In V8, the idea is that a
/// BreakableStatement is a statement that can be the target of a break
/// statement.
///
/// Since we don't want to track a list of labels for all kinds of statements, we
/// only declare switches, loops, and blocks as BreakableStatements.  This means
/// that we implement breaks targeting other statement forms as breaks targeting
/// a substatement thereof. For instance, in "foo: if (b) { f(); break foo; }" we
/// pretend that foo is the label of the inner block. That's okay because one
/// can't observe the difference.
/// TODO(verwaest): Reconsider this optimization now that the tracking of labels
/// is done at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableStatement {
    pub base: Statement,
}

rt::derives!(BreakableStatement, base: Statement);

impl BreakableStatement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNodeNodeType) -> Self { Self { base: Statement::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: BreakableStatement,
    pub statements: ZoneList<Ptr<Statement>>,
    pub scope: Ptr<Scope>,
}

rt::derives!(Block, base: BreakableStatement);

impl Block {
    #[inline]
    pub unsafe fn statements(&self) -> Ptr<ZoneList<Ptr<Statement>>> { self.statements.p() }

    #[inline]
    pub unsafe fn ignore_completion_value(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_breakable(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_initialization_block_for_parameters(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    #[inline]
    pub unsafe fn set_scope(&self, scope: Ptr<Scope>) { self.m().scope = scope; }

    #[inline]
    pub unsafe fn initialize_statements(&self, statements: Ptr<ScopedList<Ptr<Statement>>>, zone: Ptr<Zone>) {
        // DCHECK_EQ(0, statements.length());
        self.statements.assign_move(Ptr::to(&mut ZoneList::with_other_vector(statements.to_const_vector(), zone)));
    }

    #[inline]
    pub unsafe fn with_zone(
        zone: Ptr<Zone>,
        capacity: i32,
        ignore_completion_value: bool,
        is_breakable: bool,
        is_initialization_block_for_parameters: bool,
    ) -> Self {
        let mut this = Self {
            base: BreakableStatement::new(NO_SOURCE_POSITION, AstNodeNodeType::Block),
            statements: ZoneList::new(capacity, zone),
            scope: Ptr::null(),
        };
        this.bit_field |= <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(ignore_completion_value)
            | <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(is_breakable)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(is_initialization_block_for_parameters);
        this
    }

    #[inline]
    pub unsafe fn new(
        ignore_completion_value: bool,
        is_breakable: bool,
        is_initialization_block_for_parameters: bool,
    ) -> Self {
        Self::with_zone(Ptr::null(), 0, ignore_completion_value, is_breakable, is_initialization_block_for_parameters)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
    pub var: Ptr<Variable>,
    pub next: Ptr<Declaration>,
}

rt::derives!(Declaration, base: AstNode);

impl Declaration {
    #[inline]
    pub unsafe fn var(&self) -> Ptr<Variable> { self.var }

    #[inline]
    pub unsafe fn set_var(&self, var: Ptr<Variable>) { self.m().var = var; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self { base: AstNode::new(pos, type_), var: Ptr::null(), next: Ptr::null() }
    }

    /// Declarations list threaded through the declarations.
    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Declaration,
}

rt::derives!(VariableDeclaration, base: Declaration);

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new(pos: i32, is_nested: bool) -> Self {
        let mut this = Self { base: Declaration::new(pos, AstNodeNodeType::VariableDeclaration) };
        this.bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_6 },
        >(this.bit_field, is_nested);
        this
    }
}

/// For var declarations that appear in a block scope.
/// Only distinguished from VariableDeclaration during Scope analysis,
/// so it doesn't get its own NodeType.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedVariableDeclaration {
    pub base: VariableDeclaration,
    /// Nested scope from which the declaration originated.
    pub scope: Ptr<Scope>,
}

rt::derives!(NestedVariableDeclaration, base: VariableDeclaration);

impl NestedVariableDeclaration {
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    #[inline]
    pub unsafe fn new(scope: Ptr<Scope>, pos: i32) -> Self { Self { base: VariableDeclaration::new(pos, true), scope } }
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn as_nested(&self) -> Ptr<NestedVariableDeclaration> {
        if <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.bit_field) {
            self.p().cast()
        } else {
            Ptr::null()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base: Declaration,
    pub fun: Ptr<FunctionLiteral>,
}

rt::derives!(FunctionDeclaration, base: Declaration);

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn fun(&self) -> Ptr<FunctionLiteral> { self.fun }

    #[inline]
    pub unsafe fn new(fun: Ptr<FunctionLiteral>, pos: i32) -> Self {
        Self { base: Declaration::new(pos, AstNodeNodeType::FunctionDeclaration), fun }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatement {
    pub base: BreakableStatement,
    pub body: Ptr<Statement>,
}

rt::derives!(IterationStatement, base: BreakableStatement);

impl IterationStatement {
    #[inline]
    pub unsafe fn body(self) -> Ptr<Statement> { self.body }

    #[inline]
    pub unsafe fn set_body(&self, s: Ptr<Statement>) { self.m().body = s; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self { base: BreakableStatement::new(pos, type_), body: Ptr::null() }
    }

    #[inline]
    pub unsafe fn initialize(&self, body: Ptr<Statement>) { self.m().body = body; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: IterationStatement,
    pub cond: Ptr<Expression>,
}

rt::derives!(DoWhileStatement, base: IterationStatement);

impl DoWhileStatement {
    #[inline]
    pub unsafe fn initialize(&self, cond: Ptr<Expression>, body: Ptr<Statement>) {
        IterationStatement::initialize(self, body);
        self.m().cond = cond;
    }

    #[inline]
    pub unsafe fn cond(&self) -> Ptr<Expression> { self.cond }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self { base: IterationStatement::new(pos, AstNodeNodeType::DoWhileStatement), cond: Ptr::null() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: IterationStatement,
    pub cond: Ptr<Expression>,
}

rt::derives!(WhileStatement, base: IterationStatement);

impl WhileStatement {
    #[inline]
    pub unsafe fn initialize(&self, cond: Ptr<Expression>, body: Ptr<Statement>) {
        IterationStatement::initialize(self, body);
        self.m().cond = cond;
    }

    #[inline]
    pub unsafe fn cond(&self) -> Ptr<Expression> { self.cond }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self { base: IterationStatement::new(pos, AstNodeNodeType::WhileStatement), cond: Ptr::null() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: IterationStatement,
    pub init: Ptr<Statement>,
    pub cond: Ptr<Expression>,
    pub next: Ptr<Statement>,
}

rt::derives!(ForStatement, base: IterationStatement);

impl ForStatement {
    #[inline]
    pub unsafe fn initialize(
        &self,
        init: Ptr<Statement>,
        cond: Ptr<Expression>,
        next: Ptr<Statement>,
        body: Ptr<Statement>,
    ) {
        IterationStatement::initialize(self, body);
        self.m().init = init;
        self.m().cond = cond;
        self.m().next = next;
    }

    #[inline]
    pub unsafe fn init(&self) -> Ptr<Statement> { self.init }

    #[inline]
    pub unsafe fn cond(&self) -> Ptr<Expression> { self.cond }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Statement> { self.next }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNodeNodeType::ForStatement),
            init: Ptr::null(),
            cond: Ptr::null(),
            next: Ptr::null(),
        }
    }
}

/// Shared class for for-in and for-of statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachStatement {
    pub base: IterationStatement,
    pub each: Ptr<Expression>,
    pub subject: Ptr<Expression>,
    pub subject_scope: Ptr<Scope>,
}

rt::derives!(ForEachStatement, base: IterationStatement);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VisitMode {
    /// for (each in subject) body;
    ENUMERATE,
    /// for (each of subject) body;
    ITERATE,
}

impl ForEachStatement {
    #[inline]
    pub unsafe fn visit_mode_string(mode: VisitMode) -> Ptr<i8> {
        (if matches!(mode, VisitMode::ITERATE) {
            Ptr::new(rt::literal(b"for-of\0"))
        } else {
            Ptr::new(rt::literal(b"for-in\0"))
        })
        .cast()
    }

    #[inline]
    pub unsafe fn initialize(
        &self,
        each: Ptr<Expression>,
        subject: Ptr<Expression>,
        body: Ptr<Statement>,
        subject_scope: Ptr<Scope>,
    ) {
        IterationStatement::initialize(self, body);
        self.m().each = each;
        self.m().subject = subject;
        self.m().subject_scope = subject_scope;
    }

    #[inline]
    pub unsafe fn each(&self) -> Ptr<Expression> { self.each }

    #[inline]
    pub unsafe fn subject(&self) -> Ptr<Expression> { self.subject }

    /// The parser wraps the `subject` expression into a hidden block scope
    /// in some cases. Otherwise the debugger gets confused when pausing in the
    /// `subject` expression.
    #[inline]
    pub unsafe fn subject_scope(&self) -> Ptr<Scope> { self.subject_scope }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self {
            base: IterationStatement::new(pos, type_),
            each: Ptr::null(),
            subject: Ptr::null(),
            subject_scope: Ptr::null(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStatement {
    pub base: ForEachStatement,
}

rt::derives!(ForInStatement, base: ForEachStatement);

impl ForInStatement {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: ForEachStatement::new(pos, AstNodeNodeType::ForInStatement) } }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IteratorType {
    Normal,
    Async,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfStatement {
    pub base: ForEachStatement,
    pub type_: IteratorType,
}

rt::derives!(ForOfStatement, base: ForEachStatement);

impl ForOfStatement {
    #[inline]
    pub unsafe fn type_(&self) -> IteratorType { self.type_ }

    #[inline]
    pub unsafe fn new(pos: i32, type_: IteratorType) -> Self {
        Self { base: ForEachStatement::new(pos, AstNodeNodeType::ForOfStatement), type_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: Ptr<Expression>,
}

rt::derives!(ExpressionStatement, base: Statement);

impl ExpressionStatement {
    #[inline]
    pub unsafe fn set_expression(&self, e: Ptr<Expression>) { self.m().expression = e; }

    #[inline]
    pub unsafe fn expression(self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::ExpressionStatement), expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatement {
    pub base: Statement,
}

rt::derives!(JumpStatement, base: Statement);

impl JumpStatement {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: Statement::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: JumpStatement,
    pub target: Ptr<IterationStatement>,
}

rt::derives!(ContinueStatement, base: JumpStatement);

impl ContinueStatement {
    #[inline]
    pub unsafe fn target(self) -> Ptr<IterationStatement> { self.target }

    #[inline]
    pub unsafe fn new(target: Ptr<IterationStatement>, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNodeNodeType::ContinueStatement), target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: JumpStatement,
    pub target: Ptr<BreakableStatement>,
}

rt::derives!(BreakStatement, base: JumpStatement);

impl BreakStatement {
    #[inline]
    pub unsafe fn target(self) -> Ptr<BreakableStatement> { self.target }

    #[inline]
    pub unsafe fn new(target: Ptr<BreakableStatement>, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNodeNodeType::BreakStatement), target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: JumpStatement,
    pub expression: Ptr<Expression>,
    pub end_position: i32,
}

rt::derives!(ReturnStatement, base: JumpStatement);
const _: () = assert!(ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION == NO_SOURCE_POSITION - 1);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReturnStatementType {
    Normal,
    AsyncReturn,
    SyntheticAsyncReturn,
}

impl ReturnStatementType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::SyntheticAsyncReturn as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ReturnStatement {
    #[inline]
    pub unsafe fn expression(&self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn type_(&self) -> ReturnStatementType { <BitField<ReturnStatementType, 6, 2>>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn is_async_return(&self) -> bool { !matches!(self.type_(), ReturnStatementType::Normal) }

    #[inline]
    pub unsafe fn is_synthetic_async_return(&self) -> bool {
        matches!(self.type_(), ReturnStatementType::SyntheticAsyncReturn)
    }

    /// This constant is used to indicate that the return position
    /// from the FunctionLiteral should be used when emitting code.
    pub const FUNCTION_LITERAL_RETURN_POSITION: i32 = -2;

    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.end_position }

    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, type_: ReturnStatementType, pos: i32, end_position: i32) -> Self {
        let mut this =
            Self { base: JumpStatement::new(pos, AstNodeNodeType::ReturnStatement), expression, end_position };
        this.bit_field |= <BitField<ReturnStatementType, 6, 2>>::encode(type_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStatement {
    pub base: Statement,
    pub scope: Ptr<Scope>,
    pub expression: Ptr<Expression>,
    pub statement: Ptr<Statement>,
}

rt::derives!(WithStatement, base: Statement);

impl WithStatement {
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    #[inline]
    pub unsafe fn expression(&self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn statement(&self) -> Ptr<Statement> { self.statement }

    #[inline]
    pub unsafe fn set_statement(&self, s: Ptr<Statement>) { self.m().statement = s; }

    #[inline]
    pub unsafe fn new(scope: Ptr<Scope>, expression: Ptr<Expression>, statement: Ptr<Statement>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::WithStatement), scope, expression, statement }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClause {
    pub label: Ptr<Expression>,
    pub statements: ZoneList<Ptr<Statement>>,
}

impl CaseClause {
    #[inline]
    pub unsafe fn is_default(&self) -> bool { self.label.is_null() }

    #[inline]
    // DCHECK(!is_default());
    pub unsafe fn label(&self) -> Ptr<Expression> { self.label }

    #[inline]
    pub unsafe fn statements(&self) -> Ptr<ZoneList<Ptr<Statement>>> { self.statements.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: BreakableStatement,
    pub tag: Ptr<Expression>,
    pub cases: ZoneList<Ptr<CaseClause>>,
}

rt::derives!(SwitchStatement, base: BreakableStatement);

impl SwitchStatement {
    #[inline]
    pub unsafe fn tag(&self) -> Ptr<Expression> { self.tag }

    #[inline]
    pub unsafe fn set_tag(&self, t: Ptr<Expression>) { self.m().tag = t; }

    #[inline]
    pub unsafe fn cases(&self) -> Ptr<ZoneList<Ptr<CaseClause>>> { self.cases.p() }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, tag: Ptr<Expression>, pos: i32) -> Self {
        Self {
            base: BreakableStatement::new(pos, AstNodeNodeType::SwitchStatement),
            tag,
            cases: ZoneList::new(4, zone),
        }
    }
}

/// If-statements always have non-null references to their then- and
/// else-parts. When parsing if-statements with no explicit else-part,
/// the parser implicitly creates an empty statement. Use the
/// HasThenStatement() and has_else_statement() functions to check if a
/// given if-statement has a then- or an else-part containing code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub condition: Ptr<Expression>,
    pub then_statement: Ptr<Statement>,
    pub else_statement: Ptr<Statement>,
}

rt::derives!(IfStatement, base: Statement);

impl IfStatement {
    #[inline]
    pub unsafe fn has_else_statement(&self) -> bool { !self.else_statement.is_empty_statement() }

    #[inline]
    pub unsafe fn condition(&self) -> Ptr<Expression> { self.condition }

    #[inline]
    pub unsafe fn then_statement(&self) -> Ptr<Statement> { self.then_statement }

    #[inline]
    pub unsafe fn else_statement(&self) -> Ptr<Statement> { self.else_statement }

    #[inline]
    pub unsafe fn set_then_statement(&self, s: Ptr<Statement>) { self.m().then_statement = s; }

    #[inline]
    pub unsafe fn set_else_statement(&self, s: Ptr<Statement>) { self.m().else_statement = s; }

    #[inline]
    pub unsafe fn new(
        condition: Ptr<Expression>,
        then_statement: Ptr<Statement>,
        else_statement: Ptr<Statement>,
        pos: i32,
    ) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::IfStatement), condition, then_statement, else_statement }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub try_block: Ptr<Block>,
}

rt::derives!(TryStatement, base: Statement);

impl TryStatement {
    #[inline]
    pub unsafe fn try_block(self) -> Ptr<Block> { self.try_block }

    #[inline]
    pub unsafe fn set_try_block(&self, b: Ptr<Block>) { self.m().try_block = b; }

    #[inline]
    pub unsafe fn new(try_block: Ptr<Block>, pos: i32, type_: AstNodeNodeType) -> Self {
        Self { base: Statement::new(pos, type_), try_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatement {
    pub base: TryStatement,
    pub scope: Ptr<Scope>,
    pub catch_block: Ptr<Block>,
    pub catch_prediction: CatchPrediction,
}

rt::derives!(TryCatchStatement, base: TryStatement);

impl TryCatchStatement {
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    #[inline]
    pub unsafe fn catch_block(&self) -> Ptr<Block> { self.catch_block }

    #[inline]
    pub unsafe fn set_catch_block(&self, b: Ptr<Block>) { self.m().catch_block = b; }

    /// Prediction of whether exceptions thrown into the handler for this try block
    /// will be caught.
    ///
    /// BytecodeGenerator tracks the state of catch prediction, which can change
    /// with each TryCatchStatement encountered. The tracked catch prediction is
    /// later compiled into the code's handler table. The runtime uses this
    /// information to implement a feature that notifies the debugger when an
    /// uncaught exception is thrown, _before_ the exception propagates to the top.
    ///
    /// If this try/catch statement is meant to rethrow (HandlerTable::UNCAUGHT),
    /// the catch prediction value is set to the same value as the surrounding
    /// catch prediction.
    ///
    /// Since it's generally undecidable whether an exception will be caught, our
    /// prediction is only an approximation.
    /// ---------------------------------------------------------------------------
    #[inline]
    pub unsafe fn get_catch_prediction(&self, outer_catch_prediction: CatchPrediction) -> CatchPrediction {
        if matches!(self.catch_prediction, CatchPrediction::UNCAUGHT) {
            return outer_catch_prediction;
        }
        self.catch_prediction
    }

    /// Indicates whether or not code should be generated to clear the pending
    /// exception. The exception is cleared for cases where the exception
    /// is not guaranteed to be rethrown, indicated by the value
    /// HandlerTable::UNCAUGHT. If both the current and surrounding catch handler's
    /// are predicted uncaught, the exception is not cleared.
    ///
    /// If this handler is not going to simply rethrow the exception, this method
    /// indicates that the isolate's exception message should be cleared
    /// before executing the catch_block.
    /// In the normal use case, this flag is always on because the message object
    /// is not needed anymore when entering the catch block and should not be
    /// kept alive.
    /// The use case where the flag is off is when the catch block is guaranteed
    /// to rethrow the caught exception (using %ReThrow), which reuses the
    /// pending message instead of generating a new one.
    /// (When the catch block doesn't rethrow but is guaranteed to perform an
    /// ordinary throw, not clearing the old message is safe but not very
    /// useful.)
    ///
    /// For scripts in repl mode there is exactly one catch block with
    /// UNCAUGHT_ASYNC_AWAIT prediction. This catch block needs to preserve
    /// the exception so it can be reused later by the inspector.
    #[inline]
    pub unsafe fn should_clear_exception(&self, outer_catch_prediction: CatchPrediction) -> bool {
        if matches!(self.catch_prediction, CatchPrediction::UNCAUGHT_ASYNC_AWAIT) {
            rt::dcheck!(matches!(outer_catch_prediction, CatchPrediction::UNCAUGHT));
            return false;
        }
        !matches!(self.catch_prediction, CatchPrediction::UNCAUGHT)
            || !matches!(outer_catch_prediction, CatchPrediction::UNCAUGHT)
    }

    #[inline]
    pub unsafe fn is_try_catch_for_async(&self) -> bool {
        matches!(self.catch_prediction, CatchPrediction::ASYNC_AWAIT)
    }

    #[inline]
    pub unsafe fn new(
        try_block: Ptr<Block>,
        scope: Ptr<Scope>,
        catch_block: Ptr<Block>,
        catch_prediction: CatchPrediction,
        pos: i32,
    ) -> Self {
        Self {
            base: TryStatement::new(try_block, pos, AstNodeNodeType::TryCatchStatement),
            scope,
            catch_block,
            catch_prediction,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatement {
    pub base: TryStatement,
    pub finally_block: Ptr<Block>,
}

rt::derives!(TryFinallyStatement, base: TryStatement);

impl TryFinallyStatement {
    #[inline]
    pub unsafe fn finally_block(&self) -> Ptr<Block> { self.finally_block }

    #[inline]
    pub unsafe fn set_finally_block(&self, b: Ptr<Block>) { self.m().finally_block = b; }

    #[inline]
    pub unsafe fn new(try_block: Ptr<Block>, finally_block: Ptr<Block>, pos: i32) -> Self {
        Self { base: TryStatement::new(try_block, pos, AstNodeNodeType::TryFinallyStatement), finally_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerStatement {
    pub base: Statement,
}

rt::derives!(DebuggerStatement, base: Statement);

impl DebuggerStatement {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Statement::new(pos, AstNodeNodeType::DebuggerStatement) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

rt::derives!(EmptyStatement, base: Statement);

impl EmptyStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NO_SOURCE_POSITION, AstNodeNodeType::EmptyStatement) } }
}

/// Delegates to another statement, which may be overwritten.
/// This was introduced to implement ES2015 Annex B3.3 for conditionally making
/// sloppy-mode block-scoped functions have a var binding, which is changed
/// from one statement to another during parsing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyBlockFunctionStatement {
    pub base: Statement,
    pub var: Ptr<Variable>,
    pub statement: Ptr<Statement>,
    pub next: Ptr<SloppyBlockFunctionStatement>,
}

rt::derives!(SloppyBlockFunctionStatement, base: Statement);

impl SloppyBlockFunctionStatement {
    #[inline]
    pub unsafe fn statement(&self) -> Ptr<Statement> { self.statement }

    #[inline]
    pub unsafe fn set_statement(&self, statement: Ptr<Statement>) { self.m().statement = statement; }

    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.var.scope() }

    #[inline]
    pub unsafe fn var(&self) -> Ptr<Variable> { self.var }

    #[inline]
    pub unsafe fn init(&self) -> TokenValue {
        <BitField<TokenValue, 6, 8>>::decode::<{ <BitField<TokenValue, 6, 8>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_6 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<AstRawString> { self.var.raw_name() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }

    #[inline]
    pub unsafe fn new(pos: i32, var: Ptr<Variable>, init: TokenValue, statement: Ptr<Statement>) -> Self {
        let mut this = Self {
            base: Statement::new(pos, AstNodeNodeType::SloppyBlockFunctionStatement),
            var,
            statement,
            next: Ptr::null(),
        };
        this.bit_field = <BitField<TokenValue, 6, 8>>::update::<
            { <BitField<TokenValue, 6, 8>>::MASK_TOKEN_VALUE },
            0,
            { BIT_FIELD_SHIFT_6 },
        >(this.bit_field, init);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Literal {
    pub base: Expression,
    pub string: Ptr<AstRawString>,
}

impl Literal {
    #[inline(always)]
    pub unsafe fn cons_string(&self) -> Ptr<Ptr<AstConsString>> {
        Ptr::new(&raw const self.string as *mut Ptr<AstConsString>)
    }

    #[inline(always)]
    pub unsafe fn smi(&self) -> Ptr<i32> { Ptr::new(&raw const self.string as *mut i32) }

    #[inline(always)]
    pub unsafe fn number(&self) -> Ptr<f64> { Ptr::new(&raw const self.string as *mut f64) }

    #[inline(always)]
    pub unsafe fn bigint(&self) -> Ptr<AstBigInt> { Ptr::new(&raw const self.string as *mut AstBigInt) }

    #[inline(always)]
    pub unsafe fn boolean(&self) -> Ptr<bool> { Ptr::new(&raw const self.string as *mut bool) }
}

rt::derives!(Literal, base: Expression);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiteralType {
    Smi,
    HeapNumber,
    BigInt,
    String,
    ConsString,
    Boolean,
    Undefined,
    Null,
    TheHole,
}

impl LiteralType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::TheHole as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Literal {
    #[inline]
    pub unsafe fn type_(self) -> LiteralType { <BitField<LiteralType, 7, 4>>::decode(self.bit_field) }

    #[inline]
    // DCHECK(is_property_name());
    pub unsafe fn as_raw_property_name(&self) -> Ptr<AstRawString> { self.string }

    #[inline]
    // DCHECK_EQ(kSmi, type());
    pub unsafe fn as_smi_literal(self) -> TaggedSmi { Smi::from_int(*self.smi()) }

    #[inline]
    // DCHECK_EQ(kBoolean, type());
    pub unsafe fn as_boolean_literal(self) -> bool { *self.boolean() }

    /// Returns true if literal represents a Number.
    #[inline]
    pub unsafe fn is_number(self) -> bool {
        matches!(self.type_(), LiteralType::HeapNumber) || matches!(self.type_(), LiteralType::Smi)
    }

    #[inline]
    pub unsafe fn as_number(self) -> f64 {
        rt::dcheck!(self.is_number());
        match self.type_() {
            LiteralType::Smi => *self.smi() as f64,
            LiteralType::HeapNumber => *self.number(),
            _ => unreachable!(),
        }
    }

    #[inline]
    // DCHECK_EQ(type(), kBigInt);
    pub unsafe fn as_bigint(self) -> AstBigInt { *self.bigint() }

    #[inline]
    pub unsafe fn is_raw_string(self) -> bool { matches!(self.type_(), LiteralType::String) }

    #[inline]
    // DCHECK_EQ(type(), kString);
    pub unsafe fn as_raw_string(&self) -> Ptr<AstRawString> { self.string }

    #[inline]
    // DCHECK_EQ(type(), kConsString);
    pub unsafe fn as_cons_string(&self) -> Ptr<AstConsString> { *self.cons_string() }

    #[inline]
    pub unsafe fn to_boolean_is_false(&self) -> bool { !self.to_boolean_is_true() }

    pub unsafe fn match_plain(p0: *mut rt::c_void, p1: *mut rt::c_void) -> bool {
        Self::match_(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new(smi: i32, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        *this.smi().m() = smi;
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::Smi);
        this
    }

    #[inline]
    pub unsafe fn with_number(number: f64, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        *this.number().m() = number;
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::HeapNumber);
        this
    }

    #[inline]
    pub unsafe fn with_bigint(bigint: AstBigInt, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        *this.bigint().m() = bigint;
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::BigInt);
        this
    }

    #[inline]
    pub unsafe fn with_string(string: Ptr<AstRawString>, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string };
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::String);
        this
    }

    #[inline]
    pub unsafe fn with_string_ast_cons_string(string: Ptr<AstConsString>, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        *this.cons_string().m() = string;
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::ConsString);
        this
    }

    #[inline]
    pub unsafe fn with_boolean(boolean: bool, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        *this.boolean().m() = boolean;
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, LiteralType::Boolean);
        this
    }

    #[inline]
    pub unsafe fn with_type(type_: LiteralType, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string: Ptr::null() };
        rt::dcheck!(matches!(type_, LiteralType::Null | LiteralType::Undefined | LiteralType::TheHole));
        this.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.bit_field, type_);
        this
    }
}

/// Base class for literals that need space in the type feedback vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedLiteral {
    pub base: Expression,
}

rt::derives!(MaterializedLiteral, base: Expression);

impl MaterializedLiteral {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: Expression::new(pos, type_) } }
}

/// Node for capturing a regexp literal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: MaterializedLiteral,
    pub flags: i32,
    pub pattern: Ptr<AstRawString>,
}

rt::derives!(RegExpLiteral, base: MaterializedLiteral);

impl RegExpLiteral {
    #[inline]
    pub unsafe fn pattern(&self) -> DirectHandle<InternalizedString> {
        DirectHandle::from_handle(self.pattern.string())
    }

    #[inline]
    pub unsafe fn raw_pattern(&self) -> Ptr<AstRawString> { self.pattern }

    #[inline]
    pub unsafe fn flags(&self) -> i32 { self.flags }

    #[inline]
    pub unsafe fn new(pattern: Ptr<AstRawString>, flags: i32, pos: i32) -> Self {
        Self { base: MaterializedLiteral::new(pos, AstNodeNodeType::RegExpLiteral), flags, pattern }
    }
}

/// Base class for Array and Object literals
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateLiteral {
    pub base: MaterializedLiteral,
}

rt::derives!(AggregateLiteral, base: MaterializedLiteral);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AggregateLiteralFlags {
    NoFlags = 0,
    IsShallow = 1,
    DisableAllocationSiteTracking = 1 << 1,
    NeedsInitialAllocationSite = 1 << 2,
}

impl AggregateLiteral {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: MaterializedLiteral::new(pos, type_) } }
}

/// Base class for build literal boilerplate, providing common code for handling
/// nested subliterals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralBoilerplateBuilder {
    pub bit_field: u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DepthKind {
    Uninitialized,
    Shallow,
    NotShallow,
}

impl DepthKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NotShallow as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn is_initialized(self) -> bool {
        !matches!(<BitField<DepthKind, 0, 2>>::decode(self.bit_field), DepthKind::Uninitialized)
    }

    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn depth(self) -> DepthKind { <BitField<DepthKind, 0, 2>>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn is_shallow(self) -> bool { matches!(self.depth(), DepthKind::Shallow) }

    #[inline]
    pub unsafe fn needs_initial_allocation_site(self) -> bool {
        <BitField<bool, 2, 1>>::decode::<{ <BitField<bool, 2, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn compute_flags(self) -> i32 {
        let mut flags = AggregateLiteralFlags::NoFlags as i32;
        if self.is_shallow() {
            flags |= AggregateLiteralFlags::IsShallow as i32;
        }
        if self.needs_initial_allocation_site() {
            flags |= AggregateLiteralFlags::NeedsInitialAllocationSite as i32;
        }
        flags
    }

    /// An AggregateLiteral is simple if the values consist of only
    /// constants and simple object and array literals.
    #[inline]
    pub unsafe fn is_simple(self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn boilerplate_descriptor_kind(self) -> ElementsKind {
        <BitField<ElementsKind, 4, 3>>::decode::<
            { <BitField<ElementsKind, 4, 3>>::MASK_ELEMENTS_KIND },
            { BIT_FIELD_SHIFT_4 },
        >(self.bit_field)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bit_field: <BitField<DepthKind, 0, 2>>::encode(DepthKind::Uninitialized)
                | <BitField<bool, 2, 1>>::encode::<{ BIT_FIELD_SHIFT_2 }>(false)
                | <BitField<bool, 3, 1>>::encode::<{ BIT_FIELD_SHIFT_3 }>(false)
                | <BitField<ElementsKind, 4, 3>>::encode::<{ BIT_FIELD_SHIFT_4 }>(
                    ElementsKind::FIRST_FAST_ELEMENTS_KIND,
                ),
        }
    }

    #[inline]
    pub unsafe fn set_is_simple(&self, is_simple: bool) {
        self.m().bit_field = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_3 },
        >(self.bit_field, is_simple);
    }

    #[inline]
    pub unsafe fn set_boilerplate_descriptor_kind(&self, kind: ElementsKind) {
        rt::dcheck!(is_fast_elements_kind(kind));
        self.m().bit_field = <BitField<ElementsKind, 4, 3>>::update::<
            { <BitField<ElementsKind, 4, 3>>::MASK_ELEMENTS_KIND },
            0,
            { BIT_FIELD_SHIFT_4 },
        >(self.bit_field, kind);
    }

    #[inline]
    pub unsafe fn set_depth(&self, depth: DepthKind) {
        rt::dcheck!(!self.is_initialized());
        self.m().bit_field = <BitField<DepthKind, 0, 2>>::update::<
            { <BitField<DepthKind, 0, 2>>::MASK_DEPTH_KIND },
            0,
            0,
        >(self.bit_field, depth);
    }

    #[inline]
    pub unsafe fn set_needs_initial_allocation_site(&self, required: bool) {
        self.m().bit_field = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_2 },
        >(self.bit_field, required);
    }
}

/// Common supertype for ObjectLiteralProperty and ClassLiteralProperty
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralProperty {
    pub key_and_is_computed_name: PointerWithPayload<Expression, bool, 1>,
    pub value: Ptr<Expression>,
}

impl LiteralProperty {
    #[inline]
    pub unsafe fn key(self) -> Ptr<Expression> {
        self.key_and_is_computed_name
            .get_pointer::<Expression, { PointerWithPayload::<Expression, bool, 1>::POINTER_MASK }>()
    }

    #[inline]
    pub unsafe fn value(self) -> Ptr<Expression> { self.value }

    #[inline]
    pub unsafe fn is_computed_name(self) -> bool { self.key_and_is_computed_name.get_payload() }

    #[inline]
    pub unsafe fn new(key: Ptr<Expression>, value: Ptr<Expression>, is_computed_name: bool) -> Self {
        Self { key_and_is_computed_name: PointerWithPayload::with_pointer_and_payload(key, is_computed_name), value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralProperty {
    pub base: LiteralProperty,
    pub kind: ObjectLiteralPropertyKind,
    pub emit_store: bool,
    pub is_first_instance_of_key: bool,
    pub is_complementary_accessor_candidate: bool,
    pub value_index: i32,
}

rt::derives!(ObjectLiteralProperty, base: LiteralProperty);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectLiteralPropertyKind {
    CONSTANT,
    COMPUTED,
    MATERIALIZED_LITERAL,
    GETTER,
    SETTER,
    PROTOTYPE,
    SPREAD,
}

impl ObjectLiteralProperty {
    #[inline]
    pub unsafe fn kind(&self) -> ObjectLiteralPropertyKind { self.kind }

    /// For the first instance of a property name in an object literal (by
    /// insertion order), this is the index of the last instance. The last
    /// instance is the one that provides the value actually serialized into the
    /// boilerplate.
    #[inline]
    pub unsafe fn set_last_instance_index(&self, index: i32) {
        rt::dcheck!(self.is_first_instance_of_key());
        self.m().value_index = index;
    }

    #[inline]
    // DCHECK(is_first_instance_of_key());
    pub unsafe fn last_instance_index(&self) -> i32 { self.value_index }

    #[inline]
    pub unsafe fn set_is_first_instance_of_key(&self, is_first: bool) { self.m().is_first_instance_of_key = is_first; }

    #[inline]
    pub unsafe fn is_first_instance_of_key(&self) -> bool { self.is_first_instance_of_key }

    /// For an instance of a property name in an object literal, this indicates
    /// whether the last instance of this property name is an accessor that can
    /// still be paired with a complementary accessor earlier in the object
    /// literal.
    #[inline]
    pub unsafe fn set_is_complementary_accessor_candidate(&self, is_candidate: bool) {
        rt::dcheck!(
            !is_candidate
                || matches!(self.kind(), ObjectLiteralPropertyKind::GETTER)
                || matches!(self.kind(), ObjectLiteralPropertyKind::SETTER)
        );
        self.m().is_complementary_accessor_candidate = is_candidate;
    }

    #[inline]
    pub unsafe fn is_complementary_accessor_candidate(&self) -> bool { self.is_complementary_accessor_candidate }

    #[inline]
    pub unsafe fn is_null_prototype(&self) -> bool { self.is_prototype() && self.value().is_null_literal() }

    #[inline]
    pub unsafe fn is_prototype(&self) -> bool { matches!(self.kind(), ObjectLiteralPropertyKind::PROTOTYPE) }
}

/// class for build object boilerplate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub properties: Ptr<ZoneList<Ptr<ObjectLiteralProperty>>>,
    pub boilerplate_properties: u32,
    pub boilerplate_description: Handle_2<ObjectBoilerplateDescription>,
}

rt::derives!(ObjectLiteralBoilerplateBuilder, base: LiteralBoilerplateBuilder);

impl ObjectLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(
        properties: Ptr<ZoneList<Ptr<ObjectLiteralProperty>>>,
        boilerplate_properties: u32,
        has_rest_property: bool,
    ) -> Self {
        let mut this = Self {
            base: LiteralBoilerplateBuilder::new(),
            properties,
            boilerplate_properties,
            boilerplate_description: Handle_2::new(),
        };
        this.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(has_rest_property)
            | <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(false);
        this
    }

    #[inline]
    // DCHECK(!boilerplate_description.is_null());
    pub unsafe fn boilerplate_description(&self) -> DirectHandle<ObjectBoilerplateDescription> {
        DirectHandle::from_handle(self.boilerplate_description)
    }

    #[inline]
    pub unsafe fn properties_count(&self) -> i32 { self.boilerplate_properties as i32 }

    #[inline]
    pub unsafe fn properties(&self) -> Ptr<ZoneList<Ptr<ObjectLiteralProperty>>> { self.properties }

    #[inline]
    pub unsafe fn has_elements(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn has_rest_property(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn fast_elements(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn has_null_prototype(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.bit_field)
    }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
    ) -> Handle_2<ObjectBoilerplateDescription>
    where
        Self: BuildBoilerplateDescription_2<IsolateT>,
    {
        if self.boilerplate_description.base.is_null() {
            <Self as BuildBoilerplateDescription_2<IsolateT>>::build_boilerplate_description(self, isolate);
        }
        self.boilerplate_description
    }

    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn is_empty(&self) -> bool {
        !self.has_elements() && self.properties_count() == 0 && self.properties().length() == 0
    }

    #[inline]
    pub unsafe fn is_empty_object_literal(&self) -> bool { self.is_empty() && !self.has_null_prototype() }

    #[inline]
    pub unsafe fn set_has_elements(&self, has_elements: bool) {
        self.m().bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_7 },
        >(self.bit_field, has_elements);
    }

    #[inline]
    pub unsafe fn set_fast_elements(&self, fast_elements: bool) {
        self.m().bit_field = <BitField<bool, 9, 1>>::update::<
            { <BitField<bool, 9, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_9 },
        >(self.bit_field, fast_elements);
    }

    #[inline]
    pub unsafe fn set_has_null_protoype(&self, has_null_prototype: bool) {
        self.m().bit_field = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_10 },
        >(self.bit_field, has_null_prototype);
    }
}

/// An object literal has a boilerplate object that is used
/// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteral {
    pub base: AggregateLiteral,
    pub properties: ZoneList<Ptr<ObjectLiteralProperty>>,
    pub home_object: Ptr<Variable>,
    pub builder: ObjectLiteralBoilerplateBuilder,
}

rt::derives!(ObjectLiteral, base: AggregateLiteral);
const _: () = assert!((AggregateLiteralFlags::NeedsInitialAllocationSite as i32) < ObjectLiteral::FAST_ELEMENTS as i32);

pub type ObjectLiteralFlags = u32;
impl ObjectLiteral {
    pub const FAST_ELEMENTS: ObjectLiteralFlags = 1 << 3;
    pub const HAS_NULL_PROTOTYPE: ObjectLiteralFlags = 1 << 4;

    #[inline]
    pub unsafe fn properties(&self) -> Ptr<ZoneList<Ptr<ObjectLiteralProperty>>> { self.properties.p() }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<ObjectLiteralBoilerplateBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn builder_mut(&self) -> Ptr<ObjectLiteralBoilerplateBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn home_object(&self) -> Ptr<Variable> { self.home_object }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        properties: Ptr<ScopedList<Ptr<ObjectLiteralProperty>>>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: Ptr<Variable>,
    ) {
        *self.p().cast::<AggregateLiteral>().m() = AggregateLiteral::new(pos, AstNodeNodeType::ObjectLiteral);
        self.m().properties = ZoneList::with_other_vector(properties.to_const_vector(), zone);
        self.m().home_object = home_object;
        self.m().builder =
            ObjectLiteralBoilerplateBuilder::new(self.properties.p(), boilerplate_properties, has_rest_property);
    }
}

/// class for build boilerplate for array literal, including
/// array_literal, spread call elements
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub values: Ptr<ZoneList<Ptr<Expression>>>,
    pub first_spread_index: i32,
    pub boilerplate_description: Handle_2<ArrayBoilerplateDescription>,
}

rt::derives!(ArrayLiteralBoilerplateBuilder, base: LiteralBoilerplateBuilder);

impl ArrayLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(values: Ptr<ZoneList<Ptr<Expression>>>, first_spread_index: i32) -> Self {
        Self {
            base: LiteralBoilerplateBuilder::new(),
            values,
            first_spread_index,
            boilerplate_description: Handle_2::new(),
        }
    }

    #[inline]
    pub unsafe fn boilerplate_description(&self) -> DirectHandle<ArrayBoilerplateDescription> {
        DirectHandle::from_handle(self.boilerplate_description)
    }

    /// Assemble bitfield of flags for the CreateArrayLiteral helper.
    #[inline]
    pub unsafe fn compute_flags(&self) -> i32 { self.base.compute_flags() }

    #[inline]
    pub unsafe fn first_spread_index(&self) -> i32 { self.first_spread_index }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
    ) -> Handle_2<ArrayBoilerplateDescription>
    where
        Self: BuildBoilerplateDescription<IsolateT>,
    {
        if self.boilerplate_description.base.is_null() {
            <Self as BuildBoilerplateDescription<IsolateT>>::build_boilerplate_description(self, isolate);
        }
        self.boilerplate_description
    }
}

/// An array literal has a literals object that is used
/// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteral {
    pub base: AggregateLiteral,
    pub values: ZoneList<Ptr<Expression>>,
    pub builder: ArrayLiteralBoilerplateBuilder,
}

rt::derives!(ArrayLiteral, base: AggregateLiteral);

impl ArrayLiteral {
    #[inline]
    pub unsafe fn values(&self) -> Ptr<ZoneList<Ptr<Expression>>> { self.values.p() }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<ArrayLiteralBoilerplateBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn builder_mut(&self) -> Ptr<ArrayLiteralBoilerplateBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        values: Ptr<ScopedList<Ptr<Expression>>>,
        first_spread_index: i32,
        pos: i32,
    ) {
        *self.p().cast::<AggregateLiteral>().m() = AggregateLiteral::new(pos, AstNodeNodeType::ArrayLiteral);
        self.m().values = ZoneList::with_other_vector(values.to_const_vector(), zone);
        self.m().builder = ArrayLiteralBoilerplateBuilder::new(self.values.p(), first_spread_index);
    }
}

impl HoleCheckMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Required as i32 || number > Self::Elided as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HoleCheckMode {
    Required,
    Elided,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisExpression {
    pub base: Expression,
}

rt::derives!(ThisExpression, base: Expression);

impl ThisExpression {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Expression::new(pos, AstNodeNodeType::ThisExpression) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableProxy {
    pub base: Expression,
    /// if !is_resolved
    pub raw_name: Ptr<AstRawString>,
    pub next_unresolved: Ptr<VariableProxy>,
}

impl VariableProxy {
    /// if is_resolved
    #[inline(always)]
    pub unsafe fn var_value(&self) -> Ptr<Ptr<Variable>> { Ptr::new(&raw const self.raw_name as *mut Ptr<Variable>) }
}

rt::derives!(VariableProxy, base: Expression);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BindingMode {
    MarkUse,
    NoMarkUse,
}

/// Provides filtered access to the unresolved variable proxy threaded list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnresolvedNext {
    pub _empty: u8,
}

impl UnresolvedNext {
    #[inline]
    pub unsafe fn filter(t: Ptr<Ptr<VariableProxy>>) -> Ptr<Ptr<VariableProxy>> {
        let mut n = t;
        // Skip over possibly removed values.
        while !(*n).is_null() && (*n).is_removed_from_unresolved() {
            n = (*n).next();
        }
        n
    }

    #[inline]
    pub unsafe fn start(head: Ptr<Ptr<VariableProxy>>) -> Ptr<Ptr<VariableProxy>> { Self::filter(head) }

    #[inline]
    pub unsafe fn next(t: Ptr<VariableProxy>) -> Ptr<Ptr<VariableProxy>> { Self::filter(t.next()) }
}

impl VariableProxy {
    #[inline]
    pub unsafe fn is_valid_reference_expression(&self) -> bool { !self.is_new_target() }

    #[inline]
    pub unsafe fn name(&self) -> DirectHandle<InternalizedString> {
        DirectHandle::from_handle(self.raw_name().string())
    }

    #[inline]
    pub unsafe fn raw_name(&self) -> Ptr<AstRawString> {
        if self.is_resolved() { (*self.var_value()).raw_name() } else { self.raw_name }
    }

    #[inline]
    // DCHECK(is_resolved());
    pub unsafe fn var(&self) -> Ptr<Variable> { *self.var_value() }

    #[inline]
    pub unsafe fn set_var(&self, v: Ptr<Variable>) {
        rt::dcheck!(!self.is_resolved());
        rt::dcheck!(!v.is_null());
        *self.var_value().m() = v;
    }

    #[inline]
    pub unsafe fn location(&self) -> ScannerLocation {
        ScannerLocation::with_beg_pos(self.position(), self.position().wrapping_add(self.raw_name().length()))
    }

    #[inline]
    pub unsafe fn is_assigned(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_assigned(&self) {
        self.m().bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_7 },
        >(self.bit_field, true);
        if self.is_resolved() {
            self.var().set_maybe_assigned_2();
        }
    }

    #[inline]
    pub unsafe fn clear_is_assigned(&self) {
        self.m().bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_7 },
        >(self.bit_field, false);
    }

    #[inline]
    pub unsafe fn is_resolved(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_resolved(&self) {
        self.m().bit_field = <BitField<bool, 8, 1>>::update::<
            { <BitField<bool, 8, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_8 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn is_new_target(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_new_target(&self) {
        self.m().bit_field = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_10 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn hole_check_mode(&self) -> HoleCheckMode {
        let mode = <BitField<HoleCheckMode, 12, 1>>::decode(self.bit_field);
        rt::dcheck!(
            !matches!(mode, HoleCheckMode::Required)
                || (self.var().binding_needs_init() || self.var().local_if_not_shadowed().binding_needs_init())
        );
        mode
    }

    #[inline]
    pub unsafe fn set_needs_hole_check(&self) {
        self.m().bit_field = <BitField<HoleCheckMode, 12, 1>>::update::<
            { <BitField<HoleCheckMode, 12, 1>>::MASK_HOLE_CHECK_MODE },
            0,
            0,
        >(self.bit_field, HoleCheckMode::Required);
    }

    #[inline]
    pub unsafe fn clear_needs_hole_check(&self, var: Ptr<Variable>) {
        rt::dcheck!(var.is_dynamic());
        self.m().bit_field = <BitField<HoleCheckMode, 12, 1>>::update::<
            { <BitField<HoleCheckMode, 12, 1>>::MASK_HOLE_CHECK_MODE },
            0,
            0,
        >(self.bit_field, HoleCheckMode::Elided);
    }

    #[inline]
    pub unsafe fn is_private_name(&self) -> bool { self.raw_name().is_private_name() }

    #[inline(always)]
    pub unsafe fn next_unresolved(&self) -> Ptr<Self> { self.next_unresolved }

    #[inline(always)]
    pub unsafe fn is_removed_from_unresolved(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn mark_removed_from_unresolved(&self) {
        self.m().bit_field = <BitField<bool, 9, 1>>::update::<
            { <BitField<bool, 9, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_9 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn is_home_object(&self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_home_object(&self) {
        self.m().bit_field = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_11 },
        >(self.bit_field, true);
    }

    /// Whether this stands for the references of an inner function that has been
    /// analyzed already. The variable it finds is used across a function boundary,
    /// even if it's in the scope that holds this proxy.
    #[inline]
    pub unsafe fn is_from_inner_function(&self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_from_inner_function(&self) {
        self.m().bit_field = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_13 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn new(name: Ptr<AstRawString>, variable_kind: VariableKind, start_position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(start_position, AstNodeNodeType::VariableProxy),
            raw_name: name,
            next_unresolved: Ptr::null(),
        };
        rt::dcheck!(!matches!(variable_kind, VariableKind::THIS_VARIABLE));
        this.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(false)
            | <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 11, 1>>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
            | <BitField<HoleCheckMode, 12, 1>>::encode(HoleCheckMode::Elided)
            | <BitField<bool, 13, 1>>::encode::<{ BIT_FIELD_SHIFT_13 }>(false);
        this
    }

    #[inline(always)]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next_unresolved.p() }
}

rt::forward!(UnresolvedNext as Next<VariableProxy>: next(t: Ptr<VariableProxy>) -> Ptr<Ptr<VariableProxy>> = Self::next);

/// Wraps an optional chain to provide a wrapper for jump labels.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalChain {
    pub base: Expression,
    pub expression: Ptr<Expression>,
}

rt::derives!(OptionalChain, base: Expression);

impl OptionalChain {
    #[inline]
    pub unsafe fn expression(self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>) -> Self {
        Self { base: Expression::new(0, AstNodeNodeType::OptionalChain), expression }
    }
}

/// Assignments to a property will use one of several types of property access.
/// Otherwise, the assignment is to a non-property (a global, a local slot, a
/// parameter slot, or a destructuring pattern).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssignType {
    /// destructuring
    NON_PROPERTY,
    /// obj.key
    NAMED_PROPERTY,
    /// obj[key] and obj.#key when #key is a private field
    KEYED_PROPERTY,
    /// super.key
    NAMED_SUPER_PROPERTY,
    /// super[key]
    KEYED_SUPER_PROPERTY,
    /// obj.#key: #key is a private method
    PRIVATE_METHOD,
    /// obj.#key: #key only has a getter defined
    PRIVATE_GETTER_ONLY,
    /// obj.#key: #key only has a setter defined
    PRIVATE_SETTER_ONLY,
    /// obj.#key: #key has both accessors defined
    PRIVATE_GETTER_AND_SETTER,
    /// obj.#key: #key is private that requires dynamic
    /// lookup in debug-evaluate.
    PRIVATE_DEBUG_DYNAMIC,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Expression,
    pub obj: Ptr<Expression>,
    pub key: Ptr<Expression>,
}

rt::derives!(Property, base: Expression);

impl Property {
    #[inline]
    pub unsafe fn is_optional_chain_link(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn obj(&self) -> Ptr<Expression> { self.obj }

    #[inline]
    pub unsafe fn key(&self) -> Ptr<Expression> { self.key }

    #[inline]
    pub unsafe fn is_super_access(&self) -> bool { self.obj().is_super_property_reference() }

    #[inline]
    pub unsafe fn is_private_reference(&self) -> bool { self.key().is_private_name() }

    /// Returns the properties assign type.
    #[inline]
    pub unsafe fn get_assign_type(property: Ptr<Self>) -> AssignType {
        if property.is_null() {
            return AssignType::NON_PROPERTY;
        }
        if property.is_private_reference() {
            rt::dcheck!(!property.is_super_access());
            let proxy = property.key().as_variable_proxy_mut();
            rt::dcheck!(!proxy.is_null());
            let var = proxy.var();
            match var.mode() {
                VariableMode::PrivateMethod => return AssignType::PRIVATE_METHOD,
                VariableMode::Const => {
                    // Use KEYED_PROPERTY for private fields.
                    return AssignType::KEYED_PROPERTY;
                }
                VariableMode::PrivateGetterOnly => return AssignType::PRIVATE_GETTER_ONLY,
                VariableMode::PrivateSetterOnly => return AssignType::PRIVATE_SETTER_ONLY,
                VariableMode::PrivateGetterAndSetter => return AssignType::PRIVATE_GETTER_AND_SETTER,
                VariableMode::Dynamic => {
                    // From debug-evaluate.
                    return AssignType::PRIVATE_DEBUG_DYNAMIC;
                }
                _ => {
                    unreachable!();
                }
            }
        }
        let super_access = property.is_super_access();
        if property.key().is_property_name() {
            if super_access { AssignType::NAMED_SUPER_PROPERTY } else { AssignType::NAMED_PROPERTY }
        } else if super_access {
            AssignType::KEYED_SUPER_PROPERTY
        } else {
            AssignType::KEYED_PROPERTY
        }
    }

    #[inline]
    pub unsafe fn new(obj: Ptr<Expression>, key: Ptr<Expression>, pos: i32, optional_chain: bool) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::Property), obj, key };
        this.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(optional_chain);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBase {
    pub base: Expression,
    pub expression: Ptr<Expression>,
    pub arguments: ZoneList<Ptr<Expression>>,
}

rt::derives!(CallBase, base: Expression);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpreadPosition {
    NoSpread,
    HasFinalSpread,
    HasNonFinalSpread,
}

impl CallBase {
    #[inline]
    pub unsafe fn expression(&self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn arguments(&self) -> Ptr<ZoneList<Ptr<Expression>>> { self.arguments.p() }
}

impl SpreadPosition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::HasNonFinalSpread as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CallBase {
    #[inline]
    pub unsafe fn spread_position(&self) -> SpreadPosition { <BitField<SpreadPosition, 7, 2>>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        type_: AstNodeNodeType,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
    ) {
        *self.p().cast::<Expression>().m() = Expression::new(pos, type_);
        self.m().expression = expression;
        self.m().arguments = ZoneList::with_other_vector(arguments.to_const_vector(), zone);
        rt::dcheck!(matches!(type_, AstNodeNodeType::Call | AstNodeNodeType::CallNew));
        if has_spread {
            self.compute_spread_position();
        } else {
            self.m().bit_field |= <BitField<SpreadPosition, 7, 2>>::encode(SpreadPosition::NoSpread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call {
    pub base: CallBase,
}

rt::derives!(Call, base: CallBase);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallType {
    GLOBAL_CALL,
    WITH_CALL,
    NAMED_PROPERTY_CALL,
    KEYED_PROPERTY_CALL,
    NAMED_OPTIONAL_CHAIN_PROPERTY_CALL,
    KEYED_OPTIONAL_CHAIN_PROPERTY_CALL,
    NAMED_SUPER_PROPERTY_CALL,
    KEYED_SUPER_PROPERTY_CALL,
    PRIVATE_CALL,
    PRIVATE_OPTIONAL_CHAIN_CALL,
    SUPER_CALL,
    OTHER_CALL,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaggedTemplateTag {
    True,
}

impl Call {
    #[inline]
    pub unsafe fn is_possibly_eval(&self) -> bool {
        BitField::<u32, 11, 20, u32>::decode::<{ BitField::<u32, 11, 20, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_11 }>(
            self.bit_field,
        ) > 0
    }

    #[inline]
    pub unsafe fn is_tagged_template(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_optional_chain_link(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn eval_scope_info_index(&self) -> u32 {
        BitField::<u32, 11, 20, u32>::decode::<{ BitField::<u32, 11, 20, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_11 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn adjust_eval_scope_info_index(&self, delta: i32) {
        self.m().bit_field = BitField::<u32, 11, 20, u32>::update::<
            { BitField::<u32, 11, 20, u32>::MASK_U32 },
            { BitField::<u32, 11, 20, u32>::MAX },
            { BIT_FIELD_SHIFT_11 },
        >(self.bit_field, self.eval_scope_info_index().wrapping_add(delta as u32));
    }

    #[inline]
    pub unsafe fn construct_with_has_spread(
        &self,
        zone: Ptr<Zone>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) {
        CallBase::construct(self, zone, AstNodeNodeType::Call, expression, arguments, pos, has_spread);
        self.m().bit_field |= <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(optional_chain)
            | BitField::<u32, 11, 20, u32>::encode::<{ BitField::<u32, 11, 20, u32>::MAX }, { BIT_FIELD_SHIFT_11 }>(
                eval_scope_info_index as u32,
            );
        rt::dcheck!((eval_scope_info_index > 0) == self.is_possibly_eval());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        tag: TaggedTemplateTag,
    ) {
        CallBase::construct(self, zone, AstNodeNodeType::Call, expression, arguments, pos, false);
        self.m().bit_field |= <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(true)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(false)
            | BitField::<u32, 11, 20, u32>::encode::<{ BitField::<u32, 11, 20, u32>::MAX }, { BIT_FIELD_SHIFT_11 }>(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallNew {
    pub base: CallBase,
}

rt::derives!(CallNew, base: CallBase);

impl CallNew {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
    ) {
        CallBase::construct(self, zone, AstNodeNodeType::CallNew, expression, arguments, pos, has_spread);
    }
}

/// SuperCallForwardArgs is not utterable in JavaScript. It is used to
/// implement the default derived constructor, which forwards all arguments to
/// the super constructor without going through the user-visible spread
/// machinery.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperCallForwardArgs {
    pub base: Expression,
    pub expression: Ptr<SuperCallReference>,
}

rt::derives!(SuperCallForwardArgs, base: Expression);

impl SuperCallForwardArgs {
    #[inline]
    pub unsafe fn expression(self) -> Ptr<SuperCallReference> { self.expression }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, expression: Ptr<SuperCallReference>, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::SuperCallForwardArgs), expression }
    }
}

/// The CallRuntime class does not represent any official JavaScript
/// language construct. Instead it is used to call a runtime function
/// with a set of arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntime {
    pub base: Expression,
    pub function: Ptr<RuntimeFunction>,
    pub arguments: ZoneList<Ptr<Expression>>,
}

rt::derives!(CallRuntime, base: Expression);

impl CallRuntime {
    #[inline]
    pub unsafe fn arguments(&self) -> Ptr<ZoneList<Ptr<Expression>>> { self.arguments.p() }

    #[inline]
    pub unsafe fn function(&self) -> Ptr<RuntimeFunction> { self.function }

    #[inline]
    // DCHECK_NOT_NULL(function);
    pub unsafe fn new(
        zone: Ptr<Zone>,
        function: Ptr<RuntimeFunction>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNodeNodeType::CallRuntime),
            function,
            arguments: ZoneList::with_other_vector(arguments.to_const_vector(), zone),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOperation {
    pub base: Expression,
    pub expression: Ptr<Expression>,
}

rt::derives!(UnaryOperation, base: Expression);

impl UnaryOperation {
    #[inline]
    pub unsafe fn op(self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn expression(self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn new(op: TokenValue, expression: Ptr<Expression>, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::UnaryOperation), expression };
        this.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        rt::dcheck!(Token::is_unary_op(op));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperation {
    pub base: Expression,
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(BinaryOperation, base: Expression);

impl BinaryOperation {
    #[inline]
    pub unsafe fn op(&self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Expression> { self.left }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<Expression> { self.right }

    #[inline]
    pub unsafe fn new(op: TokenValue, left: Ptr<Expression>, right: Ptr<Expression>, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::BinaryOperation), left, right };
        this.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        rt::dcheck!(Token::is_binary_op(op));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperation {
    pub base: Expression,
    // Nary operations store the first (lhs) child expression inline, and the
    // child expressions (rhs of each op) are stored out-of-line, along with
    // their operation's position. Note that the Nary operation expression's
    // position has no meaning.
    //
    // So an nary add:
    //
    //    expr + expr + expr + ...
    //
    // is stored as:
    //
    //    (expr) [(+ expr), (+ expr), ...]
    //    '-.--' '-----------.-----------'
    //    first    subsequent entry list
    pub first: Ptr<Expression>,
    pub subsequent: ZoneVector<NaryOperationEntry>,
}

rt::derives!(NaryOperation, base: Expression);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationEntry {
    pub expression: Ptr<Expression>,
    pub op_position: i32,
}

impl NaryOperationEntry {
    #[inline]
    pub unsafe fn new(e: Ptr<Expression>, pos: i32) -> Self { Self { expression: e, op_position: pos } }
}

impl NaryOperation {
    #[inline]
    pub unsafe fn op(&self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn first(&self) -> Ptr<Expression> { self.first }

    #[inline]
    pub unsafe fn subsequent(&self, index: usize) -> Ptr<Expression> { self.subsequent.index(index).expression }

    #[inline]
    pub unsafe fn subsequent_length(&self) -> usize { self.subsequent.size() }

    #[inline]
    pub unsafe fn subsequent_op_position(&self, index: usize) -> i32 { self.subsequent.index(index).op_position }

    #[inline]
    pub unsafe fn add_subsequent(&self, mut expr: Ptr<Expression>, mut pos: i32) {
        self.subsequent.emplace_back_4(expr.p(), pos.p());
    }

    #[inline]
    pub unsafe fn last(&self) -> Ptr<Expression> {
        self.subsequent.index(self.subsequent.size().wrapping_sub(1)).expression
    }

    #[inline]
    pub unsafe fn update_last(&self, expr: Ptr<Expression>) {
        self.subsequent.index_mut(self.subsequent.size().wrapping_sub(1)).m().expression = expr;
    }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, op: TokenValue, first: Ptr<Expression>, initial_subsequent_size: usize) -> Self {
        let mut this = Self {
            base: Expression::new(first.position(), AstNodeNodeType::NaryOperation),
            first,
            subsequent: ZoneVector::new(zone),
        };
        this.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        rt::dcheck!(Token::is_binary_op(op));
        rt::dcheck!(!matches!(op, TokenValue::Exp));
        this.subsequent.reserve(initial_subsequent_size);
        this
    }
}

rt::forward!(NaryOperationEntry as NewWithKind<Ptr<Expression>, i32>: new(e: Ptr<Expression>, pos: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountOperation {
    pub base: Expression,
    pub expression: Ptr<Expression>,
}

rt::derives!(CountOperation, base: Expression);

impl CountOperation {
    #[inline]
    pub unsafe fn is_prefix(self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_postfix(self) -> bool { !self.is_prefix() }

    #[inline]
    pub unsafe fn op(self) -> TokenValue {
        <BitField<TokenValue, 8, 7>>::decode::<{ <BitField<TokenValue, 8, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_8 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn expression(self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn new(op: TokenValue, is_prefix: bool, expr: Ptr<Expression>, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::CountOperation), expression: expr };
        this.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(is_prefix)
            | <BitField<TokenValue, 8, 7>>::encode::<{ BIT_FIELD_SHIFT_8 }>(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperation {
    pub base: Expression,
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(CompareOperation, base: Expression);

impl CompareOperation {
    #[inline]
    pub unsafe fn op(&self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Expression> { self.left }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<Expression> { self.right }

    #[inline]
    pub unsafe fn new(op: TokenValue, left: Ptr<Expression>, right: Ptr<Expression>, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::CompareOperation), left, right };
        this.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        rt::dcheck!(Token::is_compare_op(op));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spread {
    pub base: Expression,
    pub expr_pos: i32,
    pub expression: Ptr<Expression>,
}

rt::derives!(Spread, base: Expression);

impl Spread {
    #[inline]
    pub unsafe fn expression(&self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, pos: i32, expr_pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::Spread), expr_pos, expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChain {
    pub base: Expression,
    pub conditional_chain_entries: ZoneVector<ConditionalChainEntry>,
    pub else_expression: Ptr<Expression>,
}

rt::derives!(ConditionalChain, base: Expression);

// Conditional Chain Expression stores the conditional chain entries out of
// line, along with their operation's position. The else expression is stored
// inline. This Expression is reserved for ternary operations that have more
// than one conditional chain entry. For ternary operations with only one
// conditional chain entry, the Conditional Expression is used instead.
//
// So an conditional chain:
//
//    cond ? then : cond ? then : cond ? then : else
//
// is stored as:
//
//    [(cond, then), (cond, then),...] else
//    '-----------------------------' '----'
//    conditional chain entries       else
//
// Example:
//
//    Expression: v1 == 1 ? "a" : v2 == 2 ? "b" : "c"
//
// conditionat_chain_entries: [(v1 == 1, "a", 0), (v2 == 2, "b", 14)]
// else_expression: "c"
//
// Example of a _not_ expected expression (only one chain entry):
//
//    Expression: v1 == 1 ? "a" : "b"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainEntry {
    pub condition: Ptr<Expression>,
    pub then_expression: Ptr<Expression>,
    pub condition_position: i32,
}

impl ConditionalChainEntry {
    #[inline]
    pub unsafe fn new(cond: Ptr<Expression>, then: Ptr<Expression>, pos: i32) -> Self {
        Self { condition: cond, then_expression: then, condition_position: pos }
    }
}

impl ConditionalChain {
    #[inline]
    pub unsafe fn condition_at(&self, index: usize) -> Ptr<Expression> {
        self.conditional_chain_entries.index(index).condition
    }

    #[inline]
    pub unsafe fn then_expression_at(&self, index: usize) -> Ptr<Expression> {
        self.conditional_chain_entries.index(index).then_expression
    }

    #[inline]
    pub unsafe fn conditional_chain_length(&self) -> usize { self.conditional_chain_entries.size() }

    #[inline]
    pub unsafe fn else_expression(&self) -> Ptr<Expression> { self.else_expression }

    #[inline]
    pub unsafe fn set_else_expression(&self, s: Ptr<Expression>) { self.m().else_expression = s; }

    #[inline]
    pub unsafe fn add_chain_entry(&self, mut cond: Ptr<Expression>, mut then: Ptr<Expression>, mut pos: i32) {
        self.conditional_chain_entries.emplace_back_i32_ref(cond.p(), then.p(), pos.p());
    }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, initial_size: usize, pos: i32) -> Self {
        let this = Self {
            base: Expression::new(pos, AstNodeNodeType::ConditionalChain),
            conditional_chain_entries: ZoneVector::new(zone),
            else_expression: Ptr::null(),
        };
        this.conditional_chain_entries.reserve(initial_size);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Conditional {
    pub base: Expression,
    pub condition: Ptr<Expression>,
    pub then_expression: Ptr<Expression>,
    pub else_expression: Ptr<Expression>,
}

rt::derives!(Conditional, base: Expression);

impl Conditional {
    #[inline]
    pub unsafe fn condition(&self) -> Ptr<Expression> { self.condition }

    #[inline]
    pub unsafe fn then_expression(&self) -> Ptr<Expression> { self.then_expression }

    #[inline]
    pub unsafe fn else_expression(&self) -> Ptr<Expression> { self.else_expression }

    #[inline]
    pub unsafe fn new(
        condition: Ptr<Expression>,
        then_expression: Ptr<Expression>,
        else_expression: Ptr<Expression>,
        position: i32,
    ) -> Self {
        Self {
            base: Expression::new(position, AstNodeNodeType::Conditional),
            condition,
            then_expression,
            else_expression,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Assignment {
    pub base: Expression,
    pub target: Ptr<Expression>,
    pub value: Ptr<Expression>,
}

rt::derives!(Assignment, base: Expression);

impl Assignment {
    #[inline]
    pub unsafe fn op(&self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn target(&self) -> Ptr<Expression> { self.target }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<Expression> { self.value }

    /// The assignment was generated as part of block-scoped sloppy-mode
    /// function hoisting, see
    /// https://tc39.es/ecma262/#sec-block-level-function-declarations-web-legacy-compatibility-semantics
    #[inline]
    pub unsafe fn lookup_hoisting_mode(&self) -> LookupHoistingMode {
        LookupHoistingMode::from_raw(<BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(
            self.bit_field,
        ) as i32)
    }

    #[inline]
    pub unsafe fn set_lookup_hoisting_mode(&self, mode: LookupHoistingMode) {
        self.m().bit_field = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_14 },
        >(self.bit_field, !matches!(mode, LookupHoistingMode::Normal));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompoundAssignment {
    pub base: Assignment,
    pub binary_operation: Ptr<BinaryOperation>,
}

rt::derives!(CompoundAssignment, base: Assignment);

impl CompoundAssignment {
    #[inline]
    pub unsafe fn binary_operation(&self) -> Ptr<BinaryOperation> { self.binary_operation }

    #[inline]
    pub unsafe fn construct(
        &self,
        op: TokenValue,
        target: Ptr<Expression>,
        value: Ptr<Expression>,
        pos: i32,
        binary_operation: Ptr<BinaryOperation>,
    ) {
        Assignment::construct(self, AstNodeNodeType::CompoundAssignment, op, target, value, pos);
        self.m().binary_operation = binary_operation;
    }
}

/// There are several types of Suspend node:
///
/// Yield
/// YieldStar
/// Await
///
/// Our Yield is different from the JS yield in that it "returns" its argument as
/// is, without wrapping it in an iterator result object.  Such wrapping, if
/// desired, must be done beforehand (see the parser).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Suspend {
    pub base: Expression,
    pub expression: Ptr<Expression>,
}

rt::derives!(Suspend, base: Expression);

/// With {NoControl}, the {Suspend} behaves like yield, except that it never
/// throws and never causes the current generator to return. This is used to
/// desugar yield*.
/// TODO(caitp): remove once yield* desugaring for async generators is handled
/// in BytecodeGenerator.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnAbruptResume {
    OnExceptionThrow,
    NoControl,
}

impl OnAbruptResume {
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NoControl as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Suspend {
    #[inline]
    pub unsafe fn expression(self) -> Ptr<Expression> { self.expression }

    #[inline]
    pub unsafe fn on_abrupt_resume(self) -> OnAbruptResume { <BitField<OnAbruptResume, 7, 1>>::decode(self.bit_field) }

    #[inline]
    pub unsafe fn new(
        node_type: AstNodeNodeType,
        expression: Ptr<Expression>,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> Self {
        let mut this = Self { base: Expression::new(pos, node_type), expression };
        this.bit_field |= <BitField<OnAbruptResume, 7, 1>>::encode(on_abrupt_resume);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Yield {
    pub base: Suspend,
}

rt::derives!(Yield, base: Suspend);

impl Yield {
    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, pos: i32, on_abrupt_resume: OnAbruptResume) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::Yield, expression, pos, on_abrupt_resume) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldStar {
    pub base: Suspend,
}

rt::derives!(YieldStar, base: Suspend);

impl YieldStar {
    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, pos: i32) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::YieldStar, expression, pos, OnAbruptResume::NoControl) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Await {
    pub base: Suspend,
}

rt::derives!(Await, base: Suspend);

impl Await {
    #[inline]
    pub unsafe fn new(expression: Ptr<Expression>, pos: i32) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::Await, expression, pos, OnAbruptResume::OnExceptionThrow) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Throw {
    pub base: Expression,
    pub exception: Ptr<Expression>,
}

rt::derives!(Throw, base: Expression);

impl Throw {
    #[inline]
    pub unsafe fn exception(self) -> Ptr<Expression> { self.exception }

    #[inline]
    pub unsafe fn new(exception: Ptr<Expression>, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::Throw), exception }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteral {
    pub base: Expression,
    /// expected_property_count is the sum of instance fields and properties.
    /// It can vary depending on whether a function is lazily or eagerly parsed.
    pub expected_property_count: i32,
    pub parameter_count: i32,
    pub function_length: i32,
    pub function_token_position: i32,
    pub suspend_count: i32,
    pub function_literal_id: i32,
    pub raw_name: Ptr<AstConsString>,
    pub scope: Ptr<DeclarationScope>,
    pub body: ZoneList<Ptr<Statement>>,
    pub raw_inferred_name: Ptr<AstConsString>,
    pub shared_function_info: Handle_2<SharedFunctionInfo>,
    pub produced_preparse_data: Ptr<ProducedPreparseData>,
}

rt::derives!(FunctionLiteral, base: Expression);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterFlag {
    NoDuplicateParameters,
    HasDuplicateParameters,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EagerCompileHint {
    ShouldEagerCompile,
    ShouldLazyCompile,
}

impl FunctionLiteral {
    /// Empty handle means that the function does not have a shared name (i.e.
    /// the name will be set dynamically after creation of the function closure).
    #[inline]
    pub unsafe fn get_name<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> MaybeHandle<String>
    where
        AstConsString: AllocateFlat<IsolateT>,
    {
        if !self.raw_name.is_null() {
            MaybeHandle::<String>::from_handle(<AstConsString as AllocateFlat<IsolateT>>::allocate_flat(
                &self.raw_name,
                isolate,
            ))
        } else {
            MaybeHandle::<String>::new()
        }
    }

    #[inline]
    pub unsafe fn set_raw_name(&self, name: Ptr<AstConsString>) { self.m().raw_name = name; }

    #[inline]
    pub unsafe fn scope(&self) -> Ptr<DeclarationScope> { self.scope }

    #[inline]
    pub unsafe fn body(&self) -> Ptr<ZoneList<Ptr<Statement>>> { self.body.p() }

    #[inline]
    pub unsafe fn set_function_token_position(&self, pos: i32) { self.m().function_token_position = pos; }

    #[inline]
    pub unsafe fn function_token_position(&self) -> i32 { self.function_token_position }

    #[inline]
    pub unsafe fn is_anonymous_expression(&self) -> bool {
        matches!(self.syntax_kind(), FunctionSyntaxKind::AnonymousExpression)
    }

    #[inline]
    pub unsafe fn is_toplevel(&self) -> bool { self.function_literal_id() == FUNCTION_LITERAL_ID_TOP_LEVEL }

    #[inline]
    pub unsafe fn add_expected_properties(&self, number_properties: i32) {
        self.m().expected_property_count = self.expected_property_count.wrapping_add(number_properties);
    }

    #[inline]
    pub unsafe fn expected_property_count(&self) -> i32 { self.expected_property_count }

    #[inline]
    pub unsafe fn parameter_count(&self) -> i32 { self.parameter_count }

    #[inline]
    pub unsafe fn function_length(&self) -> i32 { self.function_length }

    #[inline]
    pub unsafe fn can_suspend(&self) -> bool {
        if self.suspend_count() > 0 {
            rt::dcheck!(is_resumable_function(self.kind()));
            return true;
        }
        false
    }

    #[inline]
    // DCHECK_NOT_NULL(raw_inferred_name);
    pub unsafe fn get_inferred_name(&self, isolate: Ptr<LocalIsolate>) -> Handle_2<String> {
        self.raw_inferred_name.get_string(isolate)
    }

    #[inline]
    pub unsafe fn shared_function_info(&self) -> Handle_2<SharedFunctionInfo> { self.shared_function_info }

    #[inline]
    pub unsafe fn has_duplicate_parameters(&self) -> bool {
        // Not valid for lazy functions.
        rt::dcheck!(self.should_eager_compile());
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn should_parallel_compile(&self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_should_parallel_compile(&self) {
        self.m().bit_field = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_14 },
        >(self.bit_field, true);
    }

    #[inline]
    pub unsafe fn syntax_kind(&self) -> FunctionSyntaxKind {
        <BitField<FunctionSyntaxKind, 7, 3>>::decode(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_anonymous_function_definition(&self) -> bool { self.is_anonymous_expression() }

    #[inline]
    pub unsafe fn suspend_count(&self) -> i32 { self.suspend_count }

    #[inline]
    pub unsafe fn set_suspend_count(&self, suspend_count: i32) { self.m().suspend_count = suspend_count; }

    #[inline]
    pub unsafe fn return_position(&self) -> i32 {
        self.start_position().max(self.end_position().wrapping_sub(
            if <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.bit_field) {
                1
            } else {
                0
            },
        ))
    }

    #[inline]
    pub unsafe fn function_literal_id(&self) -> i32 { self.function_literal_id }

    #[inline]
    pub unsafe fn set_function_literal_id(&self, function_literal_id: i32) {
        self.m().function_literal_id = function_literal_id;
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(&self, value: bool) {
        self.m().bit_field = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_11 },
        >(self.bit_field, value);
    }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(&self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(&self, value: bool) {
        self.m().bit_field = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_12 },
        >(self.bit_field, value);
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(&self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn produced_preparse_data(&self) -> Ptr<ProducedPreparseData> { self.produced_preparse_data }

    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        name: Ptr<AstConsString>,
        ast_value_factory: Ptr<AstValueFactory>,
        scope: Ptr<DeclarationScope>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: ParameterFlag,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: Ptr<ProducedPreparseData>,
    ) {
        *self.p().cast::<Expression>().m() = Expression::new(position, AstNodeNodeType::FunctionLiteral);
        self.m().expected_property_count = expected_property_count;
        self.m().parameter_count = parameter_count;
        self.m().function_length = function_length;
        self.m().function_token_position = NO_SOURCE_POSITION;
        self.m().suspend_count = 0;
        self.m().function_literal_id = function_literal_id;
        self.m().raw_name = name;
        self.m().scope = scope;
        self.m().body = ZoneList::with_other_vector(body.to_const_vector(), zone);
        self.m().raw_inferred_name = ast_value_factory.empty_cons_string();
        self.m().shared_function_info = Handle_2::<SharedFunctionInfo>::new();
        self.m().produced_preparse_data = produced_preparse_data;
        self.m().bit_field |= <BitField<FunctionSyntaxKind, 7, 3>>::encode(function_syntax_kind)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(matches!(
                has_duplicate_parameters,
                ParameterFlag::HasDuplicateParameters
            ))
            | <BitField<bool, 11, 1>>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
            | <BitField<bool, 13, 1>>::encode::<{ BIT_FIELD_SHIFT_13 }>(has_braces)
            | <BitField<bool, 14, 1>>::encode::<{ BIT_FIELD_SHIFT_14 }>(false);
        if matches!(eager_compile_hint, EagerCompileHint::ShouldEagerCompile) {
            self.set_should_eager_compile();
        }
    }
}

pub trait AllocateFlat<IsolateT>: Sized {
    unsafe fn allocate_flat(&self, isolate: Ptr<IsolateT>) -> Handle_2<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorInfo {
    pub generated_getter: Ptr<FunctionLiteral>,
    pub generated_setter: Ptr<FunctionLiteral>,
    /// `accessor_storage_name_proxy` is used to store the internal name of the
    /// backing storage property associated with the generated getter/setters.
    pub accessor_storage_name_proxy: Ptr<VariableProxy>,
    /// `property_private_name_proxy` only has a value if the accessor keyword
    /// was applied to a private field.
    pub property_private_name_proxy: Ptr<VariableProxy>,
}

impl AutoAccessorInfo {
    #[inline]
    pub unsafe fn generated_getter(&self) -> Ptr<FunctionLiteral> { self.generated_getter }

    #[inline]
    pub unsafe fn generated_setter(&self) -> Ptr<FunctionLiteral> { self.generated_setter }

    #[inline]
    // DCHECK_NOT_NULL(accessor_storage_name_proxy);
    pub unsafe fn accessor_storage_name_proxy(&self) -> Ptr<VariableProxy> { self.accessor_storage_name_proxy }

    #[inline]
    // DCHECK_NOT_NULL(property_private_name_proxy);
    pub unsafe fn property_private_name_proxy(&self) -> Ptr<VariableProxy> { self.property_private_name_proxy }

    #[inline]
    pub unsafe fn set_property_private_name_proxy(&self, property_private_name_proxy: Ptr<VariableProxy>) {
        rt::dcheck!(self.property_private_name_proxy.is_null());
        rt::dcheck!(!property_private_name_proxy.is_null());
        self.m().property_private_name_proxy = property_private_name_proxy;
    }

    #[inline]
    pub unsafe fn new(
        generated_getter: Ptr<FunctionLiteral>,
        generated_setter: Ptr<FunctionLiteral>,
        accessor_storage_name_proxy: Ptr<VariableProxy>,
    ) -> Self {
        Self {
            generated_getter,
            generated_setter,
            accessor_storage_name_proxy,
            property_private_name_proxy: Ptr::null(),
        }
    }
}

/// Property is used for passing information
/// about a class literal's properties from the parser to the code generator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteralProperty {
    pub base: LiteralProperty,
    pub kind: ClassLiteralPropertyKind,
    pub is_static: bool,
    pub is_private: bool,
    pub private_or_computed_name_proxy: Ptr<VariableProxy>,
}

impl ClassLiteralProperty {
    #[inline(always)]
    pub unsafe fn auto_accessor_info_value(&self) -> Ptr<Ptr<AutoAccessorInfo>> {
        Ptr::new(&raw const self.private_or_computed_name_proxy as *mut Ptr<AutoAccessorInfo>)
    }
}

rt::derives!(ClassLiteralProperty, base: LiteralProperty);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassLiteralPropertyKind {
    METHOD,
    GETTER,
    SETTER,
    FIELD,
    AUTO_ACCESSOR,
}

impl ClassLiteralProperty {
    #[inline]
    pub unsafe fn kind(&self) -> ClassLiteralPropertyKind { self.kind }

    #[inline]
    pub unsafe fn is_static(&self) -> bool { self.is_static }

    #[inline]
    pub unsafe fn is_private(&self) -> bool { self.is_private }

    #[inline]
    pub unsafe fn is_auto_accessor(&self) -> bool { matches!(self.kind(), ClassLiteralPropertyKind::AUTO_ACCESSOR) }

    #[inline]
    pub unsafe fn set_computed_name_proxy(&self, proxy: Ptr<VariableProxy>) {
        rt::dcheck!(matches!(self.kind(), ClassLiteralPropertyKind::FIELD));
        rt::dcheck!(!self.is_private());
        self.m().private_or_computed_name_proxy = proxy;
    }

    #[inline]
    // DCHECK_EQ(FIELD, kind());
    // DCHECK(!is_private());
    pub unsafe fn computed_name_var(&self) -> Ptr<Variable> { self.private_or_computed_name_proxy.var() }

    #[inline]
    pub unsafe fn set_private_name_proxy(&self, proxy: Ptr<VariableProxy>) {
        rt::dcheck!(self.is_private());
        if self.is_auto_accessor() {
            self.auto_accessor_info().set_property_private_name_proxy(proxy);
            return;
        }
        self.m().private_or_computed_name_proxy = proxy;
    }

    #[inline]
    // DCHECK(is_private());
    // DCHECK(!is_auto_accessor());
    pub unsafe fn private_name_var(&self) -> Ptr<Variable> { self.private_or_computed_name_proxy.var() }

    #[inline]
    // DCHECK(is_auto_accessor());
    // DCHECK_NOT_NULL(auto_accessor_info);
    pub unsafe fn auto_accessor_info(&self) -> Ptr<AutoAccessorInfo> { *self.auto_accessor_info_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteralStaticElement {
    pub kind: ClassLiteralStaticElementKind,
    pub property: Ptr<ClassLiteralProperty>,
}

impl ClassLiteralStaticElement {
    #[inline(always)]
    pub unsafe fn static_block_value(&self) -> Ptr<Ptr<Block>> { Ptr::new(&raw const self.property as *mut Ptr<Block>) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassLiteralStaticElementKind {
    PROPERTY,
    STATIC_BLOCK,
}

impl ClassLiteralStaticElement {
    #[inline]
    pub unsafe fn kind(self) -> ClassLiteralStaticElementKind { self.kind }

    #[inline]
    // DCHECK(kind() == PROPERTY);
    pub unsafe fn property(self) -> Ptr<ClassLiteralProperty> { self.property }

    #[inline]
    // DCHECK(kind() == STATIC_BLOCK);
    pub unsafe fn static_block(self) -> Ptr<Block> { *self.static_block_value() }

    #[inline]
    pub unsafe fn new(property: Ptr<ClassLiteralProperty>) -> Self {
        Self { kind: ClassLiteralStaticElementKind::PROPERTY, property }
    }

    #[inline]
    pub unsafe fn from_block(static_block: Ptr<Block>) -> Self {
        let this = Self { kind: ClassLiteralStaticElementKind::STATIC_BLOCK, property: Ptr::null() };
        *this.static_block_value().m() = static_block;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassMembersStatement {
    pub base: Statement,
    pub fields: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
}

rt::derives!(InitializeClassMembersStatement, base: Statement);

impl InitializeClassMembersStatement {
    #[inline]
    pub unsafe fn fields(self) -> Ptr<ZoneList<Ptr<ClassLiteralProperty>>> { self.fields }

    #[inline]
    pub unsafe fn new(fields: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::InitializeClassMembersStatement), fields }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassStaticElementsStatement {
    pub base: Statement,
    pub elements: Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>>,
}

rt::derives!(InitializeClassStaticElementsStatement, base: Statement);

impl InitializeClassStaticElementsStatement {
    #[inline]
    pub unsafe fn elements(self) -> Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>> { self.elements }

    #[inline]
    pub unsafe fn new(elements: Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::InitializeClassStaticElementsStatement), elements }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorGetterBody {
    pub base: Statement,
    pub name_proxy: Ptr<VariableProxy>,
}

rt::derives!(AutoAccessorGetterBody, base: Statement);

impl AutoAccessorGetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> Ptr<VariableProxy> { self.name_proxy }

    #[inline]
    pub unsafe fn new(name_proxy: Ptr<VariableProxy>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::AutoAccessorGetterBody), name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorSetterBody {
    pub base: Statement,
    pub name_proxy: Ptr<VariableProxy>,
}

rt::derives!(AutoAccessorSetterBody, base: Statement);

impl AutoAccessorSetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> Ptr<VariableProxy> { self.name_proxy }

    #[inline]
    pub unsafe fn new(name_proxy: Ptr<VariableProxy>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::AutoAccessorSetterBody), name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteral {
    pub base: Expression,
    pub end_position: i32,
    pub scope: Ptr<ClassScope>,
    pub extends: Ptr<Expression>,
    pub constructor: Ptr<FunctionLiteral>,
    pub public_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
    pub private_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
    pub static_initializer: Ptr<FunctionLiteral>,
    pub instance_members_initializer_function: Ptr<FunctionLiteral>,
    pub home_object: Ptr<Variable>,
    pub static_home_object: Ptr<Variable>,
}

rt::derives!(ClassLiteral, base: Expression);

impl ClassLiteral {
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<ClassScope> { self.scope }

    #[inline]
    pub unsafe fn extends(&self) -> Ptr<Expression> { self.extends }

    #[inline]
    pub unsafe fn constructor(&self) -> Ptr<FunctionLiteral> { self.constructor }

    #[inline]
    pub unsafe fn public_members(&self) -> Ptr<ZoneList<Ptr<ClassLiteralProperty>>> { self.public_members }

    #[inline]
    pub unsafe fn private_members(&self) -> Ptr<ZoneList<Ptr<ClassLiteralProperty>>> { self.private_members }

    #[inline]
    pub unsafe fn start_position(&self) -> i32 { self.position() }

    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.end_position }

    #[inline]
    pub unsafe fn is_anonymous_expression(&self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_anonymous_function_definition(&self) -> bool { self.is_anonymous_expression() }

    #[inline]
    pub unsafe fn static_initializer(&self) -> Ptr<FunctionLiteral> { self.static_initializer }

    #[inline]
    pub unsafe fn instance_members_initializer_function(&self) -> Ptr<FunctionLiteral> {
        self.instance_members_initializer_function
    }

    #[inline]
    pub unsafe fn home_object(&self) -> Ptr<Variable> { self.home_object }

    #[inline]
    pub unsafe fn static_home_object(&self) -> Ptr<Variable> { self.static_home_object }

    #[inline]
    pub unsafe fn construct(
        &self,
        scope: Ptr<ClassScope>,
        extends: Ptr<Expression>,
        constructor: Ptr<FunctionLiteral>,
        public_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        private_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        static_initializer: Ptr<FunctionLiteral>,
        instance_members_initializer_function: Ptr<FunctionLiteral>,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: Ptr<Variable>,
        static_home_object: Ptr<Variable>,
    ) {
        *self.p().cast::<Expression>().m() = Expression::new(start_position, AstNodeNodeType::ClassLiteral);
        self.m().end_position = end_position;
        self.m().scope = scope;
        self.m().extends = extends;
        self.m().constructor = constructor;
        self.m().public_members = public_members;
        self.m().private_members = private_members;
        self.m().static_initializer = static_initializer;
        self.m().instance_members_initializer_function = instance_members_initializer_function;
        self.m().home_object = home_object;
        self.m().static_home_object = static_home_object;
        self.m().bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(has_static_computed_names)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(is_anonymous);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunctionLiteral {
    pub base: Expression,
    pub name: Ptr<AstRawString>,
    pub extension: Ptr<Extension>,
}

rt::derives!(NativeFunctionLiteral, base: Expression);

impl NativeFunctionLiteral {
    #[inline]
    pub unsafe fn name(&self) -> DirectHandle<InternalizedString> { DirectHandle::from_handle(self.name.string()) }

    #[inline]
    pub unsafe fn extension(&self) -> Ptr<Extension> { self.extension }

    #[inline]
    pub unsafe fn new(name: Ptr<AstRawString>, extension: Ptr<Extension>, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::NativeFunctionLiteral), name, extension }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperPropertyReference {
    pub base: Expression,
    pub home_object: Ptr<VariableProxy>,
}

rt::derives!(SuperPropertyReference, base: Expression);

impl SuperPropertyReference {
    #[inline]
    pub unsafe fn home_object(self) -> Ptr<VariableProxy> { self.home_object }

    #[inline]
    pub unsafe fn new(home_object: Ptr<VariableProxy>, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::SuperPropertyReference), home_object }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperCallReference {
    pub base: Expression,
    pub new_target_var: Ptr<VariableProxy>,
    pub this_function_var: Ptr<VariableProxy>,
}

rt::derives!(SuperCallReference, base: Expression);

impl SuperCallReference {
    #[inline]
    pub unsafe fn new_target_var(&self) -> Ptr<VariableProxy> { self.new_target_var }

    #[inline]
    pub unsafe fn this_function_var(&self) -> Ptr<VariableProxy> { self.this_function_var }

    /// We take in ThisExpression* only as a proof that it was accessed.
    #[inline]
    // DCHECK(new_target_var->raw_name()->is_one_byte_equal_to(".new.target"));
    // DCHECK(this_function_var->raw_name()->is_one_byte_equal_to(".this_function"));
    pub unsafe fn new(new_target_var: Ptr<VariableProxy>, this_function_var: Ptr<VariableProxy>, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::SuperCallReference), new_target_var, this_function_var }
    }
}

/// This AST Node is used to represent a dynamic import call --
/// import(argument).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportCallExpression {
    pub base: Expression,
    pub specifier: Ptr<Expression>,
    pub phase: ModuleImportPhase,
    pub import_options: Ptr<Expression>,
}

rt::derives!(ImportCallExpression, base: Expression);

impl ImportCallExpression {
    #[inline]
    pub unsafe fn specifier(&self) -> Ptr<Expression> { self.specifier }

    #[inline]
    pub unsafe fn phase(&self) -> ModuleImportPhase { self.phase }

    #[inline]
    pub unsafe fn import_options(&self) -> Ptr<Expression> { self.import_options }

    #[inline]
    pub unsafe fn new(specifier: Ptr<Expression>, phase: ModuleImportPhase, pos: i32) -> Self {
        Self {
            base: Expression::new(pos, AstNodeNodeType::ImportCallExpression),
            specifier,
            phase,
            import_options: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn with_import_options(
        specifier: Ptr<Expression>,
        phase: ModuleImportPhase,
        import_options: Ptr<Expression>,
        pos: i32,
    ) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::ImportCallExpression), specifier, phase, import_options }
    }
}

/// This class is produced when parsing the () in arrow functions without any
/// arguments and is not actually a valid expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyParentheses {
    pub base: Expression,
}

rt::derives!(EmptyParentheses, base: Expression);

impl EmptyParentheses {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::EmptyParentheses) };
        this.mark_parenthesized();
        this
    }
}

/// Represents the spec operation `GetTemplateObject(templateLiteral)`
/// (defined at https://tc39.es/ecma262/#sec-gettemplateobject).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObject {
    pub base: Expression,
    pub cooked_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
    pub raw_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
}

rt::derives!(GetTemplateObject, base: Expression);

impl GetTemplateObject {
    #[inline]
    pub unsafe fn cooked_strings(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.cooked_strings }

    #[inline]
    pub unsafe fn raw_strings(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.raw_strings }

    #[inline]
    pub unsafe fn new(
        cooked_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
        raw_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
        pos: i32,
    ) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::GetTemplateObject), cooked_strings, raw_strings }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    pub string_parts: Ptr<ZoneList<Ptr<AstRawString>>>,
    pub substitutions: Ptr<ZoneList<Ptr<Expression>>>,
}

rt::derives!(TemplateLiteral, base: Expression);

impl TemplateLiteral {
    #[inline]
    pub unsafe fn string_parts(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.string_parts }

    #[inline]
    pub unsafe fn substitutions(&self) -> Ptr<ZoneList<Ptr<Expression>>> { self.substitutions }

    #[inline]
    pub unsafe fn new(
        parts: Ptr<ZoneList<Ptr<AstRawString>>>,
        substitutions: Ptr<ZoneList<Ptr<Expression>>>,
        pos: i32,
    ) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::TemplateLiteral), string_parts: parts, substitutions }
    }
}

// ----------------------------------------------------------------------------
// Basic visitor
// Sub-class should parametrize AstVisitor with itself, e.g.:
//   class SpecificVisitor : public AstVisitor<SpecificVisitor> { ... }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstVisitor<Subclass> {
    pub _empty: u8,
    pub _of: PhantomData<Subclass>,
}

impl<Subclass: Copy> AstVisitor<Subclass> {
    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<Subclass> { self.p().cast() }
}

// ----------------------------------------------------------------------------
// AstNode factory

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeFactory {
    /// This zone may be deallocated upon returning from parsing a function body
    /// which we can guarantee is not going to be compiled or have its AST
    /// inspected.
    /// See parse_function_literal in parser.cc for preconditions.
    pub zone: Ptr<Zone>,
    pub ast_value_factory: Ptr<AstValueFactory>,
    pub empty_statement: Ptr<EmptyStatement>,
    pub this_expression: Ptr<ThisExpression>,
    pub failure_expression: Ptr<FailureExpression>,
}

impl AstNodeFactory {
    #[inline]
    pub unsafe fn new(ast_value_factory: Ptr<AstValueFactory>, zone: Ptr<Zone>) -> Self {
        Self {
            zone,
            ast_value_factory,
            empty_statement: zone.make(EmptyStatement::new()),
            this_expression: zone.make(ThisExpression::new(NO_SOURCE_POSITION)),
            failure_expression: zone.make(FailureExpression::new()),
        }
    }

    #[inline]
    pub unsafe fn ast_node_factory(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn ast_value_factory(&self) -> Ptr<AstValueFactory> { self.ast_value_factory }

    #[inline]
    pub unsafe fn new_variable_declaration(&self, pos: i32) -> Ptr<VariableDeclaration> {
        self.zone.make(VariableDeclaration::new(pos, false))
    }

    #[inline]
    pub unsafe fn new_nested_variable_declaration(
        &self,
        scope: Ptr<Scope>,
        pos: i32,
    ) -> Ptr<NestedVariableDeclaration> {
        self.zone.make(NestedVariableDeclaration::new(scope, pos))
    }

    #[inline]
    pub unsafe fn new_function_declaration(&self, fun: Ptr<FunctionLiteral>, pos: i32) -> Ptr<FunctionDeclaration> {
        self.zone.make(FunctionDeclaration::new(fun, pos))
    }

    #[inline]
    pub unsafe fn new_block(&self, capacity: i32, ignore_completion_value: bool) -> Ptr<Block> {
        self.zone.make(Block::with_zone(self.zone, capacity, ignore_completion_value, false, false))
    }

    #[inline]
    pub unsafe fn new_block_bool(&self, ignore_completion_value: bool, is_breakable: bool) -> Ptr<Block> {
        self.zone.make(Block::new(ignore_completion_value, is_breakable, false))
    }

    #[inline]
    pub unsafe fn new_block_bool_statement(
        &self,
        ignore_completion_value: bool,
        statements: Ptr<ScopedList<Ptr<Statement>>>,
    ) -> Ptr<Block> {
        let result = self.new_block_bool(ignore_completion_value, false);
        result.initialize_statements(statements, self.zone);
        result
    }

    #[inline]
    pub unsafe fn new_parameter_initialization_block(&self, statements: Ptr<ScopedList<Ptr<Statement>>>) -> Ptr<Block> {
        let result = self.zone.make(Block::new(
            /* ignore_completion_value */ true, /* is_breakable */ false,
            /* is_initialization_block_for_parameters */ true,
        ));
        result.initialize_statements(statements, self.zone);
        result
    }

    #[inline]
    pub unsafe fn new_do_while_statement(&self, pos: i32) -> Ptr<DoWhileStatement> {
        self.zone.make(DoWhileStatement::new(pos))
    }

    #[inline]
    pub unsafe fn new_while_statement(&self, pos: i32) -> Ptr<WhileStatement> {
        self.zone.make(WhileStatement::new(pos))
    }

    #[inline]
    pub unsafe fn new_for_statement(&self, pos: i32) -> Ptr<ForStatement> { self.zone.make(ForStatement::new(pos)) }

    #[inline]
    pub unsafe fn new_switch_statement(&self, tag: Ptr<Expression>, pos: i32) -> Ptr<SwitchStatement> {
        self.zone.make(SwitchStatement::new(self.zone, tag, pos))
    }

    #[inline]
    pub unsafe fn new_for_each_statement(&self, visit_mode: VisitMode, pos: i32) -> Ptr<ForEachStatement> {
        match visit_mode {
            VisitMode::ENUMERATE => self.zone.make(ForInStatement::new(pos)).cast(),
            VisitMode::ITERATE => self.zone.make(ForOfStatement::new(pos, IteratorType::Normal)).cast(),
        }
    }

    #[inline]
    pub unsafe fn new_for_of_statement(&self, pos: i32, type_: IteratorType) -> Ptr<ForOfStatement> {
        self.zone.make(ForOfStatement::new(pos, type_))
    }

    #[inline]
    pub unsafe fn new_expression_statement(&self, expression: Ptr<Expression>, pos: i32) -> Ptr<ExpressionStatement> {
        self.zone.make(ExpressionStatement::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_continue_statement(&self, target: Ptr<IterationStatement>, pos: i32) -> Ptr<ContinueStatement> {
        self.zone.make(ContinueStatement::new(target, pos))
    }

    #[inline]
    pub unsafe fn new_break_statement(&self, target: Ptr<BreakableStatement>, pos: i32) -> Ptr<BreakStatement> {
        self.zone.make(BreakStatement::new(target, pos))
    }

    #[inline]
    pub unsafe fn new_return_statement(
        &self,
        expression: Ptr<Expression>,
        pos: i32,
        end_position: i32,
    ) -> Ptr<ReturnStatement> {
        self.zone.make(ReturnStatement::new(expression, ReturnStatementType::Normal, pos, end_position))
    }

    #[inline]
    pub unsafe fn new_async_return_statement(
        &self,
        expression: Ptr<Expression>,
        pos: i32,
        end_position: i32,
    ) -> Ptr<ReturnStatement> {
        self.zone.make(ReturnStatement::new(expression, ReturnStatementType::AsyncReturn, pos, end_position))
    }

    #[inline]
    pub unsafe fn new_with_statement(
        &self,
        scope: Ptr<Scope>,
        expression: Ptr<Expression>,
        statement: Ptr<Statement>,
        pos: i32,
    ) -> Ptr<WithStatement> {
        self.zone.make(WithStatement::new(scope, expression, statement, pos))
    }

    #[inline]
    pub unsafe fn new_if_statement(
        &self,
        condition: Ptr<Expression>,
        then_statement: Ptr<Statement>,
        else_statement: Ptr<Statement>,
        pos: i32,
    ) -> Ptr<IfStatement> {
        self.zone.make(IfStatement::new(condition, then_statement, else_statement, pos))
    }

    #[inline]
    pub unsafe fn new_try_catch_statement(
        &self,
        try_block: Ptr<Block>,
        scope: Ptr<Scope>,
        catch_block: Ptr<Block>,
        pos: i32,
    ) -> Ptr<TryCatchStatement> {
        self.zone.make(TryCatchStatement::new(try_block, scope, catch_block, CatchPrediction::CAUGHT, pos))
    }

    #[inline]
    pub unsafe fn new_try_finally_statement(
        &self,
        try_block: Ptr<Block>,
        finally_block: Ptr<Block>,
        pos: i32,
    ) -> Ptr<TryFinallyStatement> {
        self.zone.make(TryFinallyStatement::new(try_block, finally_block, pos))
    }

    #[inline]
    pub unsafe fn new_debugger_statement(&self, pos: i32) -> Ptr<DebuggerStatement> {
        self.zone.make(DebuggerStatement::new(pos))
    }

    #[inline]
    pub unsafe fn empty_statement(&self) -> Ptr<EmptyStatement> { self.empty_statement }

    #[inline]
    pub unsafe fn this_expression(&self) -> Ptr<ThisExpression> {
        // Clear any previously set "parenthesized" flag on this_expression so this
        // particular token does not inherit the it. The flag is used to check
        // during arrow function head parsing whether we came from parenthesized
        // exprssion parsing, since additional arrow function verification was done
        // there. It does not matter whether a flag is unset after arrow head
        // verification, so clearing at this point is fine.
        self.this_expression.clear_parenthesized();
        self.this_expression
    }

    #[inline]
    // DCHECK_NE(pos, NO_SOURCE_POSITION);
    pub unsafe fn new_this_expression(&self, pos: i32) -> Ptr<ThisExpression> {
        self.zone.make(ThisExpression::new(pos))
    }

    #[inline]
    pub unsafe fn failure_expression(&self) -> Ptr<FailureExpression> { self.failure_expression }

    #[inline]
    pub unsafe fn new_sloppy_block_function_statement(
        &self,
        pos: i32,
        var: Ptr<Variable>,
        init: TokenValue,
    ) -> Ptr<SloppyBlockFunctionStatement> {
        self.zone.make(SloppyBlockFunctionStatement::new(pos, var, init, self.empty_statement().cast()))
    }

    #[inline]
    pub unsafe fn new_case_clause(
        &self,
        label: Ptr<Expression>,
        statements: Ptr<ScopedList<Ptr<Statement>>>,
    ) -> Ptr<CaseClause> {
        self.zone.make_case_clause(self.zone, label, statements)
    }

    #[inline]
    // DCHECK_NOT_NULL(string);
    pub unsafe fn new_string_literal(&self, string: Ptr<AstRawString>, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_string(string, pos))
    }

    #[inline]
    // DCHECK_NOT_NULL(string);
    pub unsafe fn new_cons_string_literal(&self, string: Ptr<AstConsString>, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_string_ast_cons_string(string, pos))
    }

    #[inline]
    pub unsafe fn new_smi_literal(&self, number: i32, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::new(number, pos))
    }

    #[inline]
    pub unsafe fn new_bigint_literal(&self, bigint: AstBigInt, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_bigint(bigint, pos))
    }

    #[inline]
    pub unsafe fn new_boolean_literal(&self, b: bool, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_boolean(b, pos))
    }

    #[inline]
    pub unsafe fn new_null_literal(&self, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_type(LiteralType::Null, pos))
    }

    #[inline]
    pub unsafe fn new_undefined_literal(&self, pos: i32) -> Ptr<Literal> {
        self.zone.make(Literal::with_type(LiteralType::Undefined, pos))
    }

    #[inline]
    pub unsafe fn new_the_hole_literal(&self) -> Ptr<Literal> {
        self.zone.make(Literal::with_type(LiteralType::TheHole, NO_SOURCE_POSITION))
    }

    #[inline]
    pub unsafe fn new_object_literal(
        &self,
        properties: Ptr<ScopedList<Ptr<ObjectLiteralProperty>>>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: Ptr<Variable>,
    ) -> Ptr<ObjectLiteral> {
        self.zone.make_object_literal(
            self.zone,
            properties,
            boilerplate_properties,
            pos,
            has_rest_property,
            home_object,
        )
    }

    #[inline]
    pub unsafe fn new_object_literal_property_object_literal_property_kind(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> Ptr<ObjectLiteralProperty> {
        self.zone.make_object_literal_property_expression(key, value, kind, is_computed_name)
    }

    #[inline]
    pub unsafe fn new_object_literal_property(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        is_computed_name: bool,
    ) -> Ptr<ObjectLiteralProperty> {
        self.zone.make_object_literal_property_ast_value_factory(self.ast_value_factory, key, value, is_computed_name)
    }

    #[inline]
    pub unsafe fn new_regexp_literal(&self, pattern: Ptr<AstRawString>, flags: i32, pos: i32) -> Ptr<RegExpLiteral> {
        self.zone.make(RegExpLiteral::new(pattern, flags, pos))
    }

    #[inline]
    pub unsafe fn new_array_literal(
        &self,
        values: Ptr<ScopedList<Ptr<Expression>>>,
        first_spread_index: i32,
        pos: i32,
    ) -> Ptr<ArrayLiteral> {
        self.zone.make_array_literal(self.zone, values, first_spread_index, pos)
    }

    #[inline]
    pub unsafe fn new_variable_proxy(&self, var: Ptr<Variable>, start_position: i32) -> Ptr<VariableProxy> {
        self.zone.make_variable_proxy_variable(var, start_position)
    }

    #[inline]
    // DCHECK_NOT_NULL(name);
    pub unsafe fn new_variable_proxy_ast_raw_string(
        &self,
        name: Ptr<AstRawString>,
        variable_kind: VariableKind,
        start_position: i32,
    ) -> Ptr<VariableProxy> {
        self.zone.make(VariableProxy::new(name, variable_kind, start_position))
    }

    /// Recreates the VariableProxy in this Zone.
    #[inline]
    pub unsafe fn copy_variable_proxy(&self, proxy: Ptr<VariableProxy>) -> Ptr<VariableProxy> {
        self.zone.make_variable_proxy_variable_proxy(proxy)
    }

    #[inline]
    pub unsafe fn copy_variable(&self, variable: Ptr<Variable>) -> Ptr<Variable> { self.zone.make_variable(variable) }

    #[inline]
    pub unsafe fn new_optional_chain(&self, expression: Ptr<Expression>) -> Ptr<OptionalChain> {
        self.zone.make(OptionalChain::new(expression))
    }

    #[inline]
    pub unsafe fn new_property(
        &self,
        obj: Ptr<Expression>,
        key: Ptr<Expression>,
        pos: i32,
        optional_chain: bool,
    ) -> Ptr<Property> {
        self.zone.make(Property::new(obj, key, pos, optional_chain))
    }

    #[inline]
    pub unsafe fn new_call(
        &self,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> Ptr<Call> {
        rt::dcheck!(!(eval_scope_info_index > 0) || !optional_chain);
        self.zone.make_call_bool(
            self.zone,
            expression,
            arguments,
            pos,
            has_spread,
            eval_scope_info_index,
            optional_chain,
        )
    }

    #[inline]
    pub unsafe fn new_super_call_forward_args(
        &self,
        expression: Ptr<SuperCallReference>,
        pos: i32,
    ) -> Ptr<SuperCallForwardArgs> {
        self.zone.make(SuperCallForwardArgs::new(self.zone, expression, pos))
    }

    #[inline]
    pub unsafe fn new_tagged_template(
        &self,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<Call> {
        self.zone.make_call_tagged_template_tag(self.zone, expression, arguments, pos, TaggedTemplateTag::True)
    }

    #[inline]
    pub unsafe fn new_call_new(
        &self,
        expression: Ptr<Expression>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
        has_spread: bool,
    ) -> Ptr<CallNew> {
        self.zone.make_call_new(self.zone, expression, arguments, pos, has_spread)
    }

    #[inline]
    pub unsafe fn new_call_runtime(
        &self,
        id: FunctionId,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<CallRuntime> {
        let a = Runtime::function_for_id(id);
        self.zone.make(CallRuntime::new(self.zone, a, arguments, pos))
    }

    #[inline]
    pub unsafe fn new_call_runtime_runtime_function(
        &self,
        function: Ptr<RuntimeFunction>,
        arguments: Ptr<ScopedList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<CallRuntime> {
        self.zone.make(CallRuntime::new(self.zone, function, arguments, pos))
    }

    #[inline]
    pub unsafe fn new_unary_operation(
        &self,
        op: TokenValue,
        expression: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<UnaryOperation> {
        self.zone.make(UnaryOperation::new(op, expression, pos))
    }

    #[inline]
    pub unsafe fn new_binary_operation(
        &self,
        op: TokenValue,
        left: Ptr<Expression>,
        right: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<BinaryOperation> {
        self.zone.make(BinaryOperation::new(op, left, right, pos))
    }

    #[inline]
    pub unsafe fn new_nary_operation(
        &self,
        op: TokenValue,
        first: Ptr<Expression>,
        initial_subsequent_size: usize,
    ) -> Ptr<NaryOperation> {
        self.zone.make(NaryOperation::new(self.zone, op, first, initial_subsequent_size))
    }

    #[inline]
    pub unsafe fn new_count_operation(
        &self,
        op: TokenValue,
        is_prefix: bool,
        expr: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<CountOperation> {
        self.zone.make(CountOperation::new(op, is_prefix, expr, pos))
    }

    #[inline]
    pub unsafe fn new_compare_operation(
        &self,
        op: TokenValue,
        left: Ptr<Expression>,
        right: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<CompareOperation> {
        self.zone.make(CompareOperation::new(op, left, right, pos))
    }

    #[inline]
    pub unsafe fn new_spread(&self, expression: Ptr<Expression>, pos: i32, expr_pos: i32) -> Ptr<Spread> {
        self.zone.make(Spread::new(expression, pos, expr_pos))
    }

    #[inline]
    pub unsafe fn new_conditional_chain(&self, initial_size: usize, pos: i32) -> Ptr<ConditionalChain> {
        self.zone.make(ConditionalChain::new(self.zone, initial_size, pos))
    }

    #[inline]
    pub unsafe fn new_conditional(
        &self,
        condition: Ptr<Expression>,
        then_expression: Ptr<Expression>,
        else_expression: Ptr<Expression>,
        position: i32,
    ) -> Ptr<Conditional> {
        self.zone.make(Conditional::new(condition, then_expression, else_expression, position))
    }

    #[inline]
    pub unsafe fn new_assignment(
        &self,
        op: TokenValue,
        target: Ptr<Expression>,
        value: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<Assignment> {
        rt::dcheck!(Token::is_assignment_op(op));
        rt::dcheck!(!target.is_null());
        rt::dcheck!(!value.is_null());
        if matches!(op, TokenValue::Assign | TokenValue::Init) {
            self.zone.make_assignment(AstNodeNodeType::Assignment, op, target, value, pos)
        } else {
            self.zone
                .make_compound_assignment(
                    op,
                    target,
                    value,
                    pos,
                    self.new_binary_operation(Token::binary_op_for_assignment(op), target, value, pos.wrapping_add(1)),
                )
                .cast()
        }
    }

    #[inline]
    pub unsafe fn new_yield(
        &self,
        mut expression: Ptr<Expression>,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> Ptr<Suspend> {
        if expression.is_null() {
            expression = self.new_undefined_literal(pos).cast();
        }
        self.zone.make(Yield::new(expression, pos, on_abrupt_resume)).cast()
    }

    #[inline]
    pub unsafe fn new_yield_star(&self, expression: Ptr<Expression>, pos: i32) -> Ptr<YieldStar> {
        self.zone.make(YieldStar::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_await(&self, mut expression: Ptr<Expression>, pos: i32) -> Ptr<Await> {
        if expression.is_null() {
            expression = self.new_undefined_literal(pos).cast();
        }
        self.zone.make(Await::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_throw(&self, exception: Ptr<Expression>, pos: i32) -> Ptr<Throw> {
        self.zone.make(Throw::new(exception, pos))
    }

    #[inline]
    pub unsafe fn new_function_literal(
        &self,
        name: Ptr<AstRawString>,
        scope: Ptr<DeclarationScope>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        has_duplicate_parameters: ParameterFlag,
        function_syntax_kind: FunctionSyntaxKind,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: Ptr<ProducedPreparseData>,
    ) -> Ptr<FunctionLiteral> {
        let a = if !name.is_null() {
            self.ast_value_factory.new_cons_string_with_str(name)
        } else {
            Ptr::<AstConsString>::null()
        };
        self.zone.make_function_literal(
            self.zone,
            a,
            self.ast_value_factory,
            scope,
            body,
            expected_property_count,
            parameter_count,
            function_length,
            function_syntax_kind,
            has_duplicate_parameters,
            eager_compile_hint,
            position,
            has_braces,
            function_literal_id,
            produced_preparse_data,
        )
    }

    /// Creates a FunctionLiteral representing a top-level script, the
    /// result of an eval (top-level or otherwise), or the result of calling
    /// the Function constructor.
    #[inline]
    pub unsafe fn new_script_or_eval_function_literal(
        &self,
        scope: Ptr<DeclarationScope>,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        expected_property_count: i32,
        parameter_count: i32,
    ) -> Ptr<FunctionLiteral> {
        // has_braces
        self.zone.make_function_literal(
            self.zone,
            self.ast_value_factory.empty_cons_string(),
            self.ast_value_factory,
            scope,
            body,
            expected_property_count,
            parameter_count,
            parameter_count,
            FunctionSyntaxKind::AnonymousExpression,
            ParameterFlag::NoDuplicateParameters,
            EagerCompileHint::ShouldLazyCompile,
            0,
            false,
            FUNCTION_LITERAL_ID_TOP_LEVEL,
            Ptr::null(),
        )
    }

    #[inline]
    pub unsafe fn new_auto_accessor_info(
        &self,
        generated_getter: Ptr<FunctionLiteral>,
        generated_setter: Ptr<FunctionLiteral>,
        accessor_storage_name_proxy: Ptr<VariableProxy>,
    ) -> Ptr<AutoAccessorInfo> {
        self.zone.make(AutoAccessorInfo::new(generated_getter, generated_setter, accessor_storage_name_proxy))
    }

    #[inline]
    pub unsafe fn new_class_literal_property(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> Ptr<ClassLiteralProperty> {
        self.zone.make_class_literal_property_class_literal_property_kind(
            key,
            value,
            kind,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    #[inline]
    pub unsafe fn new_class_literal_property_auto_accessor_info(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        auto_accessor_info: Ptr<AutoAccessorInfo>,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> Ptr<ClassLiteralProperty> {
        self.zone.make_class_literal_property_auto_accessor_info(
            key,
            value,
            auto_accessor_info,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    #[inline]
    pub unsafe fn new_class_literal_static_element(
        &self,
        property: Ptr<ClassLiteralProperty>,
    ) -> Ptr<ClassLiteralStaticElement> {
        self.zone.make(ClassLiteralStaticElement::new(property))
    }

    #[inline]
    pub unsafe fn new_class_literal_static_element_block(
        &self,
        static_block: Ptr<Block>,
    ) -> Ptr<ClassLiteralStaticElement> {
        self.zone.make(ClassLiteralStaticElement::from_block(static_block))
    }

    #[inline]
    pub unsafe fn new_class_literal(
        &self,
        scope: Ptr<ClassScope>,
        extends: Ptr<Expression>,
        constructor: Ptr<FunctionLiteral>,
        public_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        private_members: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        static_initializer: Ptr<FunctionLiteral>,
        instance_members_initializer_function: Ptr<FunctionLiteral>,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: Ptr<Variable>,
        static_home_object: Ptr<Variable>,
    ) -> Ptr<ClassLiteral> {
        self.zone.make_class_literal(
            scope,
            extends,
            constructor,
            public_members,
            private_members,
            static_initializer,
            instance_members_initializer_function,
            start_position,
            end_position,
            has_static_computed_names,
            is_anonymous,
            home_object,
            static_home_object,
        )
    }

    #[inline]
    pub unsafe fn new_native_function_literal(
        &self,
        name: Ptr<AstRawString>,
        extension: Ptr<Extension>,
        pos: i32,
    ) -> Ptr<NativeFunctionLiteral> {
        self.zone.make(NativeFunctionLiteral::new(name, extension, pos))
    }

    #[inline]
    pub unsafe fn new_super_property_reference(
        &self,
        home_object_var: Ptr<VariableProxy>,
        pos: i32,
    ) -> Ptr<SuperPropertyReference> {
        self.zone.make(SuperPropertyReference::new(home_object_var, pos))
    }

    #[inline]
    pub unsafe fn new_super_call_reference(
        &self,
        new_target_var: Ptr<VariableProxy>,
        this_function_var: Ptr<VariableProxy>,
        pos: i32,
    ) -> Ptr<SuperCallReference> {
        self.zone.make(SuperCallReference::new(new_target_var, this_function_var, pos))
    }

    #[inline]
    pub unsafe fn new_empty_parentheses(&self, pos: i32) -> Ptr<EmptyParentheses> {
        self.zone.make(EmptyParentheses::new(pos))
    }

    #[inline]
    pub unsafe fn new_get_template_object(
        &self,
        cooked_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
        raw_strings: Ptr<ZoneList<Ptr<AstRawString>>>,
        pos: i32,
    ) -> Ptr<GetTemplateObject> {
        self.zone.make(GetTemplateObject::new(cooked_strings, raw_strings, pos))
    }

    #[inline]
    pub unsafe fn new_template_literal(
        &self,
        string_parts: Ptr<ZoneList<Ptr<AstRawString>>>,
        substitutions: Ptr<ZoneList<Ptr<Expression>>>,
        pos: i32,
    ) -> Ptr<TemplateLiteral> {
        self.zone.make(TemplateLiteral::new(string_parts, substitutions, pos))
    }

    #[inline]
    pub unsafe fn new_import_call_expression(
        &self,
        specifier: Ptr<Expression>,
        phase: ModuleImportPhase,
        pos: i32,
    ) -> Ptr<ImportCallExpression> {
        self.zone.make(ImportCallExpression::new(specifier, phase, pos))
    }

    #[inline]
    pub unsafe fn new_import_call_expression_expression(
        &self,
        specifier: Ptr<Expression>,
        phase: ModuleImportPhase,
        import_options: Ptr<Expression>,
        pos: i32,
    ) -> Ptr<ImportCallExpression> {
        self.zone.make(ImportCallExpression::with_import_options(specifier, phase, import_options, pos))
    }

    #[inline]
    pub unsafe fn new_initialize_class_members_statement(
        &self,
        args: Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
        pos: i32,
    ) -> Ptr<InitializeClassMembersStatement> {
        self.zone.make(InitializeClassMembersStatement::new(args, pos))
    }

    #[inline]
    pub unsafe fn new_initialize_class_static_elements_statement(
        &self,
        args: Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>>,
        pos: i32,
    ) -> Ptr<InitializeClassStaticElementsStatement> {
        self.zone.make(InitializeClassStaticElementsStatement::new(args, pos))
    }

    #[inline]
    pub unsafe fn new_auto_accessor_getter_body(
        &self,
        name_proxy: Ptr<VariableProxy>,
        pos: i32,
    ) -> Ptr<AutoAccessorGetterBody> {
        self.zone.make(AutoAccessorGetterBody::new(name_proxy, pos))
    }

    #[inline]
    pub unsafe fn new_auto_accessor_setter_body(
        &self,
        name_proxy: Ptr<VariableProxy>,
        pos: i32,
    ) -> Ptr<AutoAccessorSetterBody> {
        self.zone.make(AutoAccessorSetterBody::new(name_proxy, pos))
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

impl AstNode {
    #[inline(always)]
    pub unsafe fn as_array_literal(&self) -> Ptr<ArrayLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ArrayLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_array_literal_mut(&self) -> Ptr<ArrayLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ArrayLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_assignment(&self) -> Ptr<Assignment> {
        if matches!(self.node_type(), AstNodeNodeType::Assignment) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_binary_operation(&self) -> Ptr<BinaryOperation> {
        if matches!(self.node_type(), AstNodeNodeType::BinaryOperation) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_block(&self) -> Ptr<Block> {
        if matches!(self.node_type(), AstNodeNodeType::Block) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_call(&self) -> Ptr<Call> {
        if matches!(self.node_type(), AstNodeNodeType::Call) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_class_literal(&self) -> Ptr<ClassLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ClassLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_class_literal_mut(&self) -> Ptr<ClassLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ClassLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_conditional(&self) -> Ptr<Conditional> {
        if matches!(self.node_type(), AstNodeNodeType::Conditional) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_conditional_chain(&self) -> Ptr<ConditionalChain> {
        if matches!(self.node_type(), AstNodeNodeType::ConditionalChain) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_expression_statement(&self) -> Ptr<ExpressionStatement> {
        if matches!(self.node_type(), AstNodeNodeType::ExpressionStatement) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_function_declaration(&self) -> Ptr<FunctionDeclaration> {
        if matches!(self.node_type(), AstNodeNodeType::FunctionDeclaration) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_function_literal_mut(&self) -> Ptr<FunctionLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::FunctionLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_function_literal(&self) -> Ptr<FunctionLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::FunctionLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_if_statement(&self) -> Ptr<IfStatement> {
        if matches!(self.node_type(), AstNodeNodeType::IfStatement) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_literal_mut(&self) -> Ptr<Literal> {
        if matches!(self.node_type(), AstNodeNodeType::Literal) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_literal(&self) -> Ptr<Literal> {
        if matches!(self.node_type(), AstNodeNodeType::Literal) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_nary_operation(&self) -> Ptr<NaryOperation> {
        if matches!(self.node_type(), AstNodeNodeType::NaryOperation) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_object_literal_mut(&self) -> Ptr<ObjectLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ObjectLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_object_literal(&self) -> Ptr<ObjectLiteral> {
        if matches!(self.node_type(), AstNodeNodeType::ObjectLiteral) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_optional_chain(&self) -> Ptr<OptionalChain> {
        if matches!(self.node_type(), AstNodeNodeType::OptionalChain) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_property(&self) -> Ptr<Property> {
        if matches!(self.node_type(), AstNodeNodeType::Property) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_return_statement(&self) -> Ptr<ReturnStatement> {
        if matches!(self.node_type(), AstNodeNodeType::ReturnStatement) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_spread(&self) -> Ptr<Spread> {
        if matches!(self.node_type(), AstNodeNodeType::Spread) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_super_call_reference(&self) -> Ptr<SuperCallReference> {
        if matches!(self.node_type(), AstNodeNodeType::SuperCallReference) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_super_property_reference(&self) -> Ptr<SuperPropertyReference> {
        if matches!(self.node_type(), AstNodeNodeType::SuperPropertyReference) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_switch_statement(&self) -> Ptr<SwitchStatement> {
        if matches!(self.node_type(), AstNodeNodeType::SwitchStatement) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_throw(&self) -> Ptr<Throw> {
        if matches!(self.node_type(), AstNodeNodeType::Throw) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_unary_operation(&self) -> Ptr<UnaryOperation> {
        if matches!(self.node_type(), AstNodeNodeType::UnaryOperation) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_variable_declaration(&self) -> Ptr<VariableDeclaration> {
        if matches!(self.node_type(), AstNodeNodeType::VariableDeclaration) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_variable_proxy(&self) -> Ptr<VariableProxy> {
        if matches!(self.node_type(), AstNodeNodeType::VariableProxy) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn as_variable_proxy_mut(&self) -> Ptr<VariableProxy> {
        if matches!(self.node_type(), AstNodeNodeType::VariableProxy) { self.p().cast() } else { Ptr::null() }
    }

    #[inline(always)]
    pub unsafe fn is_array_literal(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ArrayLiteral) }

    #[inline(always)]
    pub unsafe fn is_assignment(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Assignment) }

    #[inline(always)]
    pub unsafe fn is_binary_operation(self) -> bool { matches!(self.node_type(), AstNodeNodeType::BinaryOperation) }

    #[inline(always)]
    pub unsafe fn is_block(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Block) }

    #[inline(always)]
    pub unsafe fn is_call(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Call) }

    #[inline(always)]
    pub unsafe fn is_call_new(self) -> bool { matches!(self.node_type(), AstNodeNodeType::CallNew) }

    #[inline(always)]
    pub unsafe fn is_class_literal(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ClassLiteral) }

    #[inline(always)]
    pub unsafe fn is_conditional_chain(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ConditionalChain) }

    #[inline(always)]
    pub unsafe fn is_empty_parentheses(self) -> bool { matches!(self.node_type(), AstNodeNodeType::EmptyParentheses) }

    #[inline(always)]
    pub unsafe fn is_empty_statement(self) -> bool { matches!(self.node_type(), AstNodeNodeType::EmptyStatement) }

    #[inline(always)]
    pub unsafe fn is_expression_statement(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::ExpressionStatement)
    }

    #[inline(always)]
    pub unsafe fn is_function_declaration(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::FunctionDeclaration)
    }

    #[inline(always)]
    pub unsafe fn is_function_literal(self) -> bool { matches!(self.node_type(), AstNodeNodeType::FunctionLiteral) }

    #[inline(always)]
    pub unsafe fn is_if_statement(self) -> bool { matches!(self.node_type(), AstNodeNodeType::IfStatement) }

    #[inline(always)]
    pub unsafe fn is_import_call_expression(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::ImportCallExpression)
    }

    #[inline(always)]
    pub unsafe fn is_literal(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Literal) }

    #[inline(always)]
    pub unsafe fn is_nary_operation(self) -> bool { matches!(self.node_type(), AstNodeNodeType::NaryOperation) }

    #[inline(always)]
    pub unsafe fn is_object_literal(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ObjectLiteral) }

    #[inline(always)]
    pub unsafe fn is_optional_chain(self) -> bool { matches!(self.node_type(), AstNodeNodeType::OptionalChain) }

    #[inline(always)]
    pub unsafe fn is_property(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Property) }

    #[inline(always)]
    pub unsafe fn is_return_statement(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ReturnStatement) }

    #[inline(always)]
    pub unsafe fn is_spread(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Spread) }

    #[inline(always)]
    pub unsafe fn is_super_call_reference(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::SuperCallReference)
    }

    #[inline(always)]
    pub unsafe fn is_super_property_reference(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::SuperPropertyReference)
    }

    #[inline(always)]
    pub unsafe fn is_this_expression(self) -> bool { matches!(self.node_type(), AstNodeNodeType::ThisExpression) }

    #[inline(always)]
    pub unsafe fn is_throw(self) -> bool { matches!(self.node_type(), AstNodeNodeType::Throw) }

    #[inline(always)]
    pub unsafe fn is_variable_declaration(self) -> bool {
        matches!(self.node_type(), AstNodeNodeType::VariableDeclaration)
    }

    #[inline(always)]
    pub unsafe fn is_variable_proxy(self) -> bool { matches!(self.node_type(), AstNodeNodeType::VariableProxy) }

    #[inline(always)]
    pub unsafe fn is_failure_expression(self) -> bool { matches!(self.node_type(), AstNodeNodeType::FailureExpression) }

    pub unsafe fn as_iteration_statement(&self) -> Ptr<IterationStatement> {
        match self.node_type() {
            AstNodeNodeType::DoWhileStatement => self.p().cast(),
            AstNodeNodeType::WhileStatement => self.p().cast(),
            AstNodeNodeType::ForStatement => self.p().cast(),
            AstNodeNodeType::ForInStatement => self.p().cast::<ForInStatement>().base.base.p(),
            AstNodeNodeType::ForOfStatement => self.p().cast::<ForOfStatement>().base.base.p(),
            _ => Ptr::null(),
        }
    }

    pub unsafe fn as_materialized_literal(&self) -> Ptr<MaterializedLiteral> {
        match self.node_type() {
            AstNodeNodeType::RegExpLiteral => self.p().cast(),
            AstNodeNodeType::ObjectLiteral => self.p().cast::<ObjectLiteral>().base.base.p(),
            AstNodeNodeType::ArrayLiteral => self.p().cast::<ArrayLiteral>().base.base.p(),
            _ => Ptr::null(),
        }
    }
}

impl Expression {
    /// True iff the expression is a literal represented as a smi.
    pub unsafe fn is_smi_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::Smi)
    }

    pub unsafe fn is_number_literal(&self) -> bool { self.is_literal() && self.as_literal().is_number() }

    /// True iff the expression is a string literal.
    pub unsafe fn is_string_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::String)
    }

    /// True iff the expression is a cons string literal.
    pub unsafe fn is_cons_string_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::ConsString)
    }

    /// Symbols that cannot be parsed as array indices are considered property
    /// names.  We do not treat symbols that can be array indexes as property
    /// names because [] for string objects is handled only by keyed ICs.
    pub unsafe fn is_property_name(&self) -> bool { self.is_literal() && self.as_literal().is_property_name() }

    /// True iff the expression is the null literal.
    pub unsafe fn is_null_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::Null)
    }

    pub unsafe fn is_boolean_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::Boolean)
    }

    /// True iff the expression is the hole literal.
    pub unsafe fn is_the_hole_literal(&self) -> bool {
        self.is_literal() && matches!(self.as_literal().type_(), LiteralType::TheHole)
    }

    pub unsafe fn is_compile_time_value(&self) -> bool {
        if self.is_literal() {
            return true;
        }
        let literal = self.as_materialized_literal();
        if literal.is_null() {
            return false;
        }
        literal.is_simple()
    }

    /// True if we can prove that the expression is the undefined literal. Note
    /// that this also checks for loads of the global "undefined" variable.
    pub unsafe fn is_undefined_literal(&self) -> bool {
        if self.is_literal() && matches!(self.as_literal().type_(), LiteralType::Undefined) {
            return true;
        }
        let var_proxy = self.as_variable_proxy();
        if var_proxy.is_null() {
            return false;
        }
        let var = var_proxy.var();
        // The global identifier "undefined" is immutable. Everything
        // else could be reassigned.
        !var.is_null() && var.is_unallocated() && var_proxy.raw_name().is_one_byte_equal_to(c"undefined".p())
    }

    /// True if a literal and not null or undefined.
    pub unsafe fn is_literal_but_not_null_or_undefined(&self) -> bool {
        self.is_literal() && !self.is_null_or_undefined_literal()
    }

    /// Helpers for ToBoolean conversion.
    pub unsafe fn to_boolean_is_true(&self) -> bool { self.is_literal() && self.as_literal().to_boolean_is_true() }

    pub unsafe fn to_boolean_is_false(&self) -> bool { self.is_literal() && self.as_literal().to_boolean_is_false() }

    /// True iff the expression is a private name.
    pub unsafe fn is_private_name(&self) -> bool {
        self.is_variable_proxy() && self.as_variable_proxy().is_private_name()
    }

    /// True iff the expression is a valid reference expression.
    pub unsafe fn is_valid_reference_expression(&self) -> bool {
        self.is_property() || (self.is_variable_proxy() && self.as_variable_proxy().is_valid_reference_expression())
    }

    /// True iff the expression is a class or function expression without
    /// a syntactic name.
    pub unsafe fn is_anonymous_function_definition(&self) -> bool {
        (self.is_function_literal() && self.as_function_literal().is_anonymous_function_definition())
            || (self.is_class_literal() && self.as_class_literal().is_anonymous_function_definition())
    }

    /// True iff the expression is a concise method definition.
    pub unsafe fn is_concise_method_definition(&self) -> bool {
        self.is_function_literal() && is_concise_method(self.as_function_literal().kind())
    }

    /// True iff the expression is an accessor function definition.
    pub unsafe fn is_accessor_function_definition(&self) -> bool {
        self.is_function_literal() && is_accessor_function(self.as_function_literal().kind())
    }
}

impl VariableProxy {
    pub unsafe fn construct_with_var(&self, var: Ptr<Variable>, start_position: i32) {
        *self.p().cast::<Expression>().m() = Expression::new(start_position, AstNodeNodeType::VariableProxy);
        self.m().raw_name = var.raw_name();
        self.m().next_unresolved = Ptr::null();
        rt::dcheck!(!var.is_this());
        self.m().bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(false)
            | <BitField<HoleCheckMode, 12, 1>>::encode(HoleCheckMode::Elided);
        self.bind_to(var, BindingMode::MarkUse);
    }

    pub unsafe fn construct(&self, copy_from: Ptr<Self>) {
        *self.p().cast::<Expression>().m() = Expression::new(copy_from.position(), AstNodeNodeType::VariableProxy);
        self.m().next_unresolved = Ptr::null();
        self.m().bit_field = copy_from.bit_field;
        rt::dcheck!(!copy_from.is_resolved());
        self.m().raw_name = copy_from.raw_name;
    }

    /// Bind this proxy to the variable var.
    pub unsafe fn bind_to(&self, var: Ptr<Variable>, mode: BindingMode) {
        rt::dcheck!(self.raw_name() == var.raw_name());
        self.set_var(var);
        self.set_is_resolved();
        if matches!(mode, BindingMode::MarkUse) {
            var.set_is_used();
        }
        if self.is_assigned() {
            var.set_maybe_assigned_2();
        }
    }
}

impl Assignment {
    pub unsafe fn construct(
        &self,
        node_type: AstNodeNodeType,
        op: TokenValue,
        target: Ptr<Expression>,
        value: Ptr<Expression>,
        pos: i32,
    ) {
        *self.p().cast::<Expression>().m() = Expression::new(pos, node_type);
        self.m().target = target;
        self.m().value = value;
        self.m().bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
    }
}

impl FunctionLiteral {
    /// This should only be called if we don't have a shared function info yet.
    pub unsafe fn set_raw_inferred_name(&self, raw_inferred_name: Ptr<AstConsString>) {
        rt::dcheck!(!raw_inferred_name.is_null());
        rt::dcheck!(self.shared_function_info.base.is_null());
        self.m().raw_inferred_name = raw_inferred_name;
        self.scope().set_has_inferred_function_name(true);
    }

    pub unsafe fn get_inferred_name_isolate(&self, isolate: Ptr<Isolate>) -> Handle_2<String> {
        if !self.raw_inferred_name.is_null() {
            return self.raw_inferred_name.get_string(isolate);
        }
        rt::dcheck!(!self.shared_function_info.base.is_null());
        handle(self.shared_function_info.inferred_name(), isolate)
    }

    pub unsafe fn set_shared_function_info(&self, shared_function_info: Handle_2<SharedFunctionInfo>) {
        rt::dcheck!(self.shared_function_info.base.is_null());
        check_eq!(
            shared_function_info.function_literal_id(RELAXED_LOAD),
            self.function_literal_id,
            c"shared_function_info->function_literal_id(kRelaxedLoad) == function_literal_id_"
        );
        self.m().shared_function_info = shared_function_info;
    }

    pub unsafe fn should_eager_compile(&self) -> bool { self.scope().should_eager_compile() }

    pub unsafe fn set_should_eager_compile(&self) { self.scope().set_should_eager_compile(); }

    pub unsafe fn allows_lazy_compilation(&self) -> bool { self.scope().allows_lazy_compilation() }

    pub unsafe fn start_position(&self) -> i32 { self.scope().start_position() }

    pub unsafe fn end_position(&self) -> i32 { self.scope().end_position() }

    pub unsafe fn is_hoisted_in_context(&self) -> bool { self.scope.is_hoisted_in_context() }

    pub unsafe fn language_mode(&self) -> LanguageMode { self.scope().language_mode() }

    pub unsafe fn kind(&self) -> FunctionKind { self.scope().function_kind() }

    /// Returns either name or inferred name as a cstring.
    pub unsafe fn get_debug_name(&self) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        let cons_string: Ptr<AstConsString> = if !self.raw_name.is_null() && !self.raw_name.is_empty() {
            self.raw_name
        } else if !self.raw_inferred_name.is_null() && !self.raw_inferred_name.is_empty() {
            self.raw_inferred_name
        } else if !self.shared_function_info.base.is_null() {
            return self.shared_function_info.inferred_name().to_c_string(Ptr::null());
        } else {
            let empty_str = rt::operator_new_array(size_of::<[i8; 1]>()).cast::<i8>();
            *empty_str.add(0).m() = 0;
            return UniquePtrArray::with_ptr(empty_str);
        };
        // TODO(rmcilroy): Deal with two-character strings.
        rt::scoped!(vector<i8, allocator<i8>>, result_vec = vector::<i8, allocator<i8>>::new());
        rt::object!(ForwardListAstRawString, strings = cons_string.to_raw_strings());
        let begin = strings.begin_mut();
        let end = strings.end_mut();
        while ne(begin, end) {
            let string = *begin.deref();
            if !string.is_one_byte() {
                break;
            }
            let mut i: i32 = 0;
            while i < string.length() {
                result_vec.push_back_move(*string.raw_data().offset(i as isize) as i8);
                i += 1;
            }
            begin.inc();
        }
        let mut result = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(result_vec.size().wrapping_add(1), 0)).cast(),
        );
        let _result = rt::guard(result.p());
        if result_vec.size() != 0 {
            rt::memcpy(
                result.get().cast::<rt::c_void>(),
                result_vec.data_mut().cast::<rt::c_void>(),
                result_vec.size(),
            );
        }
        *result.index(result_vec.size()).m() = 0;
        core::mem::forget(_result);
        result
    }

    pub unsafe fn private_name_lookup_skips_outer_class(&self) -> bool {
        self.scope().private_name_lookup_skips_outer_class()
    }

    pub unsafe fn class_scope_has_private_brand(&self) -> bool { self.scope().class_scope_has_private_brand() }

    pub unsafe fn set_class_scope_has_private_brand(&self, value: bool) {
        self.scope().set_class_scope_has_private_brand(value);
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn construct(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) {
        *self.p().cast::<LiteralProperty>().m() = LiteralProperty::new(key, value, is_computed_name);
        self.m().kind = kind;
        self.m().emit_store = true;
        self.m().is_first_instance_of_key = true;
        self.m().is_complementary_accessor_candidate = false;
        self.m().value_index = -1;
    }

    pub unsafe fn construct_with_ast_value_factory(
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        is_computed_name: bool,
    ) {
        *self.p().cast::<LiteralProperty>().m() = LiteralProperty::new(key, value, is_computed_name);
        self.m().emit_store = true;
        self.m().is_first_instance_of_key = true;
        self.m().is_complementary_accessor_candidate = false;
        self.m().value_index = -1;
        if !is_computed_name
            && key.as_literal_mut().is_raw_string()
            && key.as_literal_mut().as_raw_string() == ast_value_factory.proto_string()
        {
            self.m().kind = ObjectLiteralPropertyKind::PROTOTYPE;
        } else if !self.value.as_materialized_literal().is_null() {
            self.m().kind = ObjectLiteralPropertyKind::MATERIALIZED_LITERAL;
        } else if self.value.is_literal() {
            self.m().kind = ObjectLiteralPropertyKind::CONSTANT;
        } else {
            self.m().kind = ObjectLiteralPropertyKind::COMPUTED;
        }
    }
}

impl LiteralProperty {
    pub unsafe fn needs_set_function_name(&self) -> bool {
        self.is_computed_name()
            && (self.value.is_anonymous_function_definition()
                || self.value.is_concise_method_definition()
                || self.value.is_accessor_function_definition())
    }
}

impl ClassLiteralProperty {
    pub unsafe fn construct(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *self.p().cast::<LiteralProperty>().m() = LiteralProperty::new(key, value, is_computed_name);
        self.m().kind = kind;
        self.m().is_static = is_static;
        self.m().is_private = is_private;
        self.m().private_or_computed_name_proxy = Ptr::null();
    }

    pub unsafe fn construct_with_info(
        &self,
        key: Ptr<Expression>,
        value: Ptr<Expression>,
        info: Ptr<AutoAccessorInfo>,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *self.p().cast::<LiteralProperty>().m() = LiteralProperty::new(key, value, is_computed_name);
        self.m().kind = ClassLiteralPropertyKind::AUTO_ACCESSOR;
        self.m().is_static = is_static;
        self.m().is_private = is_private;
        *self.auto_accessor_info_value().m() = info;
        rt::dcheck!(!info.is_null());
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn is_compile_time_value(&self) -> bool {
        matches!(self.kind, ObjectLiteralPropertyKind::CONSTANT)
            || (matches!(self.kind, ObjectLiteralPropertyKind::MATERIALIZED_LITERAL)
                && self.value.is_compile_time_value())
    }

    pub unsafe fn set_emit_store(&self, emit_store: bool) { self.m().emit_store = emit_store; }

    pub unsafe fn emit_store(&self) -> bool { self.emit_store }
}

impl ObjectLiteral {
    /// Mark all computed expressions that are bound to a key that
    /// is shadowed by a later occurrence of the same key. For the
    /// marked expressions, no store code is emitted.
    pub unsafe fn calculate_emit_store(&self, zone: Ptr<Zone>) {
        let getter = ObjectLiteralPropertyKind::GETTER;
        let setter = ObjectLiteralPropertyKind::SETTER;
        rt::local!(
            table = TemplateHashMapImplLiteral::construct_with_initial_capacity(
                DEFAULT_HASH_MAP_CAPACITY,
                HashEqualityThenKeyMatcher::<Ptr<Literal>>::new(Some(Literal::match_plain)),
                ZoneAllocationPolicy::with_zone(zone)
            )
        );
        // We iterate backwards, so the first property we see is the last one in
        // source order.
        let mut i = self.properties().length().wrapping_sub(1);
        while i >= 0 {
            'next: {
                let property = *self.properties().at(i);
                if property.is_computed_name() {
                    break 'next;
                }
                if property.is_prototype() {
                    break 'next;
                }
                let literal = property.key().as_literal_mut();
                rt::dcheck!(!Expression::is_null_literal(&*literal));
                let hash = literal.hash();
                let entry = table.lookup_or_insert_with_value_func::<i32, 0>(literal.p(), hash, || -> i32 { -1 });
                if entry.value == -1 {
                    // First time we see this key (it's the last property in the literal).
                    entry.m().value = i;
                    rt::dcheck!(property.is_first_instance_of_key());
                    property.set_last_instance_index(i);
                } else {
                    let previous_index = entry.value;
                    let previous_prop = *self.properties().at(previous_index);
                    // Properties are deduplicated preserving source order. For a given key,
                    // we only keep the last-occurring instance in the boilerplate. Earlier
                    // instances must have their stores eliminated, unless they are a
                    // complementary accessor to the last-occurring instance.
                    //
                    // Examples:
                    // { a: 1, a: 2 }             -> [a: 1] disabled, [a: 2] kept.
                    // { get a(){}, a: 1 }        -> [get a] disabled, [a: 1] kept.
                    // { get a(){}, set a(){} }   -> [get a] kept, [set a] kept.
                    // { get a(){}_1, get a(){}_2, set a(){} }
                    //                            -> [get a]_1 disabled (redundant),
                    //                               [get a]_2 kept, [set a] kept.
                    // { get a(){}, a: 1, set a(){} }
                    //                            -> [get a] disabled (shielded by a: 1),
                    //                               [a: 1] disabled, [set a] kept.

                    let last_index = previous_prop.last_instance_index();
                    let is_candidate: bool = if last_index == previous_index {
                        // This is the first duplicate we've found for this key. previous_prop
                        // is the absolute last instance in source order.
                        previous_prop.kind() == getter || previous_prop.kind() == setter
                    } else {
                        previous_prop.is_complementary_accessor_candidate()
                    };
                    if is_candidate {
                        let last_prop = *self.properties().at(last_index);
                        let last_kind = last_prop.kind();
                        let complementary_accessors = (property.kind() == getter && last_kind == setter)
                            || (property.kind() == setter && last_kind == getter);
                        if complementary_accessors {
                            // The current property is a complementary accessor to the last one.
                            // It stays emit_store = true. We don't propagate the candidate bit
                            // so that any further accessors of the same kind are disabled.
                        } else {
                            property.set_emit_store(false);
                            // If this duplicate is the same kind of accessor as the last one,
                            // it doesn't shield earlier properties, so we propagate the bit.
                            //
                            // Example: { get x(){}_1, set x(){}, get x(){}_2 }
                            // Here [get x]_2 is the last instance. When we see [set x], we
                            // don't propagate the bit, so that [get x]_1 is later disabled
                            // because it's a redundant getter.
                            //
                            // However, in { get x(){}_1, set x(){}_1, set x(){}_2 }, when we see
                            // [set x]_1, it matches the last instance's kind (SETTER), so we
                            // propagate the bit to [set x]_1 so that it can later pair with
                            // [get x]_1.
                            if property.kind() == last_kind {
                                property.set_is_complementary_accessor_candidate(true);
                            }
                        }
                    } else {
                        // No accessor candidate, so this duplicate definitely doesn't need to
                        // emit a store.
                        property.set_emit_store(false);
                    }
                    // Transition the previous instance. It's no longer the first instance.
                    previous_prop.set_is_first_instance_of_key(false);
                    // The current property (at index i) is now the earliest instance of this
                    // key we've seen so far. We mark it as the "first instance" to preserve
                    // insertion order in the boilerplate, and link it to the absolute last
                    // instance (which provides the final value for this key).
                    rt::dcheck!(property.is_first_instance_of_key());
                    property.set_last_instance_index(last_index);
                    entry.m().value = i;
                }
            }
            i -= 1;
        }
    }
}

impl ObjectLiteralBoilerplateBuilder {
    /// Assemble bitfield of flags for the CreateObjectLiteral helper.
    pub unsafe fn compute_flags(&self) -> i32 {
        let mut flags = self.base.compute_flags();
        if self.fast_elements() {
            flags |= ObjectLiteral::FAST_ELEMENTS as i32;
        }
        if self.has_null_prototype() {
            flags |= ObjectLiteral::HAS_NULL_PROTOTYPE as i32;
        }
        flags
    }

    pub unsafe fn init_flags_for_pending_null_prototype(&self, mut i: i32) {
        // We still check for __proto__:null after computed property names.
        while i < self.properties().length() {
            if (*self.properties().at(i)).is_null_prototype() {
                self.set_has_null_protoype(true);
                break;
            }
            i += 1;
        }
    }

    pub unsafe fn encode_literal_type(&self) -> i32 {
        let mut flags = AggregateLiteralFlags::NoFlags as i32;
        if self.fast_elements() {
            flags |= ObjectLiteral::FAST_ELEMENTS as i32;
        }
        if self.has_null_prototype() {
            flags |= ObjectLiteral::HAS_NULL_PROTOTYPE as i32;
        }
        flags
    }

    /// Populate the depth field and flags, returns the depth.
    pub unsafe fn init_depth_and_flags(&self) {
        if self.is_initialized() {
            return;
        }
        let mut is_simple = true;
        let mut has_seen_prototype = false;
        let mut needs_initial_allocation_site = false;
        let mut depth_acc = DepthKind::Shallow;
        let mut nof_properties: u32 = 0;
        let mut elements: u32 = 0;
        let mut max_element_index: u32 = 0;
        let mut i: i32 = 0;
        'outer: while i < self.properties().length() {
            'next: {
                let property = *self.properties().at(i);
                if property.is_prototype() {
                    has_seen_prototype = true;
                    // __proto__:null has no side-effects and is set directly on the
                    // boilerplate.
                    if property.is_null_prototype() {
                        self.set_has_null_protoype(true);
                        break 'next;
                    }
                    rt::dcheck!(!self.has_null_prototype());
                    is_simple = false;
                    break 'next;
                }
                if nof_properties == self.boilerplate_properties {
                    rt::dcheck!(property.base.is_computed_name());
                    is_simple = false;
                    if !has_seen_prototype {
                        self.init_flags_for_pending_null_prototype(i);
                    }
                    break 'outer;
                }
                rt::dcheck!(!property.base.is_computed_name());
                let literal = property.value().as_materialized_literal();
                if !literal.is_null() {
                    LiteralBoilerplateBuilder::init_depth_and_flags(literal);
                    depth_acc = DepthKind::NotShallow;
                    needs_initial_allocation_site |= literal.needs_initial_allocation_site();
                }
                let key = property.key().as_literal_mut();
                let value = property.value();
                let is_compile_time_value = value.is_compile_time_value();
                is_simple = is_simple && is_compile_time_value;
                // Keep track of the number of elements in the object literal and
                // the largest element index.  If the largest element index is
                // much larger than the number of elements, creating an object
                // literal with fast elements will be a waste of space.
                let mut element_index: u32 = 0;
                if key.as_array_index(element_index.p()) {
                    max_element_index = element_index.max(max_element_index);
                    elements = elements.wrapping_add(1);
                    // DCHECK(key->is_property_name());
                }
                nof_properties = nof_properties.wrapping_add(1);
            }
            i += 1;
        }
        self.set_depth(depth_acc);
        self.set_is_simple(is_simple);
        self.set_needs_initial_allocation_site(needs_initial_allocation_site);
        self.set_has_elements(elements > 0);
        self.set_fast_elements(max_element_index <= 32 || 2u32.wrapping_mul(elements) >= max_element_index);
    }

    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description_isolate(&self, isolate: Ptr<Isolate>) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let mut backing_store_size: i32 = 0;
        let mut saw_computed_name = false;
        let mut boilerplate_property_count: i32 = 0;
        let mut i: i32 = 0;
        while i < self.properties().length() {
            'next: {
                let mut property = *self.properties().at(i);
                if property.is_prototype() {
                    break 'next;
                }
                if property.is_computed_name() {
                    saw_computed_name = true;
                    backing_store_size = backing_store_size.wrapping_add(1);
                    break 'next;
                }
                let key = property.key().as_literal_mut();
                if saw_computed_name {
                    if key.is_property_name() {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                    break 'next;
                }
                if property.is_first_instance_of_key() {
                    boilerplate_property_count = boilerplate_property_count.wrapping_add(1);
                    if key.is_property_name() {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
        let boilerplate_description = isolate.factory().new_object_boilerplate_description::<Isolate>(
            boilerplate_property_count as u32,
            backing_store_size as u32,
        );
        let mut position: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < self.properties().length() {
            'next: {
                let mut property = *self.properties().at(i);
                if property.is_prototype() {
                    break 'next;
                }
                if property.is_computed_name() {
                    break 'outer;
                }
                if property.emit_store() {
                    if !property.is_first_instance_of_key() {
                        break 'next;
                    }
                } else {
                    if !property.is_first_instance_of_key() {
                        break 'next;
                    }
                    property = *self.properties().at(property.last_instance_index());
                }
                // DCHECK(!property->is_computed_name());
                let m_literal = property.value().as_materialized_literal();
                if !m_literal.is_null() {
                    self.build_constants::<Isolate>(isolate, m_literal);
                }
                // Add CONSTANT and COMPUTED properties to boilerplate. Use the
                // 'uninitialized' Oddball for COMPUTED properties, the real value is filled
                // in at runtime. The enumeration order is maintained.
                let key_literal = property.key().as_literal_mut();
                let mut element_index: u32 = 0;
                let key: DirectHandleSmiInternalizedString = if key_literal.as_array_index(element_index.p()) {
                    DirectHandleSmiInternalizedString::from_handle_number(
                        isolate.factory().new_number_from_uint_old(element_index),
                    )
                } else {
                    DirectHandleSmiInternalizedString::from_handle_internalized_string(
                        key_literal.as_raw_property_name().string(),
                    )
                };
                let value = LiteralBoilerplateBuilder::get_boilerplate_value_isolate(property.value(), isolate);
                boilerplate_description.set_key_value(position, key.deref(), value.deref_object());
                position = position.wrapping_add(1);
            }
            i += 1;
        }
        // DCHECK_EQ(position, boilerplate_property_count);
        boilerplate_description.set_flags(self.encode_literal_type());
        self.m().boilerplate_description = boilerplate_description;
    }

    pub unsafe fn build_boilerplate_description_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let mut backing_store_size: i32 = 0;
        let mut saw_computed_name = false;
        let mut boilerplate_property_count: i32 = 0;
        let mut i: i32 = 0;
        while i < self.properties().length() {
            'next: {
                let mut property = *self.properties().at(i);
                if property.is_prototype() {
                    break 'next;
                }
                if property.is_computed_name() {
                    saw_computed_name = true;
                    backing_store_size = backing_store_size.wrapping_add(1);
                    break 'next;
                }
                let key = property.key().as_literal_mut();
                if saw_computed_name {
                    if key.is_property_name() {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                    break 'next;
                }
                if property.is_first_instance_of_key() {
                    boilerplate_property_count = boilerplate_property_count.wrapping_add(1);
                    if key.is_property_name() {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
        let boilerplate_description = isolate.factory().new_object_boilerplate_description::<LocalIsolate>(
            boilerplate_property_count as u32,
            backing_store_size as u32,
        );
        let mut position: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < self.properties().length() {
            'next: {
                let mut property = *self.properties().at(i);
                if property.is_prototype() {
                    break 'next;
                }
                if property.is_computed_name() {
                    break 'outer;
                }
                if property.emit_store() {
                    if !property.is_first_instance_of_key() {
                        break 'next;
                    }
                } else {
                    if !property.is_first_instance_of_key() {
                        break 'next;
                    }
                    property = *self.properties().at(property.last_instance_index());
                }
                // DCHECK(!property->is_computed_name());
                let m_literal = property.value().as_materialized_literal();
                if !m_literal.is_null() {
                    self.build_constants::<LocalIsolate>(isolate, m_literal);
                }
                // Add CONSTANT and COMPUTED properties to boilerplate. Use the
                // 'uninitialized' Oddball for COMPUTED properties, the real value is filled
                // in at runtime. The enumeration order is maintained.
                let key_literal = property.key().as_literal_mut();
                let mut element_index: u32 = 0;
                let key: DirectHandleSmiInternalizedString = if key_literal.as_array_index(element_index.p()) {
                    DirectHandleSmiInternalizedString::from_handle_number(
                        isolate.factory().new_number_from_uint_old(element_index),
                    )
                } else {
                    DirectHandleSmiInternalizedString::from_handle_internalized_string(
                        key_literal.as_raw_property_name().string(),
                    )
                };
                let value = LiteralBoilerplateBuilder::get_boilerplate_value_local_isolate(property.value(), isolate);
                boilerplate_description.set_key_value(position, key.deref(), value.deref_object());
                position = position.wrapping_add(1);
            }
            i += 1;
        }
        // DCHECK_EQ(position, boilerplate_property_count);
        boilerplate_description.set_flags(self.encode_literal_type());
        self.m().boilerplate_description = boilerplate_description;
    }
}

rt::forward!(ObjectLiteralBoilerplateBuilder as BuildBoilerplateDescription_2<Isolate>: build_boilerplate_description(&self, isolate: Ptr<Isolate>) = Self::build_boilerplate_description_isolate);
rt::forward!(ObjectLiteralBoilerplateBuilder as BuildBoilerplateDescription_2<LocalIsolate>: build_boilerplate_description(&self, isolate: Ptr<LocalIsolate>) = Self::build_boilerplate_description_local_isolate);

impl ObjectLiteralBoilerplateBuilder {
    /// Determines whether the {CreateShallowArrayLiteral} builtin can be used.
    pub unsafe fn is_fast_cloning_supported(&self) -> bool {
        // The CreateShallowObjectLiteratal builtin doesn't copy elements, and object
        // literals don't support copy-on-write (COW) elements for now.
        // TODO(mvstanton): make object literals support COW elements.
        self.fast_elements()
            && self.is_shallow()
            && self.properties_count() <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES
    }
}

impl LiteralBoilerplateBuilder {
    /// If the expression is a literal, return the literal value;
    /// if the expression is a materialized literal and is_simple
    /// then return an Array or Object Boilerplate Description
    /// Otherwise, return undefined literal as the placeholder
    /// in the object literal boilerplate.
    pub unsafe fn get_boilerplate_value_isolate(
        expression: Ptr<Expression>,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<Object, Handle<Object>> {
        if expression.is_literal() {
            return expression.as_literal_mut().build_value_isolate(isolate);
        }
        if expression.is_compile_time_value() {
            if expression.is_object_literal() {
                let object_literal = expression.as_object_literal_mut();
                // DCHECK(object_literal->builder()->is_simple());
                return DirectHandle::<Object, Handle<Object>>::from_direct_handle_object_boilerplate_description(
                    object_literal.builder_mut().boilerplate_description(),
                );
            } else {
                // DCHECK(expression->is_array_literal());
                let array_literal = expression.as_array_literal_mut();
                // DCHECK(array_literal->builder()->is_simple());
                return DirectHandle::<Object, Handle<Object>>::from_direct_handle_array_boilerplate_description(
                    array_literal.builder_mut().boilerplate_description(),
                );
            }
        }
        DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(isolate.factory().uninitialized_value())
    }

    pub unsafe fn get_boilerplate_value_local_isolate(
        expression: Ptr<Expression>,
        isolate: Ptr<LocalIsolate>,
    ) -> DirectHandle<Object, Handle<Object>> {
        if expression.is_literal() {
            return expression.as_literal_mut().build_value_local_isolate(isolate);
        }
        if expression.is_compile_time_value() {
            if expression.is_object_literal() {
                let object_literal = expression.as_object_literal_mut();
                // DCHECK(object_literal->builder()->is_simple());
                return DirectHandle::<Object, Handle<Object>>::from_direct_handle_object_boilerplate_description(
                    object_literal.builder_mut().boilerplate_description(),
                );
            } else {
                // DCHECK(expression->is_array_literal());
                let array_literal = expression.as_array_literal_mut();
                // DCHECK(array_literal->builder()->is_simple());
                return DirectHandle::<Object, Handle<Object>>::from_direct_handle_array_boilerplate_description(
                    array_literal.builder_mut().boilerplate_description(),
                );
            }
        }
        DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(isolate.factory().uninitialized_value())
    }
}

impl ArrayLiteralBoilerplateBuilder {
    /// Populate the depth field and flags
    pub unsafe fn init_depth_and_flags(&self) {
        if self.is_initialized() {
            return;
        }
        let constants_length: i32 =
            if self.first_spread_index >= 0 { self.first_spread_index } else { self.values.length() };
        // Fill in the literals.
        let mut is_simple = self.first_spread_index < 0;
        let mut is_holey = false;
        let mut kind = ElementsKind::FIRST_FAST_ELEMENTS_KIND;
        let mut depth_acc = DepthKind::Shallow;
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            let element = *self.values.at(array_index);
            let materialized_literal = element.as_materialized_literal();
            if !materialized_literal.is_null() {
                LiteralBoilerplateBuilder::init_depth_and_flags(materialized_literal);
                depth_acc = DepthKind::NotShallow;
            }
            if !element.is_compile_time_value() {
                is_simple = false;
                // Don't change kind here: non-compile time values resolve to an unknown
                // elements kind, so we allow them to be considered as any one of them.

                // TODO(leszeks): It would be nice to DCHECK here that get_boilerplate_value
                // will return is_uninitialized, but that would require being on the main
                // thread which we may not be.
            } else {
                let literal = element.as_literal_mut();
                if literal.is_null() {
                    // Only arrays and objects are compile-time values but not (primitive)
                    // literals.
                    rt::dcheck!(element.base.is_object_literal() || element.base.is_array_literal());
                    kind = ElementsKind::PACKED_ELEMENTS;
                } else {
                    match literal.type_() {
                        LiteralType::TheHole => {
                            is_holey = true;
                        }
                        LiteralType::HeapNumber => {
                            if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                            }
                            rt::dcheck!(
                                kind == get_more_general_elements_kind(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS)
                            );
                        }
                        // DCHECK_EQ(kind, get_more_general_elements_kind(kind, PACKED_SMI_ELEMENTS));
                        LiteralType::Smi => {}
                        LiteralType::BigInt
                        | LiteralType::String
                        | LiteralType::ConsString
                        | LiteralType::Boolean
                        | LiteralType::Undefined
                        | LiteralType::Null => {
                            kind = ElementsKind::PACKED_ELEMENTS;
                        }
                    }
                }
            }
            array_index += 1;
        }
        if is_holey {
            kind = get_holey_elements_kind(kind);
        }
        self.set_depth(depth_acc);
        self.set_is_simple(is_simple);
        self.set_boilerplate_descriptor_kind(kind);
        // Array literals always need an initial allocation site to properly track
        // elements transitions.
        self.set_needs_initial_allocation_site(true);
    }

    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description_isolate(&self, isolate: Ptr<Isolate>) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let constants_length: i32 =
            if self.first_spread_index >= 0 { self.first_spread_index } else { self.values.length() };
        let kind = self.boilerplate_descriptor_kind();
        let use_doubles = is_double_elements_kind(kind);
        let elements: DirectHandle<FixedArrayBase> = if use_doubles {
            <DirectHandle<FixedArrayBase>>::from_handle(
                isolate.factory().new_fixed_double_array(constants_length as u32, AllocationType::Old),
            )
        } else {
            <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(
                isolate.factory().new_fixed_array_with_holes(constants_length as u32, AllocationType::Old),
            )
        };
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *self.values.at(array_index);
                // DCHECK(!element->is_spread());
                if use_doubles {
                    let literal = element.as_literal_mut();
                    if !literal.is_null() && matches!(literal.type_(), LiteralType::TheHole) {
                        // DCHECK(IsHoleyElementsKind(kind));
                        // DCHECK(is_the_hole(*get_boilerplate_value(element, isolate)));
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set_the_hole(array_index as u32);
                    } else if !literal.is_null() && literal.is_number() {
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set(array_index as u32, literal.as_number());
                    } else {
                        // DCHECK(is_uninitialized_hole(*get_boilerplate_value(element, isolate)));
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set(array_index as u32, 0.0);
                    }
                } else {
                    let m_literal = element.as_materialized_literal();
                    if !m_literal.is_null() {
                        self.build_constants::<Isolate>(isolate, m_literal);
                    }
                    // New handle scope here, needs to be after build_constants().
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let boilerplate_value =
                        LiteralBoilerplateBuilder::get_boilerplate_value_isolate(element, isolate).deref_object();
                    // We shouldn't allocate after creating the boilerplate value.
                    if is_the_hole_object(boilerplate_value) {
                        // DCHECK(IsHoleyElementsKind(kind));
                        break 'next;
                    }
                    if is_uninitialized_hole_object(boilerplate_value) {
                        boilerplate_value.assign(Smi::zero().base);
                    }
                    // DCHECK_EQ(kind, get_more_general_elements_kind(kind, Object::optimal_elements_kind(boilerplate_value)));
                    cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements.deref()).set_value(
                        array_index as u32,
                        boilerplate_value,
                        DEFAULT_MODE,
                    );
                }
            }
            array_index += 1;
        } // namespace internal
        // Simple and shallow arrays can be lazily copied, we transform the
        // elements array to a copy-on-write array.
        if self.is_simple()
            && matches!(self.depth(), DepthKind::Shallow)
            && array_index > 0
            && is_smi_or_object_elements_kind(kind)
        {
            elements.set_map_safe_transition::<Isolate>(
                isolate,
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
                RELEASE_STORE,
            );
        }
        self.m().boilerplate_description =
            isolate.factory().new_array_boilerplate_description::<Isolate>(kind, elements);
    }

    pub unsafe fn build_boilerplate_description_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        if !self.boilerplate_description.base.is_null() {
            return;
        }
        let constants_length: i32 =
            if self.first_spread_index >= 0 { self.first_spread_index } else { self.values.length() };
        let kind = self.boilerplate_descriptor_kind();
        let use_doubles = is_double_elements_kind(kind);
        let elements: DirectHandle<FixedArrayBase> = if use_doubles {
            <DirectHandle<FixedArrayBase>>::from_handle(
                isolate.factory().new_fixed_double_array(constants_length as u32, AllocationType::Old),
            )
        } else {
            <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(
                isolate.factory().new_fixed_array_with_holes(constants_length as u32, AllocationType::Old),
            )
        };
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *self.values.at(array_index);
                // DCHECK(!element->is_spread());
                if use_doubles {
                    let literal = element.as_literal_mut();
                    if !literal.is_null() && matches!(literal.type_(), LiteralType::TheHole) {
                        // DCHECK(IsHoleyElementsKind(kind));
                        // DCHECK(is_the_hole(*get_boilerplate_value(element, isolate)));
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set_the_hole(array_index as u32);
                    } else if !literal.is_null() && literal.is_number() {
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set(array_index as u32, literal.as_number());
                    } else {
                        // DCHECK(is_uninitialized_hole(*get_boilerplate_value(element, isolate)));
                        cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(elements.deref())
                            .set(array_index as u32, 0.0);
                    }
                } else {
                    let m_literal = element.as_materialized_literal();
                    if !m_literal.is_null() {
                        self.build_constants::<LocalIsolate>(isolate, m_literal);
                    }
                    // New handle scope here, needs to be after build_constants().
                    rt::object!(scope = LocalHandleScope::construct(isolate));
                    let boilerplate_value =
                        LiteralBoilerplateBuilder::get_boilerplate_value_local_isolate(element, isolate).deref_object();
                    // We shouldn't allocate after creating the boilerplate value.
                    if is_the_hole_object(boilerplate_value) {
                        // DCHECK(IsHoleyElementsKind(kind));
                        break 'next;
                    }
                    if is_uninitialized_hole_object(boilerplate_value) {
                        boilerplate_value.assign(Smi::zero().base);
                    }
                    // DCHECK_EQ(kind, get_more_general_elements_kind(kind, Object::optimal_elements_kind(boilerplate_value)));
                    cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements.deref()).set_value(
                        array_index as u32,
                        boilerplate_value,
                        DEFAULT_MODE,
                    );
                }
            }
            array_index += 1;
        } // namespace internal
        // Simple and shallow arrays can be lazily copied, we transform the
        // elements array to a copy-on-write array.
        if self.is_simple()
            && matches!(self.depth(), DepthKind::Shallow)
            && array_index > 0
            && is_smi_or_object_elements_kind(kind)
        {
            elements.set_map_safe_transition::<LocalIsolate>(
                isolate,
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_local_isolate(isolate).fixed_cow_array_map()),
                RELEASE_STORE,
            );
        }
        self.m().boilerplate_description =
            isolate.factory().new_array_boilerplate_description::<LocalIsolate>(kind, elements);
    }
}

rt::forward!(ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<Isolate>: build_boilerplate_description(&self, isolate: Ptr<Isolate>) = Self::build_boilerplate_description_isolate);
rt::forward!(ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<LocalIsolate>: build_boilerplate_description(&self, isolate: Ptr<LocalIsolate>) = Self::build_boilerplate_description_local_isolate);

impl ArrayLiteralBoilerplateBuilder {
    /// Determines whether the {CreateShallowArrayLiteral} builtin can be used.
    pub unsafe fn is_fast_cloning_supported(&self) -> bool {
        self.depth() as i32 <= DepthKind::Shallow as i32
            && self.values.length() <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS
    }
}

impl MaterializedLiteral {
    /// A Materializedliteral is simple if the values consist of only
    /// constants and simple object and array literals.
    pub unsafe fn is_simple(&self) -> bool {
        if self.is_array_literal() {
            return self.as_array_literal().builder().is_simple();
        }
        if self.is_object_literal() {
            return self.as_object_literal().builder().is_simple();
        }
        // DCHECK(IsRegExpLiteral());
        false
    }
}

impl LiteralBoilerplateBuilder {
    /// Populate the depth field and any flags the literal builder has
    pub unsafe fn init_depth_and_flags(expr: Ptr<MaterializedLiteral>) {
        if expr.is_array_literal() {
            expr.as_array_literal_mut().builder_mut().init_depth_and_flags();
            return;
        }
        if expr.is_object_literal() {
            expr.as_object_literal_mut().builder_mut().init_depth_and_flags();
        }
        // DCHECK(expr->IsRegExpLiteral());
    }
}

impl MaterializedLiteral {
    pub unsafe fn needs_initial_allocation_site(&self) -> bool {
        if self.is_array_literal() {
            return self.as_array_literal_mut().builder_mut().needs_initial_allocation_site();
        }
        if self.is_object_literal() {
            return self.as_object_literal_mut().builder_mut().needs_initial_allocation_site();
        }
        // DCHECK(IsRegExpLiteral());
        false
    }
}

pub trait BuildBoilerplateDescription_2<IsolateT>: Sized {
    unsafe fn build_boilerplate_description(&self, isolate: Ptr<IsolateT>);
}

pub trait BuildBoilerplateDescription<IsolateT>: Sized {
    unsafe fn build_boilerplate_description(&self, isolate: Ptr<IsolateT>);
}

impl LiteralBoilerplateBuilder {
    /// Populate the constant properties/elements fixed array.
    pub unsafe fn build_constants<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>, expr: Ptr<MaterializedLiteral>)
    where
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        ObjectLiteralBoilerplateBuilder: BuildBoilerplateDescription_2<IsolateT>,
    {
        if expr.is_array_literal() {
            <ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<IsolateT>>::build_boilerplate_description(
                &expr.as_array_literal_mut().builder_mut(),
                isolate,
            );
            return;
        }
        if expr.is_object_literal() {
            <ObjectLiteralBoilerplateBuilder as BuildBoilerplateDescription_2<IsolateT>>::build_boilerplate_description(
                &expr.as_object_literal_mut().builder_mut(),
                isolate,
            );
        }
        // DCHECK(expr->IsRegExpLiteral());
    }
}

impl GetTemplateObject {
    pub unsafe fn get_or_build_description_isolate(
        &self,
        isolate: Ptr<Isolate>,
    ) -> Handle_2<TemplateObjectDescription> {
        let raw_strings_handle = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            self.raw_strings().length() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut raw_and_cooked_match = true;
        let raw_strings = raw_strings_handle.deref();
        let raw_strings_len = *Ptr::to(&mut raw_strings.ulength()).value_move();
        for i in 0..raw_strings_len {
            if *self.raw_strings().at(i as i32) != *self.cooked_strings().at(i as i32) {
                // If the AstRawStrings don't match, then neither should the allocated
                // Strings, since the AstValueFactory should have deduplicated them
                // already.
                // DCHECK_IMPLIES(this->cooked_strings()->at(i) != nullptr, *this->cooked_strings()->at(i)->string() !=
                //     *this->raw_strings()->at(i)->string());
                raw_and_cooked_match = false;
            }
            raw_strings.set_value(
                i,
                TaggedObject::from_tagged_impl((*self.raw_strings().at(i as i32)).string().deref().base.base),
                DEFAULT_MODE,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                self.cooked_strings().length() as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            let cooked_strings = cooked_strings_handle.deref();
            let cooked_strings_len = *Ptr::to(&mut cooked_strings.ulength()).value_move();
            let roots = ReadOnlyRoots::from_isolate(isolate);
            for i in 0..cooked_strings_len {
                if !(*self.cooked_strings().at(i as i32)).is_null() {
                    cooked_strings.set_value(
                        i,
                        TaggedObject::from_tagged_impl(
                            (*self.cooked_strings().at(i as i32)).string().deref().base.base,
                        ),
                        DEFAULT_MODE,
                    );
                } else {
                    cooked_strings.set_value(
                        i,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        isolate.factory().new_template_object_description::<Isolate>(raw_strings_handle, cooked_strings_handle)
    }

    pub unsafe fn get_or_build_description_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
    ) -> Handle_2<TemplateObjectDescription> {
        let raw_strings_handle = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            self.raw_strings().length() as u32,
            AllocationType::Old,
            AllocationHint::new(),
        ));
        let mut raw_and_cooked_match = true;
        let raw_strings = raw_strings_handle.deref();
        let raw_strings_len = *Ptr::to(&mut raw_strings.ulength()).value_move();
        for i in 0..raw_strings_len {
            if *self.raw_strings().at(i as i32) != *self.cooked_strings().at(i as i32) {
                // If the AstRawStrings don't match, then neither should the allocated
                // Strings, since the AstValueFactory should have deduplicated them
                // already.
                // DCHECK_IMPLIES(this->cooked_strings()->at(i) != nullptr, *this->cooked_strings()->at(i)->string() !=
                //     *this->raw_strings()->at(i)->string());
                raw_and_cooked_match = false;
            }
            raw_strings.set_value(
                i,
                TaggedObject::from_tagged_impl((*self.raw_strings().at(i as i32)).string().deref().base.base),
                DEFAULT_MODE,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                self.cooked_strings().length() as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            let cooked_strings = cooked_strings_handle.deref();
            let cooked_strings_len = *Ptr::to(&mut cooked_strings.ulength()).value_move();
            let roots = ReadOnlyRoots::from_local_isolate(isolate);
            for i in 0..cooked_strings_len {
                if !(*self.cooked_strings().at(i as i32)).is_null() {
                    cooked_strings.set_value(
                        i,
                        TaggedObject::from_tagged_impl(
                            (*self.cooked_strings().at(i as i32)).string().deref().base.base,
                        ),
                        DEFAULT_MODE,
                    );
                } else {
                    cooked_strings.set_value(
                        i,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        isolate.factory().new_template_object_description::<LocalIsolate>(raw_strings_handle, cooked_strings_handle)
    }
}

pub unsafe fn is_commutative_operation_with_smi_literal(op: TokenValue) -> bool {
    // Add is not commutative due to potential for string addition.
    matches!(op, TokenValue::Mul | TokenValue::BitAnd | TokenValue::BitOr | TokenValue::BitXor)
}

/// Check for the pattern: x + 1.
pub unsafe fn match_smi_literal_operation(
    left: Ptr<Expression>,
    right: Ptr<Expression>,
    expr: Ptr<Ptr<Expression>>,
    literal: Ptr<TaggedSmi>,
) -> bool {
    if right.is_smi_literal() {
        *expr.m() = left;
        *literal.m() = right.as_literal_mut().as_smi_literal();
        return true;
    }
    false
}

impl BinaryOperation {
    /// Returns true if one side is a Smi literal, returning the other side's
    /// sub-expression in |subexpr| and the literal Smi in |literal|.
    pub unsafe fn is_smi_literal_operation(&self, subexpr: Ptr<Ptr<Expression>>, literal: Ptr<TaggedSmi>) -> bool {
        match_smi_literal_operation(self.left, self.right, subexpr, literal)
            || (is_commutative_operation_with_smi_literal(self.op())
                && match_smi_literal_operation(self.right, self.left, subexpr, literal))
    }
}

pub unsafe fn is_void_of_literal(expr: Ptr<Expression>) -> bool {
    let maybe_unary = expr.as_unary_operation();
    !maybe_unary.is_null() && matches!(maybe_unary.op(), TokenValue::Void) && maybe_unary.expression().is_literal()
}

pub unsafe fn match_literal_strict_compare_boolean(
    left: Ptr<Expression>,
    op: TokenValue,
    right: Ptr<Expression>,
    expr: Ptr<Ptr<Expression>>,
    literal: Ptr<Ptr<Literal>>,
) -> bool {
    if left.is_boolean_literal() && matches!(op, TokenValue::EqStrict) {
        *expr.m() = right;
        *literal.m() = left.as_literal_mut();
        return true;
    }
    false
}

impl CompareOperation {
    /// Match special cases.
    pub unsafe fn is_literal_strict_compare_boolean(
        &self,
        expr: Ptr<Ptr<Expression>>,
        literal: Ptr<Ptr<Literal>>,
    ) -> bool {
        match_literal_strict_compare_boolean(self.left, self.op(), self.right, expr, literal)
            || match_literal_strict_compare_boolean(self.right, self.op(), self.left, expr, literal)
    }
}

/// Check for the pattern: void <literal> equals <expression> or
/// undefined equals <expression>
pub unsafe fn match_literal_compare_undefined(
    left: Ptr<Expression>,
    op: TokenValue,
    right: Ptr<Expression>,
    expr: Ptr<Ptr<Expression>>,
) -> bool {
    if is_void_of_literal(left) && Token::is_equality_op(op) {
        *expr.m() = right;
        return true;
    }
    if left.is_undefined_literal() && Token::is_equality_op(op) {
        *expr.m() = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_undefined(&self, expr: Ptr<Ptr<Expression>>) -> bool {
        match_literal_compare_undefined(self.left, self.op(), self.right, expr)
            || match_literal_compare_undefined(self.right, self.op(), self.left, expr)
    }
}

/// Check for the pattern: null equals <expression>
pub unsafe fn match_literal_compare_null(
    left: Ptr<Expression>,
    op: TokenValue,
    right: Ptr<Expression>,
    expr: Ptr<Ptr<Expression>>,
) -> bool {
    if left.is_null_literal() && Token::is_equality_op(op) {
        *expr.m() = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_null(&self, expr: Ptr<Ptr<Expression>>) -> bool {
        match_literal_compare_null(self.left, self.op(), self.right, expr)
            || match_literal_compare_null(self.right, self.op(), self.left, expr)
    }
}

pub unsafe fn match_literal_compare_equal_variable(
    left: Ptr<Expression>,
    op: TokenValue,
    right: Ptr<Expression>,
    expr: Ptr<Ptr<Expression>>,
    literal: Ptr<Ptr<Literal>>,
) -> bool {
    if Token::is_equality_op(op) && !left.as_variable_proxy_mut().is_null() && right.is_string_literal() {
        *expr.m() = left.as_variable_proxy_mut().cast();
        *literal.m() = right.as_literal_mut();
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_equal_variable(
        &self,
        expr: Ptr<Ptr<Expression>>,
        literal: Ptr<Ptr<Literal>>,
    ) -> bool {
        match_literal_compare_equal_variable(self.left, self.op(), self.right, expr, literal)
            || match_literal_compare_equal_variable(self.right, self.op(), self.left, expr, literal)
    }
}

impl CallBase {
    /// Only valid to be called if there is a spread in arguments.
    pub unsafe fn compute_spread_position(&self) {
        let arguments_length = self.arguments.length();
        let mut first_spread_index: i32 = 0;
        while first_spread_index < arguments_length {
            if (*self.arguments.at(first_spread_index)).is_spread() {
                break;
            }
            first_spread_index += 1;
        }
        let mut position = SpreadPosition::NoSpread;
        if first_spread_index == arguments_length.wrapping_sub(1) {
            position = SpreadPosition::HasFinalSpread;
        } else {
            rt::dcheck!(first_spread_index < arguments_length.wrapping_sub(1));
            position = SpreadPosition::HasNonFinalSpread;
        }
        self.m().bit_field |= <BitField<SpreadPosition, 7, 2>>::encode(position);
    }
}

impl Call {
    /// Helpers to determine how to handle the call.
    pub unsafe fn get_call_type(&self) -> CallType {
        let proxy = self.expression().as_variable_proxy_mut();
        if !proxy.is_null() {
            if proxy.var().is_unallocated() {
                return CallType::GLOBAL_CALL;
            } else if proxy.var().is_lookup_slot() {
                // Calls going through 'with' always use VariableMode::Dynamic rather
                // than VariableMode::DynamicLocal or VariableMode::DynamicGlobal.
                return if matches!(proxy.var().mode(), VariableMode::Dynamic) {
                    CallType::WITH_CALL
                } else {
                    CallType::OTHER_CALL
                };
            }
        }
        if self.expression().is_super_call_reference() {
            return CallType::SUPER_CALL;
        }
        let mut property = self.expression().as_property();
        let mut is_optional_chain = false;
        if property.is_null() && self.expression().is_optional_chain() {
            is_optional_chain = true;
            property = self.expression().as_optional_chain().expression().as_property();
        }
        if !property.is_null() {
            if property.is_private_reference() {
                if is_optional_chain {
                    return CallType::PRIVATE_OPTIONAL_CHAIN_CALL;
                }
                return CallType::PRIVATE_CALL;
            }
            let is_super = property.is_super_access();
            // `super?.` is not syntactically valid, so a property load cannot be both
            // super and an optional chain.
            rt::dcheck!(!is_super || !is_optional_chain);
            if property.key().is_property_name() {
                if is_super {
                    return CallType::NAMED_SUPER_PROPERTY_CALL;
                }
                if is_optional_chain {
                    return CallType::NAMED_OPTIONAL_CHAIN_PROPERTY_CALL;
                }
                return CallType::NAMED_PROPERTY_CALL;
            } else {
                if is_super {
                    return CallType::KEYED_SUPER_PROPERTY_CALL;
                }
                if is_optional_chain {
                    return CallType::KEYED_OPTIONAL_CHAIN_PROPERTY_CALL;
                }
                return CallType::KEYED_PROPERTY_CALL;
            }
        }
        CallType::OTHER_CALL
    }
}

impl CaseClause {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        label: Ptr<Expression>,
        statements: Ptr<ScopedList<Ptr<Statement>>>,
    ) {
        self.m().label = label;
        self.m().statements = ZoneList::with_other_vector(statements.to_const_vector(), zone);
    }
}

impl Literal {
    /// Returns true if literal represents a property name (i.e. cannot be parsed
    /// as array indices).
    pub unsafe fn is_property_name(&self) -> bool {
        if !matches!(self.type_(), LiteralType::String) {
            return false;
        }
        let mut index: u32 = 0;
        !self.string.as_array_index(index.p())
    }

    pub unsafe fn to_uint32(&self, value: Ptr<u32>) -> bool {
        match self.type_() {
            LiteralType::String => self.string.as_array_index(value),
            LiteralType::Smi => {
                if *self.smi() < 0 {
                    return false;
                }
                *value.m() = *self.smi() as u32;
                true
            }
            LiteralType::HeapNumber => double_to_uint32_if_equal_to_self(self.as_number(), value),
            _ => false,
        }
    }

    /// Returns true if literal represents an array index.
    /// Note, that in general the following statement is not true:
    ///   key->is_property_name() != key->as_array_index(...)
    /// but for non-computed LiteralProperty properties the following is true:
    ///   property->key()->is_property_name() != property->key()->as_array_index(...)
    pub unsafe fn as_array_index(&self, value: Ptr<u32>) -> bool { self.to_uint32(value) && *value != MAX_UINT32 }

    /// Returns an appropriate Object representing this Literal, allocating
    /// a heap object if needed.
    pub unsafe fn build_value_isolate(&self, isolate: Ptr<Isolate>) -> DirectHandle<Object, Handle<Object>> {
        match self.type_() {
            LiteralType::Smi => DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(*self.smi()),
                isolate,
            )),
            LiteralType::HeapNumber => DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_old(*self.number()),
            ),
            LiteralType::String => {
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(self.string.string())
            }
            LiteralType::ConsString => DirectHandle::<Object, Handle<Object>>::from_handle_string(
                (*self.cons_string()).allocate_flat_isolate(isolate),
            ),
            LiteralType::Boolean => DirectHandle::<Object, Handle<Object>>::from_handle_boolean(
                isolate.factory().to_boolean(*self.boolean()),
            ),
            LiteralType::Null => {
                DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value())
            }
            LiteralType::Undefined => {
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value())
            }
            LiteralType::TheHole => {
                DirectHandle::<Object, Handle<Object>>::from_handle_the_hole(isolate.factory().the_hole_value())
            }
            LiteralType::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                DirectHandle::<Object, Handle<Object>>::from_handle_bigint(
                    bigint_literal_isolate(isolate, self.bigint().c_str()).to_handle_checked(),
                )
            }
        }
    }

    pub unsafe fn build_value_local_isolate(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<Object, Handle<Object>> {
        match self.type_() {
            LiteralType::Smi => DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(
                direct_handle_tagged_local_isolate(Smi::from_int(*self.smi()), isolate),
            ),
            LiteralType::HeapNumber => DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_old(*self.number()),
            ),
            LiteralType::String => {
                DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(self.string.string())
            }
            LiteralType::ConsString => DirectHandle::<Object, Handle<Object>>::from_handle_string(
                (*self.cons_string()).allocate_flat_local_isolate(isolate),
            ),
            LiteralType::Boolean => DirectHandle::<Object, Handle<Object>>::from_handle_boolean(
                isolate.factory().to_boolean(*self.boolean()),
            ),
            LiteralType::Null => {
                DirectHandle::<Object, Handle<Object>>::from_handle_null(isolate.factory().null_value())
            }
            LiteralType::Undefined => {
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(isolate.factory().undefined_value())
            }
            LiteralType::TheHole => {
                DirectHandle::<Object, Handle<Object>>::from_handle_the_hole(isolate.factory().the_hole_value())
            }
            LiteralType::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                DirectHandle::<Object, Handle<Object>>::from_handle_bigint(
                    bigint_literal_local_isolate(isolate, self.bigint().c_str()).to_handle_checked(),
                )
            }
        }
    }
}

rt::forward!(Literal as BuildValue<Isolate>: build_value(&self, isolate: Ptr<Isolate>) -> DirectHandle<Object, Handle<Object>> = Self::build_value_isolate);
rt::forward!(Literal as BuildValue<LocalIsolate>: build_value(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<Object, Handle<Object>> = Self::build_value_local_isolate);

impl Literal {
    pub unsafe fn to_boolean_is_true(&self) -> bool {
        match self.type_() {
            LiteralType::Smi => *self.smi() != 0,
            LiteralType::HeapNumber => double_to_boolean(*self.number()),
            LiteralType::String => !self.string.is_empty(),
            LiteralType::ConsString => !(*self.cons_string()).is_empty(),
            LiteralType::Null | LiteralType::Undefined => false,
            LiteralType::Boolean => *self.boolean(),
            LiteralType::BigInt => {
                let bigint_str = self.bigint().c_str();
                let length: usize = rt::strlen(bigint_str);
                rt::dcheck!(length > 0);
                if length == 1 && *bigint_str.add(0) as u8 == b'0' {
                    return false;
                }
                // Skip over any radix prefix; BigInts with length > 1 only
                // begin with zero if they include a radix.
                for i in if *bigint_str.add(0) as u8 == b'0' { 2i32 } else { 0i32 } as usize..length {
                    if *bigint_str.add(i) as u8 != b'0' {
                        return true;
                    }
                }
                false
            }
            LiteralType::TheHole => unreachable!(),
        }
    }

    /// Support for using Literal as a HashMap key. NOTE: Currently, this works
    /// only for string and number literals!
    pub unsafe fn hash(&self) -> u32 {
        rt::dcheck!(self.is_raw_string() || self.is_number());
        let mut index: u32 = 0;
        if self.as_array_index(index.p()) {
            // Treat array indices as numbers, so that array indices are de-duped
            // correctly even if one of them is a string and the other is a number.
            return hash64(index as usize) as u32;
        }
        if self.is_raw_string() {
            self.as_raw_string().hash()
        } else {
            hash64(double_to_uint64(self.as_number())) as u32
        }
    }

    pub unsafe fn match_(a: Ptr<rt::c_void>, b: Ptr<rt::c_void>) -> bool {
        let x = a.cast::<Self>();
        let y = b.cast::<Self>();
        let mut index_x: u32 = 0;
        let mut index_y: u32 = 0;
        if x.as_array_index(index_x.p()) {
            return y.as_array_index(index_y.p()) && index_x == index_y;
        }
        (x.is_raw_string() && y.is_raw_string() && x.as_raw_string() == y.as_raw_string())
            || (x.is_number() && y.is_number() && x.as_number() == y.as_number())
    }
}

impl AstNodeFactory {
    pub unsafe fn new_number_literal(&self, number: f64, pos: i32) -> Ptr<Literal> {
        let mut int_value: i32 = 0;
        if double_to_smi_integer(number, int_value.p()) {
            return self.new_smi_literal(int_value, pos);
        }
        self.zone.make(Literal::with_number(number, pos))
    }
}
