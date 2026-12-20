// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast.cc, src/ast/ast.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_extension::Extension;
use crate::lib::forward_list::{ForwardListAstRawString, __forward_list_iterator, __forward_list_node, ne};
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::vector::vector;
use crate::src::ast::modules;
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, AstValueFactory, EmptyString, Factory};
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
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::threaded_list::{Next, NextWithT};
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::common::globals::{
    AllocationHint, AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, LanguageMode, LookupHoistingMode, MAX_UINT32,
    NO_SOURCE_POSITION, RELAXED_LOAD, RELEASE_STORE, VariableKind, VariableMode,
};
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles;
use crate::src::handles::handles::{Handle, HandleScope, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory;
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, FactoryBase, Isolate,
    MakeWithIsolateAndBoilerplate, NewHeapNumber, NewRawStringWithMap, ReadOnlyRoots,
};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::conversions::{
    BigintProcessor, Construct, StringToBigIntHelper, bigint_literal, double_to_smi_integer,
    double_to_uint32_if_equal_to_self,
};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, is_double_elements_kind, is_smi_or_object_elements_kind,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::function_kind::{FunctionKind, is_accessor_function, is_concise_method};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{TheHole, UninitializedHole};
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_uninitialized_hole_object};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::union::{Number, Union3};
use crate::src::parsing::parser_base;
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::roots::roots;
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction};
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::double_to_boolean;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{NewWithKind, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
#[cfg(not(feature = "libv8.so"))]
use crate::src::interpreter::bytecode_generator::GetOrBuildDescription;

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

impl Statement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNodeNodeType) -> Self { Self { base: AstNode::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: AstNode,
}

impl Expression {
    /// True if either null literal or undefined literal.
    #[inline]
    pub unsafe fn is_null_or_undefined_literal(this: *const Self) -> bool {
        Self::is_null_literal(this) || Self::is_undefined_literal(this)
    }

    #[inline]
    pub unsafe fn is_pattern(this: *mut Self) -> bool {
        const { assert!(AstNodeNodeType::ObjectLiteral as i32 + 1 == AstNodeNodeType::ArrayLiteral as i32) };
        is_in_range_node_type((*this).base.node_type(), AstNodeNodeType::ObjectLiteral, AstNodeNodeType::ArrayLiteral)
    }

    #[inline]
    pub unsafe fn is_parenthesized(self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.base.bit_field)
    }

    #[inline]
    pub unsafe fn mark_parenthesized(this: *mut Self) {
        (*this).base.bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_6 },
            0,
        >((*this).base.bit_field, true);
    }

    #[inline]
    pub unsafe fn clear_parenthesized(this: *mut Self) {
        (*this).base.bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_6 },
            0,
        >((*this).base.bit_field, false);
    }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: AstNode::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FailureExpression {
    pub base: Expression,
}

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

impl BreakableStatement {
    #[inline]
    pub unsafe fn new(position: i32, type_: AstNodeNodeType) -> Self { Self { base: Statement::new(position, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: BreakableStatement,
    pub statements: ZoneList<*mut Statement>,
    pub scope: *mut Scope,
}

impl Block {
    #[inline]
    pub unsafe fn statements(this: *mut Self) -> *mut ZoneList<*mut Statement> { &raw mut (*this).statements }

    #[inline]
    pub unsafe fn ignore_completion_value(this: *const Self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_breakable(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_initialization_block_for_parameters(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope }

    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope = scope; }

    #[inline]
    pub unsafe fn initialize_statements(
        this: *mut Self,
        statements: *const ScopedList<*mut Statement>,
        zone: *mut Zone,
    ) {
        ZoneList::<*mut Statement>::assign_move(
            &raw mut (*this).statements,
            &mut ZoneList::<*mut Statement>::with_other_vector(
                <ScopedList<*mut Statement>>::to_const_vector(statements),
                zone,
            ),
        );
    }

    #[inline]
    pub unsafe fn with_zone(
        zone: *mut Zone,
        capacity: i32,
        ignore_completion_value: bool,
        is_breakable: bool,
        is_initialization_block_for_parameters: bool,
    ) -> Self {
        let mut this = Self {
            base: BreakableStatement::new(NO_SOURCE_POSITION, AstNodeNodeType::Block),
            statements: ZoneList::<*mut Statement>::new(capacity, zone),
            scope: std::ptr::null_mut::<Scope>(),
        };
        this.base.base.base.bit_field |=
            <BitField<bool, 6, 1>>::encode::<{ BIT_FIELD_SHIFT_6 }>(ignore_completion_value)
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
        Self::with_zone(
            std::ptr::null_mut::<Zone>(),
            0,
            ignore_completion_value,
            is_breakable,
            is_initialization_block_for_parameters,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Declaration {
    pub base: AstNode,
    pub var: *mut Variable,
    pub next: *mut Declaration,
}

impl Declaration {
    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { (*this).var }

    #[inline]
    pub unsafe fn set_var(this: *mut Self, var: *mut Variable) { (*this).var = var; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self {
            base: AstNode::new(pos, type_),
            var: std::ptr::null_mut::<Variable>(),
            next: std::ptr::null_mut::<Self>(),
        }
    }

    /// Declarations list threaded through the declarations.
    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

rt::forward!(Declaration as Next: next(this: *mut Self) -> *mut *mut Declaration = Self::next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Declaration,
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new(pos: i32, is_nested: bool) -> Self {
        let mut this = Self { base: Declaration::new(pos, AstNodeNodeType::VariableDeclaration) };
        this.base.base.bit_field = <BitField<bool, 6, 1>>::update::<
            { <BitField<bool, 6, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_6 },
            0,
        >(this.base.base.bit_field, is_nested);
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
    pub scope: *mut Scope,
}

impl NestedVariableDeclaration {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope }

    #[inline]
    pub unsafe fn new(scope: *mut Scope, pos: i32) -> Self { Self { base: VariableDeclaration::new(pos, true), scope } }
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn as_nested(this: *mut Self) -> *mut NestedVariableDeclaration {
        if <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>((*this).base.base.bit_field) {
            this as *mut NestedVariableDeclaration
        } else {
            std::ptr::null_mut::<NestedVariableDeclaration>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base: Declaration,
    pub fun: *mut FunctionLiteral,
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn fun(this: *const Self) -> *mut FunctionLiteral { (*this).fun }

    #[inline]
    pub unsafe fn new(fun: *mut FunctionLiteral, pos: i32) -> Self {
        Self { base: Declaration::new(pos, AstNodeNodeType::FunctionDeclaration), fun }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatement {
    pub base: BreakableStatement,
    pub body: *mut Statement,
}

impl IterationStatement {
    #[inline]
    pub unsafe fn body(self) -> *mut Statement { self.body }

    #[inline]
    pub unsafe fn set_body(this: *mut Self, s: *mut Statement) { (*this).body = s; }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self { base: BreakableStatement::new(pos, type_), body: std::ptr::null_mut::<Statement>() }
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self, body: *mut Statement) { (*this).body = body; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: IterationStatement,
    pub cond: *mut Expression,
}

impl DoWhileStatement {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, cond: *mut Expression, body: *mut Statement) {
        IterationStatement::initialize(this as *mut IterationStatement, body);
        (*this).cond = cond;
    }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNodeNodeType::DoWhileStatement),
            cond: std::ptr::null_mut::<Expression>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: IterationStatement,
    pub cond: *mut Expression,
}

impl WhileStatement {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, cond: *mut Expression, body: *mut Statement) {
        IterationStatement::initialize(this as *mut IterationStatement, body);
        (*this).cond = cond;
    }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNodeNodeType::WhileStatement),
            cond: std::ptr::null_mut::<Expression>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: IterationStatement,
    pub init: *mut Statement,
    pub cond: *mut Expression,
    pub next: *mut Statement,
}

impl ForStatement {
    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        init: *mut Statement,
        cond: *mut Expression,
        next: *mut Statement,
        body: *mut Statement,
    ) {
        IterationStatement::initialize(this as *mut IterationStatement, body);
        (*this).init = init;
        (*this).cond = cond;
        (*this).next = next;
    }

    #[inline]
    pub unsafe fn init(this: *const Self) -> *mut Statement { (*this).init }

    #[inline]
    pub unsafe fn cond(this: *const Self) -> *mut Expression { (*this).cond }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Statement { (*this).next }

    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        Self {
            base: IterationStatement::new(pos, AstNodeNodeType::ForStatement),
            init: std::ptr::null_mut::<Statement>(),
            cond: std::ptr::null_mut::<Expression>(),
            next: std::ptr::null_mut::<Statement>(),
        }
    }
}

/// Shared class for for-in and for-of statements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachStatement {
    pub base: IterationStatement,
    pub each: *mut Expression,
    pub subject: *mut Expression,
    pub subject_scope: *mut Scope,
}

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
    pub unsafe fn visit_mode_string(mode: VisitMode) -> *const i8 {
        (if matches!(mode, VisitMode::ITERATE) { rt::literal(b"for-of\0") } else { rt::literal(b"for-in\0") })
            as *const i8
    }

    #[inline]
    pub unsafe fn initialize(
        this: *mut Self,
        each: *mut Expression,
        subject: *mut Expression,
        body: *mut Statement,
        subject_scope: *mut Scope,
    ) {
        IterationStatement::initialize(this as *mut IterationStatement, body);
        (*this).each = each;
        (*this).subject = subject;
        (*this).subject_scope = subject_scope;
    }

    #[inline]
    pub unsafe fn each(this: *const Self) -> *mut Expression { (*this).each }

    #[inline]
    pub unsafe fn subject(this: *const Self) -> *mut Expression { (*this).subject }

    /// The parser wraps the `subject` expression into a hidden block scope
    /// in some cases. Otherwise the debugger gets confused when pausing in the
    /// `subject` expression.
    #[inline]
    pub unsafe fn subject_scope(this: *const Self) -> *mut Scope { (*this).subject_scope }

    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self {
        Self {
            base: IterationStatement::new(pos, type_),
            each: std::ptr::null_mut::<Expression>(),
            subject: std::ptr::null_mut::<Expression>(),
            subject_scope: std::ptr::null_mut::<Scope>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStatement {
    pub base: ForEachStatement,
}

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

impl ForOfStatement {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> IteratorType { (*this).type_ }

    #[inline]
    pub unsafe fn new(pos: i32, type_: IteratorType) -> Self {
        Self { base: ForEachStatement::new(pos, AstNodeNodeType::ForOfStatement), type_ }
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
    pub unsafe fn set_expression(this: *mut Self, e: *mut Expression) { (*this).expression = e; }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::ExpressionStatement), expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatement {
    pub base: Statement,
}

impl JumpStatement {
    #[inline]
    pub unsafe fn new(pos: i32, type_: AstNodeNodeType) -> Self { Self { base: Statement::new(pos, type_) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: JumpStatement,
    pub target: *mut IterationStatement,
}

impl ContinueStatement {
    #[inline]
    pub unsafe fn target(self) -> *mut IterationStatement { self.target }

    #[inline]
    pub unsafe fn new(target: *mut IterationStatement, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNodeNodeType::ContinueStatement), target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: JumpStatement,
    pub target: *mut BreakableStatement,
}

impl BreakStatement {
    #[inline]
    pub unsafe fn target(self) -> *mut BreakableStatement { self.target }

    #[inline]
    pub unsafe fn new(target: *mut BreakableStatement, pos: i32) -> Self {
        Self { base: JumpStatement::new(pos, AstNodeNodeType::BreakStatement), target }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: JumpStatement,
    pub expression: *mut Expression,
    pub end_position: i32,
}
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
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ReturnStatementType {
        <BitField<ReturnStatementType, 6, 2>>::decode((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_async_return(this: *const Self) -> bool {
        !matches!(Self::type_(this), ReturnStatementType::Normal)
    }

    #[inline]
    pub unsafe fn is_synthetic_async_return(this: *const Self) -> bool {
        matches!(Self::type_(this), ReturnStatementType::SyntheticAsyncReturn)
    }

    /// This constant is used to indicate that the return position
    /// from the FunctionLiteral should be used when emitting code.
    pub const FUNCTION_LITERAL_RETURN_POSITION: i32 = -2;

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, type_: ReturnStatementType, pos: i32, end_position: i32) -> Self {
        let mut this =
            Self { base: JumpStatement::new(pos, AstNodeNodeType::ReturnStatement), expression, end_position };
        this.base.base.base.bit_field |= <BitField<ReturnStatementType, 6, 2>>::encode(type_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStatement {
    pub base: Statement,
    pub scope: *mut Scope,
    pub expression: *mut Expression,
    pub statement: *mut Statement,
}

impl WithStatement {
    #[inline]
    pub unsafe fn scope(this: *mut Self) -> *mut Scope { (*this).scope }

    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement { (*this).statement }

    #[inline]
    pub unsafe fn set_statement(this: *mut Self, s: *mut Statement) { (*this).statement = s; }

    #[inline]
    pub unsafe fn new(scope: *mut Scope, expression: *mut Expression, statement: *mut Statement, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::WithStatement), scope, expression, statement }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClause {
    pub label: *mut Expression,
    pub statements: ZoneList<*mut Statement>,
}

impl CaseClause {
    #[inline]
    pub unsafe fn is_default(this: *const Self) -> bool { (*this).label.is_null() }

    #[inline]
    pub unsafe fn label(this: *const Self) -> *mut Expression { (*this).label }

    #[inline]
    pub unsafe fn statements(this: *mut Self) -> *mut ZoneList<*mut Statement> { &raw mut (*this).statements }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: BreakableStatement,
    pub tag: *mut Expression,
    pub cases: ZoneList<*mut CaseClause>,
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn tag(this: *const Self) -> *mut Expression { (*this).tag }

    #[inline]
    pub unsafe fn set_tag(this: *mut Self, t: *mut Expression) { (*this).tag = t; }

    #[inline]
    pub unsafe fn cases(this: *mut Self) -> *mut ZoneList<*mut CaseClause> { &raw mut (*this).cases }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, tag: *mut Expression, pos: i32) -> Self {
        Self {
            base: BreakableStatement::new(pos, AstNodeNodeType::SwitchStatement),
            tag,
            cases: ZoneList::<*mut CaseClause>::new(4, zone),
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
    pub condition: *mut Expression,
    pub then_statement: *mut Statement,
    pub else_statement: *mut Statement,
}

impl IfStatement {
    #[inline]
    pub unsafe fn has_else_statement(this: *const Self) -> bool { !(*(*this).else_statement).base.is_empty_statement() }

    #[inline]
    pub unsafe fn condition(this: *const Self) -> *mut Expression { (*this).condition }

    #[inline]
    pub unsafe fn then_statement(this: *const Self) -> *mut Statement { (*this).then_statement }

    #[inline]
    pub unsafe fn else_statement(this: *const Self) -> *mut Statement { (*this).else_statement }

    #[inline]
    pub unsafe fn set_then_statement(this: *mut Self, s: *mut Statement) { (*this).then_statement = s; }

    #[inline]
    pub unsafe fn set_else_statement(this: *mut Self, s: *mut Statement) { (*this).else_statement = s; }

    #[inline]
    pub unsafe fn new(
        condition: *mut Expression,
        then_statement: *mut Statement,
        else_statement: *mut Statement,
        pos: i32,
    ) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::IfStatement), condition, then_statement, else_statement }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub try_block: *mut Block,
}

impl TryStatement {
    #[inline]
    pub unsafe fn try_block(self) -> *mut Block { self.try_block }

    #[inline]
    pub unsafe fn set_try_block(this: *mut Self, b: *mut Block) { (*this).try_block = b; }

    #[inline]
    pub unsafe fn new(try_block: *mut Block, pos: i32, type_: AstNodeNodeType) -> Self {
        Self { base: Statement::new(pos, type_), try_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatement {
    pub base: TryStatement,
    pub scope: *mut Scope,
    pub catch_block: *mut Block,
    pub catch_prediction: CatchPrediction,
}

impl TryCatchStatement {
    #[inline]
    pub unsafe fn scope(this: *mut Self) -> *mut Scope { (*this).scope }

    #[inline]
    pub unsafe fn catch_block(this: *const Self) -> *mut Block { (*this).catch_block }

    #[inline]
    pub unsafe fn set_catch_block(this: *mut Self, b: *mut Block) { (*this).catch_block = b; }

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
    pub unsafe fn get_catch_prediction(this: *const Self, outer_catch_prediction: CatchPrediction) -> CatchPrediction {
        if matches!((*this).catch_prediction, CatchPrediction::UNCAUGHT) {
            return outer_catch_prediction;
        }
        (*this).catch_prediction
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
    pub unsafe fn should_clear_exception(this: *const Self, outer_catch_prediction: CatchPrediction) -> bool {
        if matches!((*this).catch_prediction, CatchPrediction::UNCAUGHT_ASYNC_AWAIT) {
            return false;
        }
        !matches!((*this).catch_prediction, CatchPrediction::UNCAUGHT)
            || !matches!(outer_catch_prediction, CatchPrediction::UNCAUGHT)
    }

    #[inline]
    pub unsafe fn is_try_catch_for_async(this: *mut Self) -> bool {
        matches!((*this).catch_prediction, CatchPrediction::ASYNC_AWAIT)
    }

    #[inline]
    pub unsafe fn new(
        try_block: *mut Block,
        scope: *mut Scope,
        catch_block: *mut Block,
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
    pub finally_block: *mut Block,
}

impl TryFinallyStatement {
    #[inline]
    pub unsafe fn finally_block(this: *const Self) -> *mut Block { (*this).finally_block }

    #[inline]
    pub unsafe fn set_finally_block(this: *mut Self, b: *mut Block) { (*this).finally_block = b; }

    #[inline]
    pub unsafe fn new(try_block: *mut Block, finally_block: *mut Block, pos: i32) -> Self {
        Self { base: TryStatement::new(try_block, pos, AstNodeNodeType::TryFinallyStatement), finally_block }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerStatement {
    pub base: Statement,
}

impl DebuggerStatement {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Statement::new(pos, AstNodeNodeType::DebuggerStatement) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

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
    pub var: *mut Variable,
    pub statement: *mut Statement,
    pub next: *mut SloppyBlockFunctionStatement,
}

impl SloppyBlockFunctionStatement {
    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement { (*this).statement }

    #[inline]
    pub unsafe fn set_statement(this: *mut Self, statement: *mut Statement) { (*this).statement = statement; }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { Variable::scope((*this).var) }

    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { (*this).var }

    #[inline]
    pub unsafe fn init(this: *const Self) -> TokenValue {
        <BitField<TokenValue, 6, 8>>::decode::<{ <BitField<TokenValue, 6, 8>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_6 }>(
            (*this).base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString { Variable::raw_name((*this).var) }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }

    #[inline]
    pub unsafe fn new(pos: i32, var: *mut Variable, init: TokenValue, statement: *mut Statement) -> Self {
        let mut this = Self {
            base: Statement::new(pos, AstNodeNodeType::SloppyBlockFunctionStatement),
            var,
            statement,
            next: std::ptr::null_mut::<Self>(),
        };
        this.base.base.bit_field = <BitField<TokenValue, 6, 8>>::update_6(this.base.base.bit_field, init);
        this
    }
}

rt::forward!(SloppyBlockFunctionStatement as Next: next(this: *mut Self) -> *mut *mut SloppyBlockFunctionStatement = Self::next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Literal {
    pub base: Expression,
    pub string: *const AstRawString,
}

impl Literal {
    #[inline(always)]
    pub unsafe fn cons_string(&self) -> *mut *mut AstConsString { &raw const self.string as *mut *mut AstConsString }

    #[inline(always)]
    pub unsafe fn smi(&self) -> *mut i32 { &raw const self.string as *mut i32 }

    #[inline(always)]
    pub unsafe fn number(&self) -> *mut f64 { &raw const self.string as *mut f64 }

    #[inline(always)]
    pub unsafe fn bigint(&self) -> *mut AstBigInt { &raw const self.string as *mut AstBigInt }

    #[inline(always)]
    pub unsafe fn boolean(&self) -> *mut bool { &raw const self.string as *mut bool }
}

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
    pub unsafe fn type_(self) -> LiteralType { <BitField<LiteralType, 7, 4>>::decode(self.base.base.bit_field) }

    #[inline]
    pub unsafe fn as_raw_property_name(this: *mut Self) -> *const AstRawString { (*this).string }

    #[inline]
    pub unsafe fn as_smi_literal(mut self) -> TaggedSmi { Smi::from_int(*self.smi()) }

    #[inline]
    pub unsafe fn as_boolean_literal(mut self) -> bool { *self.boolean() }

    /// Returns true if literal represents a Number.
    #[inline]
    pub unsafe fn is_number(self) -> bool {
        matches!(self.type_(), LiteralType::HeapNumber) || matches!(self.type_(), LiteralType::Smi)
    }

    #[inline]
    pub unsafe fn as_number(mut self) -> f64 {
        match self.type_() {
            LiteralType::Smi => *self.smi() as f64,
            LiteralType::HeapNumber => *self.number(),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn as_bigint(mut self) -> AstBigInt { *self.bigint() }

    #[inline]
    pub unsafe fn is_raw_string(self) -> bool { matches!(self.type_(), LiteralType::String) }

    #[inline]
    pub unsafe fn as_raw_string(this: *mut Self) -> *const AstRawString { (*this).string }

    #[inline]
    pub unsafe fn as_cons_string(this: *mut Self) -> *mut AstConsString { *(*this).cons_string() }

    #[inline]
    pub unsafe fn to_boolean_is_false(this: *const Self) -> bool { !Self::to_boolean_is_true(this) }

    #[inline]
    pub unsafe fn new(smi: i32, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        *this.smi() = smi;
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::Smi);
        this
    }

    #[inline]
    pub unsafe fn with_number(number: f64, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        *this.number() = number;
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::HeapNumber);
        this
    }

    #[inline]
    pub unsafe fn with_bigint(bigint: AstBigInt, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        *this.bigint() = bigint;
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::BigInt);
        this
    }

    #[inline]
    pub unsafe fn with_string(string: *const AstRawString, position: i32) -> Self {
        let mut this = Self { base: Expression::new(position, AstNodeNodeType::Literal), string };
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::String);
        this
    }

    #[inline]
    pub unsafe fn with_string_ast_cons_string(string: *mut AstConsString, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        *this.cons_string() = string;
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::ConsString);
        this
    }

    #[inline]
    pub unsafe fn with_boolean(boolean: bool, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        *this.boolean() = boolean;
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, LiteralType::Boolean);
        this
    }

    #[inline]
    pub unsafe fn with_type(type_: LiteralType, position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(position, AstNodeNodeType::Literal),
            string: std::ptr::null::<AstRawString>(),
        };
        this.base.base.bit_field = <BitField<LiteralType, 7, 4>>::update::<
            { <BitField<LiteralType, 7, 4>>::MASK_LITERAL_TYPE },
            0,
            0,
        >(this.base.base.bit_field, type_);
        this
    }
}

/// Base class for literals that need space in the type feedback vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaterializedLiteral {
    pub base: Expression,
}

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
    pub pattern: *const AstRawString,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> handles::DirectHandle<InternalizedString> {
        handles::DirectHandle::<InternalizedString>::from_handle(AstRawString::string((*this).pattern))
    }

    #[inline]
    pub unsafe fn raw_pattern(this: *const Self) -> *const AstRawString { (*this).pattern }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags }

    #[inline]
    pub unsafe fn new(pattern: *const AstRawString, flags: i32, pos: i32) -> Self {
        Self { base: MaterializedLiteral::new(pos, AstNodeNodeType::RegExpLiteral), flags, pattern }
    }
}

/// Base class for Array and Object literals
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateLiteral {
    pub base: MaterializedLiteral,
}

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
    pub unsafe fn set_is_simple(this: *mut Self, is_simple: bool) {
        (*this).bit_field = <BitField<bool, 3, 1>>::update::<
            { <BitField<bool, 3, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_3 },
            0,
        >((*this).bit_field, is_simple);
    }

    #[inline]
    pub unsafe fn set_boilerplate_descriptor_kind(this: *mut Self, kind: ElementsKind) {
        (*this).bit_field = <BitField<ElementsKind, 4, 3>>::update_elements_kind::<
            { <BitField<ElementsKind, 4, 3>>::MASK_ELEMENTS_KIND },
            { BIT_FIELD_SHIFT_4 },
        >((*this).bit_field, kind);
    }

    #[inline]
    pub unsafe fn set_depth(this: *mut Self, depth: DepthKind) {
        (*this).bit_field = <BitField<DepthKind, 0, 2>>::update::<{ <BitField<DepthKind, 0, 2>>::MASK_DEPTH_KIND }, 0, 0>(
            (*this).bit_field,
            depth,
        );
    }

    #[inline]
    pub unsafe fn set_needs_initial_allocation_site(this: *mut Self, required: bool) {
        (*this).bit_field = <BitField<bool, 2, 1>>::update::<
            { <BitField<bool, 2, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_2 },
            0,
        >((*this).bit_field, required);
    }
}

/// Common supertype for ObjectLiteralProperty and ClassLiteralProperty
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralProperty {
    pub key_and_is_computed_name: PointerWithPayload<Expression, bool, 1>,
    pub value: *mut Expression,
}

impl LiteralProperty {
    #[inline]
    pub unsafe fn key(self) -> *mut Expression {
        self.key_and_is_computed_name
            .get_pointer::<Expression, { PointerWithPayload::<Expression, bool, 1>::POINTER_MASK }>()
    }

    #[inline]
    pub unsafe fn value(self) -> *mut Expression { self.value }

    #[inline]
    pub unsafe fn is_computed_name(self) -> bool { self.key_and_is_computed_name.get_payload() }

    #[inline]
    pub unsafe fn new(key: *mut Expression, value: *mut Expression, is_computed_name: bool) -> Self {
        Self {
            key_and_is_computed_name: PointerWithPayload::<Expression, bool, 1>::with_pointer_and_payload::<
                *mut Expression,
            >(key, is_computed_name),
            value,
        }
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
    pub unsafe fn kind(this: *const Self) -> ObjectLiteralPropertyKind { (*this).kind }

    /// For the first instance of a property name in an object literal (by
    /// insertion order), this is the index of the last instance. The last
    /// instance is the one that provides the value actually serialized into the
    /// boilerplate.
    #[inline]
    pub unsafe fn set_last_instance_index(this: *mut Self, index: i32) { (*this).value_index = index; }

    #[inline]
    pub unsafe fn last_instance_index(this: *const Self) -> i32 { (*this).value_index }

    #[inline]
    pub unsafe fn set_is_first_instance_of_key(this: *mut Self, is_first: bool) {
        (*this).is_first_instance_of_key = is_first;
    }

    #[inline]
    pub unsafe fn is_first_instance_of_key(this: *const Self) -> bool { (*this).is_first_instance_of_key }

    /// For an instance of a property name in an object literal, this indicates
    /// whether the last instance of this property name is an accessor that can
    /// still be paired with a complementary accessor earlier in the object
    /// literal.
    #[inline]
    pub unsafe fn set_is_complementary_accessor_candidate(this: *mut Self, is_candidate: bool) {
        (*this).is_complementary_accessor_candidate = is_candidate;
    }

    #[inline]
    pub unsafe fn is_complementary_accessor_candidate(this: *const Self) -> bool {
        (*this).is_complementary_accessor_candidate
    }

    #[inline]
    pub unsafe fn is_null_prototype(this: *const Self) -> bool {
        Self::is_prototype(this) && Expression::is_null_literal((*this).base.value())
    }

    #[inline]
    pub unsafe fn is_prototype(this: *const Self) -> bool {
        matches!(Self::kind(this), ObjectLiteralPropertyKind::PROTOTYPE)
    }
}

/// class for build object boilerplate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub properties: *mut ZoneList<*mut ObjectLiteralProperty>,
    pub boilerplate_properties: u32,
    pub boilerplate_description: Handle<ObjectBoilerplateDescription>,
}

impl ObjectLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(
        properties: *mut ZoneList<*mut ObjectLiteralProperty>,
        boilerplate_properties: u32,
        has_rest_property: bool,
    ) -> Self {
        let mut this = Self {
            base: LiteralBoilerplateBuilder::new(),
            properties,
            boilerplate_properties,
            boilerplate_description: Handle::<ObjectBoilerplateDescription>::new(),
        };
        this.base.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(has_rest_property)
            | <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(false);
        this
    }

    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> handles::DirectHandle<ObjectBoilerplateDescription> {
        handles::DirectHandle::<ObjectBoilerplateDescription>::from_handle((*this).boilerplate_description)
    }

    #[inline]
    pub unsafe fn properties_count(this: *const Self) -> i32 { (*this).boilerplate_properties as i32 }

    #[inline]
    pub unsafe fn properties(this: *const Self) -> *const ZoneList<*mut ObjectLiteralProperty> { (*this).properties }

    #[inline]
    pub unsafe fn has_elements(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).base.bit_field)
    }

    #[inline]
    pub unsafe fn has_rest_property(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).base.bit_field)
    }

    #[inline]
    pub unsafe fn fast_elements(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>((*this).base.bit_field)
    }

    #[inline]
    pub unsafe fn has_null_prototype(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).base.bit_field)
    }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> Handle<ObjectBoilerplateDescription>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        ObjectBoilerplateDescription: MakeWithIsolateAndBoilerplate<IsolateT>,
        FactoryBase<T>: Isolate<IsolateT>
            + NewHeapNumber<{ AllocationType::Old as u8 }>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + UninitializedValue,
        IsolateT: Factory<T> + BigintProcessor,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        TaggedSmi: modules::Handle<IsolateT, Smi> + DirectHandle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        if (*this).boilerplate_description.base.is_null() {
            Self::build_boilerplate_description::<IsolateT, T>(this, isolate);
        }
        (*this).boilerplate_description
    }

    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        ObjectBoilerplateDescription: MakeWithIsolateAndBoilerplate<IsolateT>,
        FactoryBase<T>: Isolate<IsolateT>
            + NewHeapNumber<{ AllocationType::Old as u8 }>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + UninitializedValue,
        IsolateT: Factory<T> + BigintProcessor,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        TaggedSmi: modules::Handle<IsolateT, Smi> + DirectHandle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        if !(*this).boilerplate_description.base.is_null() {
            return;
        }
        let mut backing_store_size: i32 = 0;
        let mut saw_computed_name = false;
        let mut boilerplate_property_count: i32 = 0;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), i);
                if ObjectLiteralProperty::is_prototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    saw_computed_name = true;
                    backing_store_size = backing_store_size.wrapping_add(1);
                    break 'next;
                }
                let key = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                if saw_computed_name {
                    if Literal::is_property_name(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                    break 'next;
                }
                if ObjectLiteralProperty::is_first_instance_of_key(property) {
                    boilerplate_property_count = boilerplate_property_count.wrapping_add(1);
                    if Literal::is_property_name(key) {
                        backing_store_size = backing_store_size.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
        let boilerplate_description = FactoryBase::<T>::new_object_boilerplate_description::<IsolateT>(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            boilerplate_property_count as u32,
            backing_store_size as u32,
        );
        let mut position: i32 = 0;
        let mut i: i32 = 0;
        'outer: while i < ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)) {
            'next: {
                let mut property = *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), i);
                if ObjectLiteralProperty::is_prototype(property) {
                    break 'next;
                }
                if (*property).base.is_computed_name() {
                    break 'outer;
                }
                if ObjectLiteralProperty::emit_store(property) {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                } else {
                    if !ObjectLiteralProperty::is_first_instance_of_key(property) {
                        break 'next;
                    }
                    property = *ZoneList::<*mut ObjectLiteralProperty>::at(
                        Self::properties(this),
                        ObjectLiteralProperty::last_instance_index(property),
                    );
                }
                let m_literal = AstNode::as_materialized_literal((*property).base.value() as *mut AstNode);
                if !m_literal.is_null() {
                    LiteralBoilerplateBuilder::build_constants::<IsolateT, T>(
                        this as *mut LiteralBoilerplateBuilder,
                        isolate,
                        m_literal,
                    );
                }
                // Add CONSTANT and COMPUTED properties to boilerplate. Use the
                // 'uninitialized' Oddball for COMPUTED properties, the real value is filled
                // in at runtime. The enumeration order is maintained.
                let key_literal = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                let mut element_index: u32 = 0;
                let key: handles::DirectHandle<Union3<Smi, InternalizedString, HeapNumber>> = if Literal::as_array_index(
                    key_literal,
                    &raw mut element_index,
                ) {
                    handles::DirectHandle::<Union3<Smi, InternalizedString, HeapNumber>>::from_handle_number(
                        FactoryBase::<T>::new_number_from_uint::<IsolateT, { AllocationType::Old as u8 }>(
                            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                            element_index,
                        ),
                    )
                } else {
                    handles::DirectHandle::<Union3<Smi, InternalizedString, HeapNumber>>::from_handle_internalized_string(AstRawString::string(Literal::as_raw_property_name(key_literal)))
                };
                let value =
                    LiteralBoilerplateBuilder::get_boilerplate_value::<IsolateT, T>((*property).base.value(), isolate);
                ObjectBoilerplateDescription::set_key_value(
                    boilerplate_description.arrow().arrow(),
                    position,
                    key.deref_2(),
                    value.deref_object(),
                );
                position = position.wrapping_add(1);
            }
            i += 1;
        }
        ObjectBoilerplateDescription::set_flags(
            boilerplate_description.arrow().arrow(),
            Self::encode_literal_type(this),
        );
        (*this).boilerplate_description = boilerplate_description;
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        !Self::has_elements(this)
            && Self::properties_count(this) == 0
            && ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)) == 0
    }

    #[inline]
    pub unsafe fn is_empty_object_literal(this: *const Self) -> bool {
        Self::is_empty(this) && !Self::has_null_prototype(this)
    }

    #[inline]
    pub unsafe fn set_has_elements(this: *mut Self, has_elements: bool) {
        (*this).base.bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_7 },
            0,
        >((*this).base.bit_field, has_elements);
    }

    #[inline]
    pub unsafe fn set_fast_elements(this: *mut Self, fast_elements: bool) {
        (*this).base.bit_field = <BitField<bool, 9, 1>>::update::<
            { <BitField<bool, 9, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_9 },
            0,
        >((*this).base.bit_field, fast_elements);
    }

    #[inline]
    pub unsafe fn set_has_null_protoype(this: *mut Self, has_null_prototype: bool) {
        (*this).base.bit_field = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
            0,
        >((*this).base.bit_field, has_null_prototype);
    }
}

/// An object literal has a boilerplate object that is used
/// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLiteral {
    pub base: AggregateLiteral,
    pub properties: ZoneList<*mut ObjectLiteralProperty>,
    pub home_object: *mut Variable,
    pub builder: ObjectLiteralBoilerplateBuilder,
}
const _: () = assert!((AggregateLiteralFlags::NeedsInitialAllocationSite as i32) < ObjectLiteral::FAST_ELEMENTS as i32);

pub type ObjectLiteralFlags = u32;
impl ObjectLiteral {
    pub const FAST_ELEMENTS: ObjectLiteralFlags = 1 << 3;
    pub const HAS_NULL_PROTOTYPE: ObjectLiteralFlags = 1 << 4;

    #[inline]
    pub unsafe fn properties(this: *mut Self) -> *mut ZoneList<*mut ObjectLiteralProperty> {
        &raw mut (*this).properties
    }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *const ObjectLiteralBoilerplateBuilder { &raw const (*this).builder }

    #[inline]
    pub unsafe fn builder_mut(this: *mut Self) -> *mut ObjectLiteralBoilerplateBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn home_object(this: *const Self) -> *mut Variable { (*this).home_object }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        properties: *const ScopedList<*mut ObjectLiteralProperty>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) {
        *(this as *mut AggregateLiteral) = AggregateLiteral::new(pos, AstNodeNodeType::ObjectLiteral);
        (*this).properties = ZoneList::<*mut ObjectLiteralProperty>::with_other_vector(
            <ScopedList<*mut ObjectLiteralProperty>>::to_const_vector(properties),
            zone,
        );
        (*this).home_object = home_object;
        (*this).builder = ObjectLiteralBoilerplateBuilder::new(
            &raw mut (*this).properties,
            boilerplate_properties,
            has_rest_property,
        );
    }
}

/// class for build boilerplate for array literal, including
/// array_literal, spread call elements
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteralBoilerplateBuilder {
    pub base: LiteralBoilerplateBuilder,
    pub values: *const ZoneList<*mut Expression>,
    pub first_spread_index: i32,
    pub boilerplate_description: Handle<ArrayBoilerplateDescription>,
}

impl ArrayLiteralBoilerplateBuilder {
    #[inline]
    pub unsafe fn new(values: *const ZoneList<*mut Expression>, first_spread_index: i32) -> Self {
        Self {
            base: LiteralBoilerplateBuilder::new(),
            values,
            first_spread_index,
            boilerplate_description: Handle::<ArrayBoilerplateDescription>::new(),
        }
    }

    #[inline]
    pub unsafe fn boilerplate_description(this: *const Self) -> handles::DirectHandle<ArrayBoilerplateDescription> {
        handles::DirectHandle::<ArrayBoilerplateDescription>::from_handle((*this).boilerplate_description)
    }

    /// Assemble bitfield of flags for the CreateArrayLiteral helper.
    #[inline]
    pub unsafe fn compute_flags(this: *const Self) -> i32 { (*this).base.compute_flags() }

    #[inline]
    pub unsafe fn first_spread_index(this: *const Self) -> i32 { (*this).first_spread_index }

    /// Get the boilerplate description, populating it if necessary.
    #[inline]
    pub unsafe fn get_or_build_boilerplate_description<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> Handle<ArrayBoilerplateDescription>
    where
        Self: BuildBoilerplateDescription<IsolateT>,
    {
        if (*this).boilerplate_description.base.is_null() {
            <Self as BuildBoilerplateDescription<IsolateT>>::build_boilerplate_description(this, isolate);
        }
        (*this).boilerplate_description
    }
}

/// An array literal has a literals object that is used
/// for minimizing the work when constructing it at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLiteral {
    pub base: AggregateLiteral,
    pub values: ZoneList<*mut Expression>,
    pub builder: ArrayLiteralBoilerplateBuilder,
}

impl ArrayLiteral {
    #[inline]
    pub unsafe fn values(this: *const Self) -> *const ZoneList<*mut Expression> { &raw const (*this).values }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *const ArrayLiteralBoilerplateBuilder { &raw const (*this).builder }

    #[inline]
    pub unsafe fn builder_mut(this: *mut Self) -> *mut ArrayLiteralBoilerplateBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        values: *const ScopedList<*mut Expression>,
        first_spread_index: i32,
        pos: i32,
    ) {
        *(this as *mut AggregateLiteral) = AggregateLiteral::new(pos, AstNodeNodeType::ArrayLiteral);
        (*this).values = ZoneList::<*mut Expression>::with_other_vector(
            <ScopedList<*mut Expression>>::to_const_vector(values),
            zone,
        );
        (*this).builder = ArrayLiteralBoilerplateBuilder::new(&raw const (*this).values, first_spread_index);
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

impl ThisExpression {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self { Self { base: Expression::new(pos, AstNodeNodeType::ThisExpression) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableProxy {
    pub base: Expression,
    /// if !is_resolved
    pub raw_name: *const AstRawString,
    pub next_unresolved: *mut VariableProxy,
}

impl VariableProxy {
    /// if is_resolved
    #[inline(always)]
    pub unsafe fn var_value(&self) -> *mut *mut Variable { &raw const self.raw_name as *mut *mut Variable }
}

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
    pub unsafe fn filter(t: *mut *mut VariableProxy) -> *mut *mut VariableProxy {
        let mut n = t;
        // Skip over possibly removed values.
        while !(*n).is_null() && VariableProxy::is_removed_from_unresolved(*n) {
            n = VariableProxy::next(*n);
        }
        n
    }

    #[inline]
    pub unsafe fn start(head: *mut *mut VariableProxy) -> *mut *mut VariableProxy { Self::filter(head) }

    #[inline]
    pub unsafe fn next(t: *mut VariableProxy) -> *mut *mut VariableProxy { Self::filter(VariableProxy::next(t)) }
}

impl VariableProxy {
    #[inline]
    pub unsafe fn is_valid_reference_expression(this: *const Self) -> bool { !Self::is_new_target(this) }

    #[inline]
    pub unsafe fn name(this: *const Self) -> handles::DirectHandle<InternalizedString> {
        handles::DirectHandle::<InternalizedString>::from_handle(AstRawString::string(Self::raw_name(this)))
    }

    #[inline]
    pub unsafe fn raw_name(this: *const Self) -> *const AstRawString {
        if Self::is_resolved(this) { Variable::raw_name(*(*this).var_value()) } else { (*this).raw_name }
    }

    #[inline]
    pub unsafe fn var(this: *const Self) -> *mut Variable { *(*this).var_value() }

    #[inline]
    pub unsafe fn set_var(this: *mut Self, v: *mut Variable) { *(*this).var_value() = v; }

    #[inline]
    pub unsafe fn location(this: *mut Self) -> ScannerLocation {
        ScannerLocation::with_b(
            (*this).base.base.position(),
            (*this).base.base.position().wrapping_add(AstRawString::length(Self::raw_name(this))),
        )
    }

    #[inline]
    pub unsafe fn is_assigned(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_assigned(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_7 },
            0,
        >((*this).base.base.bit_field, true);
        if Self::is_resolved(this) {
            Variable::set_maybe_assigned_2(Self::var(this));
        }
    }

    #[inline]
    pub unsafe fn clear_is_assigned(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 7, 1>>::update::<
            { <BitField<bool, 7, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_7 },
            0,
        >((*this).base.base.bit_field, false);
    }

    #[inline]
    pub unsafe fn is_resolved(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_resolved(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 8, 1>>::update::<
            { <BitField<bool, 8, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_8 },
            0,
        >((*this).base.base.bit_field, true);
    }

    #[inline]
    pub unsafe fn is_new_target(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_new_target(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
            0,
        >((*this).base.base.bit_field, true);
    }

    #[inline]
    pub unsafe fn hole_check_mode(this: *const Self) -> HoleCheckMode {
        let mode = <BitField<HoleCheckMode, 12, 1>>::decode((*this).base.base.bit_field);
        mode
    }

    #[inline]
    pub unsafe fn set_needs_hole_check(this: *mut Self) {
        (*this).base.base.bit_field =
            <BitField<HoleCheckMode, 12, 1>>::update_12((*this).base.base.bit_field, HoleCheckMode::Required);
    }

    #[inline]
    pub unsafe fn clear_needs_hole_check(this: *mut Self, var: *mut Variable) {
        (*this).base.base.bit_field =
            <BitField<HoleCheckMode, 12, 1>>::update_12((*this).base.base.bit_field, HoleCheckMode::Elided);
    }

    #[inline]
    pub unsafe fn is_private_name(this: *const Self) -> bool { AstRawString::is_private_name(Self::raw_name(this)) }

    #[inline(always)]
    pub unsafe fn next_unresolved(this: *mut Self) -> *mut Self { (*this).next_unresolved }

    #[inline(always)]
    pub unsafe fn is_removed_from_unresolved(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn mark_removed_from_unresolved(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 9, 1>>::update::<
            { <BitField<bool, 9, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_9 },
            0,
        >((*this).base.base.bit_field, true);
    }

    #[inline]
    pub unsafe fn is_home_object(this: *const Self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_is_home_object(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
            0,
        >((*this).base.base.bit_field, true);
    }

    #[inline]
    pub unsafe fn new(name: *const AstRawString, variable_kind: VariableKind, start_position: i32) -> Self {
        let mut this = Self {
            base: Expression::new(start_position, AstNodeNodeType::VariableProxy),
            raw_name: name,
            next_unresolved: std::ptr::null_mut::<Self>(),
        };
        this.base.base.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(false)
            | <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 11, 1>>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
            | <BitField<HoleCheckMode, 12, 1>>::encode(HoleCheckMode::Elided);
        this
    }

    #[inline(always)]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_unresolved }
}

rt::forward!(UnresolvedNext as NextWithT<VariableProxy>: next(t: *mut VariableProxy) -> *mut *mut VariableProxy = Self::next);

/// Wraps an optional chain to provide a wrapper for jump labels.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalChain {
    pub base: Expression,
    pub expression: *mut Expression,
}

impl OptionalChain {
    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression }

    #[inline]
    pub unsafe fn new(expression: *mut Expression) -> Self {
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
    pub obj: *mut Expression,
    pub key: *mut Expression,
}

impl Property {
    #[inline]
    pub unsafe fn is_optional_chain_link(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn obj(this: *const Self) -> *mut Expression { (*this).obj }

    #[inline]
    pub unsafe fn key(this: *const Self) -> *mut Expression { (*this).key }

    #[inline]
    pub unsafe fn is_super_access(this: *mut Self) -> bool { (*Self::obj(this)).base.is_super_property_reference() }

    #[inline]
    pub unsafe fn is_private_reference(this: *const Self) -> bool { Expression::is_private_name(Self::key(this)) }

    /// Returns the properties assign type.
    #[inline]
    pub unsafe fn get_assign_type(property: *mut Self) -> AssignType {
        if property.is_null() {
            return AssignType::NON_PROPERTY;
        }
        if Self::is_private_reference(property) {
            let proxy = AstNode::as_variable_proxy_mut(Self::key(property) as *mut AstNode);
            let var = VariableProxy::var(proxy);
            match Variable::mode(var) {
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
        let super_access = Self::is_super_access(property);
        if Expression::is_property_name(Self::key(property)) {
            if super_access { AssignType::NAMED_SUPER_PROPERTY } else { AssignType::NAMED_PROPERTY }
        } else if super_access {
            AssignType::KEYED_SUPER_PROPERTY
        } else {
            AssignType::KEYED_PROPERTY
        }
    }

    #[inline]
    pub unsafe fn new(obj: *mut Expression, key: *mut Expression, pos: i32, optional_chain: bool) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::Property), obj, key };
        this.base.base.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(optional_chain);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBase {
    pub base: Expression,
    pub expression: *mut Expression,
    pub arguments: ZoneList<*mut Expression>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpreadPosition {
    NoSpread,
    HasFinalSpread,
    HasNonFinalSpread,
}

impl CallBase {
    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const ZoneList<*mut Expression> { &raw const (*this).arguments }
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
    pub unsafe fn spread_position(this: *const Self) -> SpreadPosition {
        <BitField<SpreadPosition, 7, 2>>::decode((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        type_: AstNodeNodeType,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
    ) {
        *(this as *mut Expression) = Expression::new(pos, type_);
        (*this).expression = expression;
        (*this).arguments = ZoneList::<*mut Expression>::with_other_vector(
            <ScopedList<*mut Expression>>::to_const_vector(arguments),
            zone,
        );
        if has_spread {
            Self::compute_spread_position(this);
        } else {
            (*this).base.base.bit_field |= <BitField<SpreadPosition, 7, 2>>::encode(SpreadPosition::NoSpread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call {
    pub base: CallBase,
}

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
    pub unsafe fn is_possibly_eval(this: *const Self) -> bool {
        BitField::<u32, 11, 20, u32>::decode::<{ BitField::<u32, 11, 20, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_11 }>(
            (*this).base.base.base.bit_field,
        ) > 0
    }

    #[inline]
    pub unsafe fn is_tagged_template(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_optional_chain_link(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).base.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn eval_scope_info_index(this: *const Self) -> u32 {
        BitField::<u32, 11, 20, u32>::decode::<{ BitField::<u32, 11, 20, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_11 }>(
            (*this).base.base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn adjust_eval_scope_info_index(this: *mut Self, delta: i32) {
        (*this).base.base.base.bit_field = BitField::<u32, 11, 20, u32>::update_u32::<
            { BitField::<u32, 11, 20, u32>::MASK_U32 },
            { BitField::<u32, 11, 20, u32>::MAX },
            { BIT_FIELD_SHIFT_11 },
        >(
            (*this).base.base.base.bit_field,
            Self::eval_scope_info_index(this).wrapping_add(delta as u32),
        );
    }

    #[inline]
    pub unsafe fn construct_with_has_spread(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) {
        CallBase::construct(this as *mut CallBase, zone, AstNodeNodeType::Call, expression, arguments, pos, has_spread);
        (*this).base.base.base.bit_field |= <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(false)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(optional_chain)
            | BitField::<u32, 11, 20, u32>::encode::<{ BitField::<u32, 11, 20, u32>::MAX }, { BIT_FIELD_SHIFT_11 }>(
                eval_scope_info_index as u32,
            );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        tag: TaggedTemplateTag,
    ) {
        CallBase::construct(this as *mut CallBase, zone, AstNodeNodeType::Call, expression, arguments, pos, false);
        (*this).base.base.base.bit_field |= <BitField<bool, 9, 1>>::encode::<{ BIT_FIELD_SHIFT_9 }>(true)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(false)
            | BitField::<u32, 11, 20, u32>::encode::<{ BitField::<u32, 11, 20, u32>::MAX }, { BIT_FIELD_SHIFT_11 }>(0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallNew {
    pub base: CallBase,
}

impl CallNew {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
    ) {
        CallBase::construct(
            this as *mut CallBase,
            zone,
            AstNodeNodeType::CallNew,
            expression,
            arguments,
            pos,
            has_spread,
        );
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
    pub expression: *mut SuperCallReference,
}

impl SuperCallForwardArgs {
    #[inline]
    pub unsafe fn expression(self) -> *mut SuperCallReference { self.expression }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, expression: *mut SuperCallReference, pos: i32) -> Self {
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
    pub function: *const RuntimeFunction,
    pub arguments: ZoneList<*mut Expression>,
}

impl CallRuntime {
    #[inline]
    pub unsafe fn arguments(this: *const Self) -> *const ZoneList<*mut Expression> { &raw const (*this).arguments }

    #[inline]
    pub unsafe fn function(this: *const Self) -> *const RuntimeFunction { (*this).function }

    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        function: *const RuntimeFunction,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> Self {
        Self {
            base: Expression::new(pos, AstNodeNodeType::CallRuntime),
            function,
            arguments: ZoneList::<*mut Expression>::with_other_vector(
                <ScopedList<*mut Expression>>::to_const_vector(arguments),
                zone,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryOperation {
    pub base: Expression,
    pub expression: *mut Expression,
}

impl UnaryOperation {
    #[inline]
    pub unsafe fn op(self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            self.base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression }

    #[inline]
    pub unsafe fn new(op: TokenValue, expression: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::UnaryOperation), expression };
        this.base.base.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperation {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl BinaryOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            (*this).base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Expression { (*this).left }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *mut Expression { (*this).right }

    #[inline]
    pub unsafe fn new(op: TokenValue, left: *mut Expression, right: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::BinaryOperation), left, right };
        this.base.base.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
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
    pub first: *mut Expression,
    pub subsequent: ZoneVector<NaryOperationEntry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationEntry {
    pub expression: *mut Expression,
    pub op_position: i32,
}

impl NaryOperationEntry {
    #[inline]
    pub unsafe fn new(e: *mut Expression, pos: i32) -> Self { Self { expression: e, op_position: pos } }
}

impl NaryOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            (*this).base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn first(this: *const Self) -> *mut Expression { (*this).first }

    #[inline]
    pub unsafe fn subsequent(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector::<NaryOperationEntry>::index(&raw const (*this).subsequent, index)).expression
    }

    #[inline]
    pub unsafe fn subsequent_length(this: *const Self) -> usize {
        ZoneVector::<NaryOperationEntry>::size(&raw const (*this).subsequent)
    }

    #[inline]
    pub unsafe fn subsequent_op_position(this: *const Self, index: usize) -> i32 {
        (*ZoneVector::<NaryOperationEntry>::index(&raw const (*this).subsequent, index)).op_position
    }

    #[inline]
    pub unsafe fn add_subsequent(this: *mut Self, mut expr: *mut Expression, mut pos: i32) {
        ZoneVector::<NaryOperationEntry>::emplace_back_3::<*mut Expression, i32>(
            &raw mut (*this).subsequent,
            &raw mut expr,
            &raw mut pos,
        );
    }

    #[inline]
    pub unsafe fn last(this: *const Self) -> *mut Expression {
        (*ZoneVector::<NaryOperationEntry>::index(
            &raw const (*this).subsequent,
            ZoneVector::<NaryOperationEntry>::size(&raw const (*this).subsequent).wrapping_sub(1),
        ))
        .expression
    }

    #[inline]
    pub unsafe fn update_last(this: *mut Self, expr: *mut Expression) {
        (*ZoneVector::<NaryOperationEntry>::index_mut(
            &raw mut (*this).subsequent,
            ZoneVector::<NaryOperationEntry>::size(&raw const (*this).subsequent).wrapping_sub(1),
        ))
        .expression = expr;
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, op: TokenValue, first: *mut Expression, initial_subsequent_size: usize) -> Self {
        let mut this = Self {
            base: Expression::new((*first).base.position(), AstNodeNodeType::NaryOperation),
            first,
            subsequent: ZoneVector::<NaryOperationEntry>::new(zone),
        };
        this.base.base.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        ZoneVector::<NaryOperationEntry>::reserve(&raw mut this.subsequent, initial_subsequent_size);
        this
    }
}

rt::forward!(NaryOperationEntry as NewWithKind<*mut Expression, i32>: new(e: *mut Expression, pos: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountOperation {
    pub base: Expression,
    pub expression: *mut Expression,
}

impl CountOperation {
    #[inline]
    pub unsafe fn is_prefix(self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_postfix(self) -> bool { !self.is_prefix() }

    #[inline]
    pub unsafe fn op(self) -> TokenValue {
        <BitField<TokenValue, 8, 7>>::decode::<{ <BitField<TokenValue, 8, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_8 }>(
            self.base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn expression(self) -> *mut Expression { self.expression }

    #[inline]
    pub unsafe fn new(op: TokenValue, is_prefix: bool, expr: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::CountOperation), expression: expr };
        this.base.base.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(is_prefix)
            | <BitField<TokenValue, 8, 7>>::encode::<{ BIT_FIELD_SHIFT_8 }>(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperation {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl CompareOperation {
    #[inline]
    pub unsafe fn op(this: *const Self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            (*this).base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Expression { (*this).left }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *mut Expression { (*this).right }

    #[inline]
    pub unsafe fn new(op: TokenValue, left: *mut Expression, right: *mut Expression, pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::CompareOperation), left, right };
        this.base.base.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Spread {
    pub base: Expression,
    pub expr_pos: i32,
    pub expression: *mut Expression,
}

impl Spread {
    #[inline]
    pub unsafe fn expression(this: *const Self) -> *mut Expression { (*this).expression }

    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32, expr_pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::Spread), expr_pos, expression }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChain {
    pub base: Expression,
    pub conditional_chain_entries: ZoneVector<ConditionalChainEntry>,
    pub else_expression: *mut Expression,
}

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
    pub condition: *mut Expression,
    pub then_expression: *mut Expression,
    pub condition_position: i32,
}

impl ConditionalChainEntry {
    #[inline]
    pub unsafe fn new(cond: *mut Expression, then: *mut Expression, pos: i32) -> Self {
        Self { condition: cond, then_expression: then, condition_position: pos }
    }
}

impl ConditionalChain {
    #[inline]
    pub unsafe fn condition_at(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector::<ConditionalChainEntry>::index(&raw const (*this).conditional_chain_entries, index)).condition
    }

    #[inline]
    pub unsafe fn then_expression_at(this: *const Self, index: usize) -> *mut Expression {
        (*ZoneVector::<ConditionalChainEntry>::index(&raw const (*this).conditional_chain_entries, index))
            .then_expression
    }

    #[inline]
    pub unsafe fn conditional_chain_length(this: *const Self) -> usize {
        ZoneVector::<ConditionalChainEntry>::size(&raw const (*this).conditional_chain_entries)
    }

    #[inline]
    pub unsafe fn else_expression(this: *const Self) -> *mut Expression { (*this).else_expression }

    #[inline]
    pub unsafe fn set_else_expression(this: *mut Self, s: *mut Expression) { (*this).else_expression = s; }

    #[inline]
    pub unsafe fn add_chain_entry(this: *mut Self, mut cond: *mut Expression, mut then: *mut Expression, mut pos: i32) {
        ZoneVector::<ConditionalChainEntry>::emplace_back_conditional_chain_entry(
            &raw mut (*this).conditional_chain_entries,
            &raw mut cond,
            &raw mut then,
            &raw mut pos,
        );
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial_size: usize, pos: i32) -> Self {
        let mut this = Self {
            base: Expression::new(pos, AstNodeNodeType::ConditionalChain),
            conditional_chain_entries: ZoneVector::<ConditionalChainEntry>::new(zone),
            else_expression: std::ptr::null_mut::<Expression>(),
        };
        ZoneVector::<ConditionalChainEntry>::reserve(&raw mut this.conditional_chain_entries, initial_size);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Conditional {
    pub base: Expression,
    pub condition: *mut Expression,
    pub then_expression: *mut Expression,
    pub else_expression: *mut Expression,
}

impl Conditional {
    #[inline]
    pub unsafe fn condition(this: *const Self) -> *mut Expression { (*this).condition }

    #[inline]
    pub unsafe fn then_expression(this: *const Self) -> *mut Expression { (*this).then_expression }

    #[inline]
    pub unsafe fn else_expression(this: *const Self) -> *mut Expression { (*this).else_expression }

    #[inline]
    pub unsafe fn new(
        condition: *mut Expression,
        then_expression: *mut Expression,
        else_expression: *mut Expression,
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
    pub target: *mut Expression,
    pub value: *mut Expression,
}

impl Assignment {
    #[inline]
    pub unsafe fn op(this: *const Self) -> TokenValue {
        <BitField<TokenValue, 7, 7>>::decode::<{ <BitField<TokenValue, 7, 7>>::MASK_TOKEN_VALUE }, { BIT_FIELD_SHIFT_7 }>(
            (*this).base.base.bit_field,
        )
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> *mut Expression { (*this).target }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut Expression { (*this).value }

    /// The assignment was generated as part of block-scoped sloppy-mode
    /// function hoisting, see
    /// https://tc39.es/ecma262/#sec-block-level-function-declarations-web-legacy-compatibility-semantics
    #[inline]
    pub unsafe fn lookup_hoisting_mode(this: *const Self) -> LookupHoistingMode {
        LookupHoistingMode::from_raw(<BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(
            (*this).base.base.bit_field,
        ) as i32)
    }

    #[inline]
    pub unsafe fn set_lookup_hoisting_mode(this: *mut Self, mode: LookupHoistingMode) {
        (*this).base.base.bit_field =
            <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_14 }, 0>(
                (*this).base.base.bit_field,
                !matches!(mode, LookupHoistingMode::Normal),
            );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompoundAssignment {
    pub base: Assignment,
    pub binary_operation: *mut BinaryOperation,
}

impl CompoundAssignment {
    #[inline]
    pub unsafe fn binary_operation(this: *const Self) -> *mut BinaryOperation { (*this).binary_operation }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        op: TokenValue,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
        binary_operation: *mut BinaryOperation,
    ) {
        Assignment::construct(this as *mut Assignment, AstNodeNodeType::CompoundAssignment, op, target, value, pos);
        (*this).binary_operation = binary_operation;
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
    pub expression: *mut Expression,
}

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
    pub unsafe fn expression(self) -> *mut Expression { self.expression }

    #[inline]
    pub unsafe fn on_abrupt_resume(self) -> OnAbruptResume {
        <BitField<OnAbruptResume, 7, 1>>::decode(self.base.base.bit_field)
    }

    #[inline]
    pub unsafe fn new(
        node_type: AstNodeNodeType,
        expression: *mut Expression,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> Self {
        let mut this = Self { base: Expression::new(pos, node_type), expression };
        this.base.base.bit_field |= <BitField<OnAbruptResume, 7, 1>>::encode(on_abrupt_resume);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Yield {
    pub base: Suspend,
}

impl Yield {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32, on_abrupt_resume: OnAbruptResume) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::Yield, expression, pos, on_abrupt_resume) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldStar {
    pub base: Suspend,
}

impl YieldStar {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::YieldStar, expression, pos, OnAbruptResume::NoControl) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Await {
    pub base: Suspend,
}

impl Await {
    #[inline]
    pub unsafe fn new(expression: *mut Expression, pos: i32) -> Self {
        Self { base: Suspend::new(AstNodeNodeType::Await, expression, pos, OnAbruptResume::OnExceptionThrow) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Throw {
    pub base: Expression,
    pub exception: *mut Expression,
}

impl Throw {
    #[inline]
    pub unsafe fn exception(self) -> *mut Expression { self.exception }

    #[inline]
    pub unsafe fn new(exception: *mut Expression, pos: i32) -> Self {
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
    pub raw_name: *const AstConsString,
    pub scope: *mut DeclarationScope,
    pub body: ZoneList<*mut Statement>,
    pub raw_inferred_name: *mut AstConsString,
    pub shared_function_info: Handle<SharedFunctionInfo>,
    pub produced_preparse_data: *mut ProducedPreparseData,
}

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
    pub unsafe fn get_name<IsolateT: Copy, T: Copy>(this: *const Self, isolate: *mut IsolateT) -> MaybeHandle<String>
    where
        FactoryBase<T>:
            EmptyString + ReadOnlyRoots + NewRawStringWithMap<SeqOneByteString> + NewRawStringWithMap<SeqTwoByteString>,
        IsolateT: Factory<T>,
        T: AllocationTypeForInPlaceInternalizableString,
    {
        if !(*this).raw_name.is_null() {
            MaybeHandle::<String>::from_handle::<String>(AstConsString::allocate_flat::<IsolateT, T>(
                (*this).raw_name,
                isolate,
            ))
        } else {
            MaybeHandle::<String>::new()
        }
    }

    #[inline]
    pub unsafe fn set_raw_name(this: *mut Self, name: *const AstConsString) { (*this).raw_name = name; }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope { (*this).scope }

    #[inline]
    pub unsafe fn body(this: *mut Self) -> *mut ZoneList<*mut Statement> { &raw mut (*this).body }

    #[inline]
    pub unsafe fn set_function_token_position(this: *mut Self, pos: i32) { (*this).function_token_position = pos; }

    #[inline]
    pub unsafe fn function_token_position(this: *const Self) -> i32 { (*this).function_token_position }

    #[inline]
    pub unsafe fn is_anonymous_expression(this: *const Self) -> bool {
        matches!(Self::syntax_kind(this), FunctionSyntaxKind::AnonymousExpression)
    }

    #[inline]
    pub unsafe fn is_toplevel(this: *const Self) -> bool {
        Self::function_literal_id(this) == FUNCTION_LITERAL_ID_TOP_LEVEL
    }

    #[inline]
    pub unsafe fn add_expected_properties(this: *mut Self, number_properties: i32) {
        (*this).expected_property_count = (*this).expected_property_count.wrapping_add(number_properties);
    }

    #[inline]
    pub unsafe fn expected_property_count(this: *mut Self) -> i32 { (*this).expected_property_count }

    #[inline]
    pub unsafe fn parameter_count(this: *mut Self) -> i32 { (*this).parameter_count }

    #[inline]
    pub unsafe fn function_length(this: *mut Self) -> i32 { (*this).function_length }

    #[inline]
    pub unsafe fn can_suspend(this: *mut Self) -> bool {
        if Self::suspend_count(this) > 0 {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn get_inferred_name(this: *const Self, isolate: *mut LocalIsolate) -> Handle<String> {
        AstConsString::get_string::<LocalIsolate, LocalFactory>((*this).raw_inferred_name, isolate)
    }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Handle<SharedFunctionInfo> { (*this).shared_function_info }

    #[inline]
    pub unsafe fn has_duplicate_parameters(this: *const Self) -> bool {
        // Not valid for lazy functions.
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn should_parallel_compile(this: *const Self) -> bool {
        <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_should_parallel_compile(this: *mut Self) {
        (*this).base.base.bit_field = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_14 },
            0,
        >((*this).base.base.bit_field, true);
    }

    #[inline]
    pub unsafe fn syntax_kind(this: *const Self) -> FunctionSyntaxKind {
        <BitField<FunctionSyntaxKind, 7, 3>>::decode((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_anonymous_function_definition(this: *const Self) -> bool { Self::is_anonymous_expression(this) }

    #[inline]
    pub unsafe fn suspend_count(this: *mut Self) -> i32 { (*this).suspend_count }

    #[inline]
    pub unsafe fn set_suspend_count(this: *mut Self, suspend_count: i32) { (*this).suspend_count = suspend_count; }

    #[inline]
    pub unsafe fn return_position(this: *mut Self) -> i32 {
        Self::start_position(this).max(Self::end_position(this).wrapping_sub(
            if <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>((*this).base.base.bit_field) {
                1
            } else {
                0
            },
        ))
    }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id }

    #[inline]
    pub unsafe fn set_function_literal_id(this: *mut Self, function_literal_id: i32) {
        (*this).function_literal_id = function_literal_id;
    }

    #[inline]
    pub unsafe fn set_requires_instance_members_initializer(this: *mut Self, value: bool) {
        (*this).base.base.bit_field = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
            0,
        >((*this).base.base.bit_field, value);
    }

    #[inline]
    pub unsafe fn requires_instance_members_initializer(this: *const Self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn set_has_static_private_methods_or_accessors(this: *mut Self, value: bool) {
        (*this).base.base.bit_field = <BitField<bool, 12, 1>>::update::<
            { <BitField<bool, 12, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_12 },
            0,
        >((*this).base.base.bit_field, value);
    }

    #[inline]
    pub unsafe fn has_static_private_methods_or_accessors(this: *const Self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn produced_preparse_data(this: *const Self) -> *mut ProducedPreparseData {
        (*this).produced_preparse_data
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        name: *const AstConsString,
        ast_value_factory: *mut AstValueFactory,
        scope: *mut DeclarationScope,
        body: *const ScopedList<*mut Statement>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        function_syntax_kind: FunctionSyntaxKind,
        has_duplicate_parameters: ParameterFlag,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) {
        *(this as *mut Expression) = Expression::new(position, AstNodeNodeType::FunctionLiteral);
        (*this).expected_property_count = expected_property_count;
        (*this).parameter_count = parameter_count;
        (*this).function_length = function_length;
        (*this).function_token_position = NO_SOURCE_POSITION;
        (*this).suspend_count = 0;
        (*this).function_literal_id = function_literal_id;
        (*this).raw_name = name;
        (*this).scope = scope;
        (*this).body =
            ZoneList::<*mut Statement>::with_other_vector(<ScopedList<*mut Statement>>::to_const_vector(body), zone);
        (*this).raw_inferred_name = AstValueFactory::empty_cons_string(ast_value_factory);
        (*this).shared_function_info = Handle::<SharedFunctionInfo>::new();
        (*this).produced_preparse_data = produced_preparse_data;
        (*this).base.base.bit_field |= <BitField<FunctionSyntaxKind, 7, 3>>::encode(function_syntax_kind)
            | <BitField<bool, 10, 1>>::encode::<{ BIT_FIELD_SHIFT_10 }>(matches!(
                has_duplicate_parameters,
                ParameterFlag::HasDuplicateParameters
            ))
            | <BitField<bool, 11, 1>>::encode::<{ BIT_FIELD_SHIFT_11 }>(false)
            | <BitField<bool, 13, 1>>::encode::<{ BIT_FIELD_SHIFT_13 }>(has_braces)
            | <BitField<bool, 14, 1>>::encode::<{ BIT_FIELD_SHIFT_14 }>(false);
        if matches!(eager_compile_hint, EagerCompileHint::ShouldEagerCompile) {
            Self::set_should_eager_compile(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorInfo {
    pub generated_getter: *mut FunctionLiteral,
    pub generated_setter: *mut FunctionLiteral,
    /// `accessor_storage_name_proxy` is used to store the internal name of the
    /// backing storage property associated with the generated getter/setters.
    pub accessor_storage_name_proxy: *mut VariableProxy,
    /// `property_private_name_proxy` only has a value if the accessor keyword
    /// was applied to a private field.
    pub property_private_name_proxy: *mut VariableProxy,
}

impl AutoAccessorInfo {
    #[inline]
    pub unsafe fn generated_getter(this: *const Self) -> *mut FunctionLiteral { (*this).generated_getter }

    #[inline]
    pub unsafe fn generated_setter(this: *const Self) -> *mut FunctionLiteral { (*this).generated_setter }

    #[inline]
    pub unsafe fn accessor_storage_name_proxy(this: *const Self) -> *mut VariableProxy {
        (*this).accessor_storage_name_proxy
    }

    #[inline]
    pub unsafe fn property_private_name_proxy(this: *const Self) -> *mut VariableProxy {
        (*this).property_private_name_proxy
    }

    #[inline]
    pub unsafe fn set_property_private_name_proxy(this: *mut Self, property_private_name_proxy: *mut VariableProxy) {
        (*this).property_private_name_proxy = property_private_name_proxy;
    }

    #[inline]
    pub unsafe fn new(
        generated_getter: *mut FunctionLiteral,
        generated_setter: *mut FunctionLiteral,
        accessor_storage_name_proxy: *mut VariableProxy,
    ) -> Self {
        Self {
            generated_getter,
            generated_setter,
            accessor_storage_name_proxy,
            property_private_name_proxy: std::ptr::null_mut::<VariableProxy>(),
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
    pub private_or_computed_name_proxy: *mut VariableProxy,
}

impl ClassLiteralProperty {
    #[inline(always)]
    pub unsafe fn auto_accessor_info_value(&self) -> *mut *mut AutoAccessorInfo {
        &raw const self.private_or_computed_name_proxy as *mut *mut AutoAccessorInfo
    }
}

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
    pub unsafe fn kind(this: *const Self) -> ClassLiteralPropertyKind { (*this).kind }

    #[inline]
    pub unsafe fn is_static(this: *const Self) -> bool { (*this).is_static }

    #[inline]
    pub unsafe fn is_private(this: *const Self) -> bool { (*this).is_private }

    #[inline]
    pub unsafe fn is_auto_accessor(this: *const Self) -> bool {
        matches!(Self::kind(this), ClassLiteralPropertyKind::AUTO_ACCESSOR)
    }

    #[inline]
    pub unsafe fn set_computed_name_proxy(this: *mut Self, proxy: *mut VariableProxy) {
        (*this).private_or_computed_name_proxy = proxy;
    }

    #[inline]
    pub unsafe fn computed_name_var(this: *const Self) -> *mut Variable {
        VariableProxy::var((*this).private_or_computed_name_proxy)
    }

    #[inline]
    pub unsafe fn set_private_name_proxy(this: *mut Self, proxy: *mut VariableProxy) {
        if Self::is_auto_accessor(this) {
            AutoAccessorInfo::set_property_private_name_proxy(Self::auto_accessor_info(this), proxy);
            return;
        }
        (*this).private_or_computed_name_proxy = proxy;
    }

    #[inline]
    pub unsafe fn private_name_var(this: *const Self) -> *mut Variable {
        VariableProxy::var((*this).private_or_computed_name_proxy)
    }

    #[inline]
    pub unsafe fn auto_accessor_info(this: *mut Self) -> *mut AutoAccessorInfo { *(*this).auto_accessor_info_value() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteralStaticElement {
    pub kind: ClassLiteralStaticElementKind,
    pub property: *mut ClassLiteralProperty,
}

impl ClassLiteralStaticElement {
    #[inline(always)]
    pub unsafe fn static_block_value(&self) -> *mut *mut Block { &raw const self.property as *mut *mut Block }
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
    pub unsafe fn property(self) -> *mut ClassLiteralProperty { self.property }

    #[inline]
    pub unsafe fn static_block(mut self) -> *mut Block { *self.static_block_value() }

    #[inline]
    pub unsafe fn new(property: *mut ClassLiteralProperty) -> Self {
        Self { kind: ClassLiteralStaticElementKind::PROPERTY, property }
    }

    #[inline]
    pub unsafe fn from_block(static_block: *mut Block) -> Self {
        let mut this = Self {
            kind: ClassLiteralStaticElementKind::STATIC_BLOCK,
            property: std::ptr::null_mut::<ClassLiteralProperty>(),
        };
        *this.static_block_value() = static_block;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassMembersStatement {
    pub base: Statement,
    pub fields: *mut ZoneList<*mut ClassLiteralProperty>,
}

impl InitializeClassMembersStatement {
    #[inline]
    pub unsafe fn fields(self) -> *mut ZoneList<*mut ClassLiteralProperty> { self.fields }

    #[inline]
    pub unsafe fn new(fields: *mut ZoneList<*mut ClassLiteralProperty>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::InitializeClassMembersStatement), fields }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeClassStaticElementsStatement {
    pub base: Statement,
    pub elements: *mut ZoneList<*mut ClassLiteralStaticElement>,
}

impl InitializeClassStaticElementsStatement {
    #[inline]
    pub unsafe fn elements(self) -> *mut ZoneList<*mut ClassLiteralStaticElement> { self.elements }

    #[inline]
    pub unsafe fn new(elements: *mut ZoneList<*mut ClassLiteralStaticElement>, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::InitializeClassStaticElementsStatement), elements }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorGetterBody {
    pub base: Statement,
    pub name_proxy: *mut VariableProxy,
}

impl AutoAccessorGetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> *mut VariableProxy { self.name_proxy }

    #[inline]
    pub unsafe fn new(name_proxy: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::AutoAccessorGetterBody), name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoAccessorSetterBody {
    pub base: Statement,
    pub name_proxy: *mut VariableProxy,
}

impl AutoAccessorSetterBody {
    #[inline]
    pub unsafe fn name_proxy(self) -> *mut VariableProxy { self.name_proxy }

    #[inline]
    pub unsafe fn new(name_proxy: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Statement::new(pos, AstNodeNodeType::AutoAccessorSetterBody), name_proxy }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassLiteral {
    pub base: Expression,
    pub end_position: i32,
    pub scope: *mut ClassScope,
    pub extends: *mut Expression,
    pub constructor: *mut FunctionLiteral,
    pub public_members: *mut ZoneList<*mut ClassLiteralProperty>,
    pub private_members: *mut ZoneList<*mut ClassLiteralProperty>,
    pub static_initializer: *mut FunctionLiteral,
    pub instance_members_initializer_function: *mut FunctionLiteral,
    pub home_object: *mut Variable,
    pub static_home_object: *mut Variable,
}

impl ClassLiteral {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut ClassScope { (*this).scope }

    #[inline]
    pub unsafe fn extends(this: *const Self) -> *mut Expression { (*this).extends }

    #[inline]
    pub unsafe fn constructor(this: *const Self) -> *mut FunctionLiteral { (*this).constructor }

    #[inline]
    pub unsafe fn public_members(this: *const Self) -> *mut ZoneList<*mut ClassLiteralProperty> {
        (*this).public_members
    }

    #[inline]
    pub unsafe fn private_members(this: *const Self) -> *mut ZoneList<*mut ClassLiteralProperty> {
        (*this).private_members
    }

    #[inline]
    pub unsafe fn start_position(this: *const Self) -> i32 { (*this).base.base.position() }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*this).end_position }

    #[inline]
    pub unsafe fn is_anonymous_expression(this: *const Self) -> bool {
        <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).base.base.bit_field)
    }

    #[inline]
    pub unsafe fn is_anonymous_function_definition(this: *const Self) -> bool { Self::is_anonymous_expression(this) }

    #[inline]
    pub unsafe fn static_initializer(this: *const Self) -> *mut FunctionLiteral { (*this).static_initializer }

    #[inline]
    pub unsafe fn instance_members_initializer_function(this: *const Self) -> *mut FunctionLiteral {
        (*this).instance_members_initializer_function
    }

    #[inline]
    pub unsafe fn home_object(this: *const Self) -> *mut Variable { (*this).home_object }

    #[inline]
    pub unsafe fn static_home_object(this: *const Self) -> *mut Variable { (*this).static_home_object }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        scope: *mut ClassScope,
        extends: *mut Expression,
        constructor: *mut FunctionLiteral,
        public_members: *mut ZoneList<*mut ClassLiteralProperty>,
        private_members: *mut ZoneList<*mut ClassLiteralProperty>,
        static_initializer: *mut FunctionLiteral,
        instance_members_initializer_function: *mut FunctionLiteral,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: *mut Variable,
        static_home_object: *mut Variable,
    ) {
        *(this as *mut Expression) = Expression::new(start_position, AstNodeNodeType::ClassLiteral);
        (*this).end_position = end_position;
        (*this).scope = scope;
        (*this).extends = extends;
        (*this).constructor = constructor;
        (*this).public_members = public_members;
        (*this).private_members = private_members;
        (*this).static_initializer = static_initializer;
        (*this).instance_members_initializer_function = instance_members_initializer_function;
        (*this).home_object = home_object;
        (*this).static_home_object = static_home_object;
        (*this).base.base.bit_field |=
            <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(has_static_computed_names)
                | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(is_anonymous);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunctionLiteral {
    pub base: Expression,
    pub name: *const AstRawString,
    pub extension: *mut Extension,
}

impl NativeFunctionLiteral {
    #[inline]
    pub unsafe fn name(this: *const Self) -> handles::DirectHandle<InternalizedString> {
        handles::DirectHandle::<InternalizedString>::from_handle(AstRawString::string((*this).name))
    }

    #[inline]
    pub unsafe fn extension(this: *const Self) -> *mut Extension { (*this).extension }

    #[inline]
    pub unsafe fn new(name: *const AstRawString, extension: *mut Extension, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::NativeFunctionLiteral), name, extension }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperPropertyReference {
    pub base: Expression,
    pub home_object: *mut VariableProxy,
}

impl SuperPropertyReference {
    #[inline]
    pub unsafe fn home_object(self) -> *mut VariableProxy { self.home_object }

    #[inline]
    pub unsafe fn new(home_object: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::SuperPropertyReference), home_object }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuperCallReference {
    pub base: Expression,
    pub new_target_var: *mut VariableProxy,
    pub this_function_var: *mut VariableProxy,
}

impl SuperCallReference {
    #[inline]
    pub unsafe fn new_target_var(this: *const Self) -> *mut VariableProxy { (*this).new_target_var }

    #[inline]
    pub unsafe fn this_function_var(this: *const Self) -> *mut VariableProxy { (*this).this_function_var }

    /// We take in ThisExpression* only as a proof that it was accessed.
    #[inline]
    pub unsafe fn new(new_target_var: *mut VariableProxy, this_function_var: *mut VariableProxy, pos: i32) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::SuperCallReference), new_target_var, this_function_var }
    }
}

/// This AST Node is used to represent a dynamic import call --
/// import(argument).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportCallExpression {
    pub base: Expression,
    pub specifier: *mut Expression,
    pub phase: ModuleImportPhase,
    pub import_options: *mut Expression,
}

impl ImportCallExpression {
    #[inline]
    pub unsafe fn specifier(this: *const Self) -> *mut Expression { (*this).specifier }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> ModuleImportPhase { (*this).phase }

    #[inline]
    pub unsafe fn import_options(this: *const Self) -> *mut Expression { (*this).import_options }

    #[inline]
    pub unsafe fn new(specifier: *mut Expression, phase: ModuleImportPhase, pos: i32) -> Self {
        Self {
            base: Expression::new(pos, AstNodeNodeType::ImportCallExpression),
            specifier,
            phase,
            import_options: std::ptr::null_mut::<Expression>(),
        }
    }

    #[inline]
    pub unsafe fn with_import_options(
        specifier: *mut Expression,
        phase: ModuleImportPhase,
        import_options: *mut Expression,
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

impl EmptyParentheses {
    #[inline]
    pub unsafe fn new(pos: i32) -> Self {
        let mut this = Self { base: Expression::new(pos, AstNodeNodeType::EmptyParentheses) };
        Expression::mark_parenthesized(&raw mut this as *mut Expression);
        this
    }
}

/// Represents the spec operation `GetTemplateObject(templateLiteral)`
/// (defined at https://tc39.es/ecma262/#sec-gettemplateobject).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObject {
    pub base: Expression,
    pub cooked_strings: *const ZoneList<*const AstRawString>,
    pub raw_strings: *const ZoneList<*const AstRawString>,
}

impl GetTemplateObject {
    #[inline]
    pub unsafe fn cooked_strings(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).cooked_strings }

    #[inline]
    pub unsafe fn raw_strings(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).raw_strings }

    #[inline]
    pub unsafe fn new(
        cooked_strings: *const ZoneList<*const AstRawString>,
        raw_strings: *const ZoneList<*const AstRawString>,
        pos: i32,
    ) -> Self {
        Self { base: Expression::new(pos, AstNodeNodeType::GetTemplateObject), cooked_strings, raw_strings }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    pub string_parts: *const ZoneList<*const AstRawString>,
    pub substitutions: *const ZoneList<*mut Expression>,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn string_parts(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).string_parts }

    #[inline]
    pub unsafe fn substitutions(this: *const Self) -> *const ZoneList<*mut Expression> { (*this).substitutions }

    #[inline]
    pub unsafe fn new(
        parts: *const ZoneList<*const AstRawString>,
        substitutions: *const ZoneList<*mut Expression>,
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
    pub _of: std::marker::PhantomData<Subclass>,
}

impl<Subclass: Copy> AstVisitor<Subclass> {
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Subclass { this as *mut Subclass }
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
    pub zone: *mut Zone,
    pub ast_value_factory: *mut AstValueFactory,
    pub empty_statement: *mut EmptyStatement,
    pub this_expression: *mut ThisExpression,
    pub failure_expression: *mut FailureExpression,
}

impl AstNodeFactory {
    #[inline]
    pub unsafe fn new(ast_value_factory: *mut AstValueFactory, zone: *mut Zone) -> Self {
        Self {
            zone,
            ast_value_factory,
            empty_statement: Zone::make::<EmptyStatement>(zone, EmptyStatement::new()),
            this_expression: Zone::make::<ThisExpression>(zone, ThisExpression::new(NO_SOURCE_POSITION)),
            failure_expression: Zone::make::<FailureExpression>(zone, FailureExpression::new()),
        }
    }

    #[inline]
    pub unsafe fn ast_node_factory(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory }

    #[inline]
    pub unsafe fn new_variable_declaration(this: *mut Self, pos: i32) -> *mut VariableDeclaration {
        Zone::make::<VariableDeclaration>((*this).zone, VariableDeclaration::new(pos, false))
    }

    #[inline]
    pub unsafe fn new_nested_variable_declaration(
        this: *mut Self,
        scope: *mut Scope,
        pos: i32,
    ) -> *mut NestedVariableDeclaration {
        Zone::make::<NestedVariableDeclaration>((*this).zone, NestedVariableDeclaration::new(scope, pos))
    }

    #[inline]
    pub unsafe fn new_function_declaration(
        this: *mut Self,
        fun: *mut FunctionLiteral,
        pos: i32,
    ) -> *mut FunctionDeclaration {
        Zone::make::<FunctionDeclaration>((*this).zone, FunctionDeclaration::new(fun, pos))
    }

    #[inline]
    pub unsafe fn new_block(this: *mut Self, capacity: i32, ignore_completion_value: bool) -> *mut Block {
        Zone::make::<Block>(
            (*this).zone,
            Block::with_zone((*this).zone, capacity, ignore_completion_value, false, false),
        )
    }

    #[inline]
    pub unsafe fn new_block_bool(this: *mut Self, ignore_completion_value: bool, is_breakable: bool) -> *mut Block {
        Zone::make::<Block>((*this).zone, Block::new(ignore_completion_value, is_breakable, false))
    }

    #[inline]
    pub unsafe fn new_block_bool_statement(
        this: *mut Self,
        ignore_completion_value: bool,
        statements: *const ScopedList<*mut Statement>,
    ) -> *mut Block {
        let result = Self::new_block_bool(this, ignore_completion_value, false);
        Block::initialize_statements(result, statements, (*this).zone);
        result
    }

    #[inline]
    pub unsafe fn new_parameter_initialization_block(
        this: *mut Self,
        statements: *const ScopedList<*mut Statement>,
    ) -> *mut Block {
        let result = Zone::make::<Block>(
            (*this).zone,
            Block::new(
                /* ignore_completion_value */ true, /* is_breakable */ false,
                /* is_initialization_block_for_parameters */ true,
            ),
        );
        Block::initialize_statements(result, statements, (*this).zone);
        result
    }

    #[inline]
    pub unsafe fn new_do_while_statement(this: *mut Self, pos: i32) -> *mut DoWhileStatement {
        Zone::make::<DoWhileStatement>((*this).zone, DoWhileStatement::new(pos))
    }

    #[inline]
    pub unsafe fn new_while_statement(this: *mut Self, pos: i32) -> *mut WhileStatement {
        Zone::make::<WhileStatement>((*this).zone, WhileStatement::new(pos))
    }

    #[inline]
    pub unsafe fn new_for_statement(this: *mut Self, pos: i32) -> *mut ForStatement {
        Zone::make::<ForStatement>((*this).zone, ForStatement::new(pos))
    }

    #[inline]
    pub unsafe fn new_switch_statement(this: *mut Self, tag: *mut Expression, pos: i32) -> *mut SwitchStatement {
        Zone::make::<SwitchStatement>((*this).zone, SwitchStatement::new((*this).zone, tag, pos))
    }

    #[inline]
    pub unsafe fn new_for_each_statement(this: *mut Self, visit_mode: VisitMode, pos: i32) -> *mut ForEachStatement {
        match visit_mode {
            VisitMode::ENUMERATE => {
                Zone::make::<ForInStatement>((*this).zone, ForInStatement::new(pos)) as *mut ForEachStatement
            }
            VisitMode::ITERATE => {
                Zone::make::<ForOfStatement>((*this).zone, ForOfStatement::new(pos, IteratorType::Normal))
                    as *mut ForEachStatement
            }
        }
    }

    #[inline]
    pub unsafe fn new_for_of_statement(this: *mut Self, pos: i32, type_: IteratorType) -> *mut ForOfStatement {
        Zone::make::<ForOfStatement>((*this).zone, ForOfStatement::new(pos, type_))
    }

    #[inline]
    pub unsafe fn new_expression_statement(
        this: *mut Self,
        expression: *mut Expression,
        pos: i32,
    ) -> *mut ExpressionStatement {
        Zone::make::<ExpressionStatement>((*this).zone, ExpressionStatement::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_continue_statement(
        this: *mut Self,
        target: *mut IterationStatement,
        pos: i32,
    ) -> *mut ContinueStatement {
        Zone::make::<ContinueStatement>((*this).zone, ContinueStatement::new(target, pos))
    }

    #[inline]
    pub unsafe fn new_break_statement(
        this: *mut Self,
        target: *mut BreakableStatement,
        pos: i32,
    ) -> *mut BreakStatement {
        Zone::make::<BreakStatement>((*this).zone, BreakStatement::new(target, pos))
    }

    #[inline]
    pub unsafe fn new_return_statement(
        this: *mut Self,
        expression: *mut Expression,
        pos: i32,
        end_position: i32,
    ) -> *mut ReturnStatement {
        Zone::make::<ReturnStatement>(
            (*this).zone,
            ReturnStatement::new(expression, ReturnStatementType::Normal, pos, end_position),
        )
    }

    #[inline]
    pub unsafe fn new_async_return_statement(
        this: *mut Self,
        expression: *mut Expression,
        pos: i32,
        end_position: i32,
    ) -> *mut ReturnStatement {
        Zone::make::<ReturnStatement>(
            (*this).zone,
            ReturnStatement::new(expression, ReturnStatementType::AsyncReturn, pos, end_position),
        )
    }

    #[inline]
    pub unsafe fn new_with_statement(
        this: *mut Self,
        scope: *mut Scope,
        expression: *mut Expression,
        statement: *mut Statement,
        pos: i32,
    ) -> *mut WithStatement {
        Zone::make::<WithStatement>((*this).zone, WithStatement::new(scope, expression, statement, pos))
    }

    #[inline]
    pub unsafe fn new_if_statement(
        this: *mut Self,
        condition: *mut Expression,
        then_statement: *mut Statement,
        else_statement: *mut Statement,
        pos: i32,
    ) -> *mut IfStatement {
        Zone::make::<IfStatement>((*this).zone, IfStatement::new(condition, then_statement, else_statement, pos))
    }

    #[inline]
    pub unsafe fn new_try_catch_statement(
        this: *mut Self,
        try_block: *mut Block,
        scope: *mut Scope,
        catch_block: *mut Block,
        pos: i32,
    ) -> *mut TryCatchStatement {
        Zone::make::<TryCatchStatement>(
            (*this).zone,
            TryCatchStatement::new(try_block, scope, catch_block, CatchPrediction::CAUGHT, pos),
        )
    }

    #[inline]
    pub unsafe fn new_try_finally_statement(
        this: *mut Self,
        try_block: *mut Block,
        finally_block: *mut Block,
        pos: i32,
    ) -> *mut TryFinallyStatement {
        Zone::make::<TryFinallyStatement>((*this).zone, TryFinallyStatement::new(try_block, finally_block, pos))
    }

    #[inline]
    pub unsafe fn new_debugger_statement(this: *mut Self, pos: i32) -> *mut DebuggerStatement {
        Zone::make::<DebuggerStatement>((*this).zone, DebuggerStatement::new(pos))
    }

    #[inline]
    pub unsafe fn empty_statement(this: *mut Self) -> *mut EmptyStatement { (*this).empty_statement }

    #[inline]
    pub unsafe fn this_expression(this: *mut Self) -> *mut ThisExpression {
        // Clear any previously set "parenthesized" flag on this_expression so this
        // particular token does not inherit the it. The flag is used to check
        // during arrow function head parsing whether we came from parenthesized
        // exprssion parsing, since additional arrow function verification was done
        // there. It does not matter whether a flag is unset after arrow head
        // verification, so clearing at this point is fine.
        Expression::clear_parenthesized((*this).this_expression as *mut Expression);
        (*this).this_expression
    }

    #[inline]
    pub unsafe fn new_this_expression(this: *mut Self, pos: i32) -> *mut ThisExpression {
        Zone::make::<ThisExpression>((*this).zone, ThisExpression::new(pos))
    }

    #[inline]
    pub unsafe fn failure_expression(this: *mut Self) -> *mut FailureExpression { (*this).failure_expression }

    #[inline]
    pub unsafe fn new_sloppy_block_function_statement(
        this: *mut Self,
        pos: i32,
        var: *mut Variable,
        init: TokenValue,
    ) -> *mut SloppyBlockFunctionStatement {
        Zone::make::<SloppyBlockFunctionStatement>(
            (*this).zone,
            SloppyBlockFunctionStatement::new(pos, var, init, Self::empty_statement(this) as *mut Statement),
        )
    }

    #[inline]
    pub unsafe fn new_case_clause(
        this: *mut Self,
        label: *mut Expression,
        statements: *const ScopedList<*mut Statement>,
    ) -> *mut CaseClause {
        Zone::make_case_clause((*this).zone, (*this).zone, label, statements)
    }

    #[inline]
    pub unsafe fn new_string_literal(this: *mut Self, string: *const AstRawString, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_string(string, pos))
    }

    #[inline]
    pub unsafe fn new_cons_string_literal(this: *mut Self, string: *mut AstConsString, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_string_ast_cons_string(string, pos))
    }

    #[inline]
    pub unsafe fn new_smi_literal(this: *mut Self, number: i32, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::new(number, pos))
    }

    #[inline]
    pub unsafe fn new_bigint_literal(this: *mut Self, bigint: AstBigInt, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_bigint(bigint, pos))
    }

    #[inline]
    pub unsafe fn new_boolean_literal(this: *mut Self, b: bool, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_boolean(b, pos))
    }

    #[inline]
    pub unsafe fn new_null_literal(this: *mut Self, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_type(LiteralType::Null, pos))
    }

    #[inline]
    pub unsafe fn new_undefined_literal(this: *mut Self, pos: i32) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_type(LiteralType::Undefined, pos))
    }

    #[inline]
    pub unsafe fn new_the_hole_literal(this: *mut Self) -> *mut Literal {
        Zone::make::<Literal>((*this).zone, Literal::with_type(LiteralType::TheHole, NO_SOURCE_POSITION))
    }

    #[inline]
    pub unsafe fn new_object_literal(
        this: *mut Self,
        properties: *const ScopedList<*mut ObjectLiteralProperty>,
        boilerplate_properties: u32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) -> *mut ObjectLiteral {
        Zone::make_object_literal(
            (*this).zone,
            (*this).zone,
            properties,
            boilerplate_properties,
            pos,
            has_rest_property,
            home_object,
        )
    }

    #[inline]
    pub unsafe fn new_object_literal_property_object_literal_property_kind(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        Zone::make_object_literal_property_expression((*this).zone, key, value, kind, is_computed_name)
    }

    #[inline]
    pub unsafe fn new_object_literal_property(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        is_computed_name: bool,
    ) -> *mut ObjectLiteralProperty {
        Zone::make_object_literal_property_ast_value_factory(
            (*this).zone,
            (*this).ast_value_factory,
            key,
            value,
            is_computed_name,
        )
    }

    #[inline]
    pub unsafe fn new_regexp_literal(
        this: *mut Self,
        pattern: *const AstRawString,
        flags: i32,
        pos: i32,
    ) -> *mut RegExpLiteral {
        Zone::make::<RegExpLiteral>((*this).zone, RegExpLiteral::new(pattern, flags, pos))
    }

    #[inline]
    pub unsafe fn new_array_literal(
        this: *mut Self,
        values: *const ScopedList<*mut Expression>,
        first_spread_index: i32,
        pos: i32,
    ) -> *mut ArrayLiteral {
        Zone::make_array_literal((*this).zone, (*this).zone, values, first_spread_index, pos)
    }

    #[inline]
    pub unsafe fn new_variable_proxy(this: *mut Self, var: *mut Variable, start_position: i32) -> *mut VariableProxy {
        Zone::make_variable_proxy_variable((*this).zone, var, start_position)
    }

    #[inline]
    pub unsafe fn new_variable_proxy_ast_raw_string(
        this: *mut Self,
        name: *const AstRawString,
        variable_kind: VariableKind,
        start_position: i32,
    ) -> *mut VariableProxy {
        Zone::make::<VariableProxy>((*this).zone, VariableProxy::new(name, variable_kind, start_position))
    }

    /// Recreates the VariableProxy in this Zone.
    #[inline]
    pub unsafe fn copy_variable_proxy(this: *mut Self, proxy: *mut VariableProxy) -> *mut VariableProxy {
        Zone::make_variable_proxy_variable_proxy((*this).zone, proxy)
    }

    #[inline]
    pub unsafe fn copy_variable(this: *mut Self, variable: *mut Variable) -> *mut Variable {
        Zone::make_ptr::<*mut Variable, Variable>((*this).zone, variable)
    }

    #[inline]
    pub unsafe fn new_optional_chain(this: *mut Self, expression: *mut Expression) -> *mut OptionalChain {
        Zone::make::<OptionalChain>((*this).zone, OptionalChain::new(expression))
    }

    #[inline]
    pub unsafe fn new_property(
        this: *mut Self,
        obj: *mut Expression,
        key: *mut Expression,
        pos: i32,
        optional_chain: bool,
    ) -> *mut Property {
        Zone::make::<Property>((*this).zone, Property::new(obj, key, pos, optional_chain))
    }

    #[inline]
    pub unsafe fn new_call(
        this: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> *mut Call {
        Zone::make_call_bool(
            (*this).zone,
            (*this).zone,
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
        this: *mut Self,
        expression: *mut SuperCallReference,
        pos: i32,
    ) -> *mut SuperCallForwardArgs {
        Zone::make::<SuperCallForwardArgs>((*this).zone, SuperCallForwardArgs::new((*this).zone, expression, pos))
    }

    #[inline]
    pub unsafe fn new_tagged_template(
        this: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> *mut Call {
        Zone::make_call_tagged_template_tag(
            (*this).zone,
            (*this).zone,
            expression,
            arguments,
            pos,
            TaggedTemplateTag::True,
        )
    }

    #[inline]
    pub unsafe fn new_call_new(
        this: *mut Self,
        expression: *mut Expression,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
        has_spread: bool,
    ) -> *mut CallNew {
        Zone::make_call_new((*this).zone, (*this).zone, expression, arguments, pos, has_spread)
    }

    #[inline]
    pub unsafe fn new_call_runtime(
        this: *mut Self,
        id: FunctionId,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> *mut CallRuntime {
        let a = Runtime::function_for_id(id);
        Zone::make::<CallRuntime>((*this).zone, CallRuntime::new((*this).zone, a, arguments, pos))
    }

    #[inline]
    pub unsafe fn new_call_runtime_runtime_function(
        this: *mut Self,
        function: *const RuntimeFunction,
        arguments: *const ScopedList<*mut Expression>,
        pos: i32,
    ) -> *mut CallRuntime {
        Zone::make::<CallRuntime>((*this).zone, CallRuntime::new((*this).zone, function, arguments, pos))
    }

    #[inline]
    pub unsafe fn new_unary_operation(
        this: *mut Self,
        op: TokenValue,
        expression: *mut Expression,
        pos: i32,
    ) -> *mut UnaryOperation {
        Zone::make::<UnaryOperation>((*this).zone, UnaryOperation::new(op, expression, pos))
    }

    #[inline]
    pub unsafe fn new_binary_operation(
        this: *mut Self,
        op: TokenValue,
        left: *mut Expression,
        right: *mut Expression,
        pos: i32,
    ) -> *mut BinaryOperation {
        Zone::make::<BinaryOperation>((*this).zone, BinaryOperation::new(op, left, right, pos))
    }

    #[inline]
    pub unsafe fn new_nary_operation(
        this: *mut Self,
        op: TokenValue,
        first: *mut Expression,
        initial_subsequent_size: usize,
    ) -> *mut NaryOperation {
        Zone::make::<NaryOperation>((*this).zone, NaryOperation::new((*this).zone, op, first, initial_subsequent_size))
    }

    #[inline]
    pub unsafe fn new_count_operation(
        this: *mut Self,
        op: TokenValue,
        is_prefix: bool,
        expr: *mut Expression,
        pos: i32,
    ) -> *mut CountOperation {
        Zone::make::<CountOperation>((*this).zone, CountOperation::new(op, is_prefix, expr, pos))
    }

    #[inline]
    pub unsafe fn new_compare_operation(
        this: *mut Self,
        op: TokenValue,
        left: *mut Expression,
        right: *mut Expression,
        pos: i32,
    ) -> *mut CompareOperation {
        Zone::make::<CompareOperation>((*this).zone, CompareOperation::new(op, left, right, pos))
    }

    #[inline]
    pub unsafe fn new_spread(this: *mut Self, expression: *mut Expression, pos: i32, expr_pos: i32) -> *mut Spread {
        Zone::make::<Spread>((*this).zone, Spread::new(expression, pos, expr_pos))
    }

    #[inline]
    pub unsafe fn new_conditional_chain(this: *mut Self, initial_size: usize, pos: i32) -> *mut ConditionalChain {
        Zone::make::<ConditionalChain>((*this).zone, ConditionalChain::new((*this).zone, initial_size, pos))
    }

    #[inline]
    pub unsafe fn new_conditional(
        this: *mut Self,
        condition: *mut Expression,
        then_expression: *mut Expression,
        else_expression: *mut Expression,
        position: i32,
    ) -> *mut Conditional {
        Zone::make::<Conditional>((*this).zone, Conditional::new(condition, then_expression, else_expression, position))
    }

    #[inline]
    pub unsafe fn new_assignment(
        this: *mut Self,
        op: TokenValue,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
    ) -> *mut Assignment {
        if matches!(op, TokenValue::Assign | TokenValue::Init) {
            Zone::make_assignment((*this).zone, AstNodeNodeType::Assignment, op, target, value, pos)
        } else {
            Zone::make_compound_assignment(
                (*this).zone,
                op,
                target,
                value,
                pos,
                Self::new_binary_operation(
                    this,
                    Token::binary_op_for_assignment(op),
                    target,
                    value,
                    pos.wrapping_add(1),
                ),
            ) as *mut Assignment
        }
    }

    #[inline]
    pub unsafe fn new_yield(
        this: *mut Self,
        mut expression: *mut Expression,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> *mut Suspend {
        if expression.is_null() {
            expression = Self::new_undefined_literal(this, pos) as *mut Expression;
        }
        Zone::make::<Yield>((*this).zone, Yield::new(expression, pos, on_abrupt_resume)) as *mut Suspend
    }

    #[inline]
    pub unsafe fn new_yield_star(this: *mut Self, expression: *mut Expression, pos: i32) -> *mut YieldStar {
        Zone::make::<YieldStar>((*this).zone, YieldStar::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_await(this: *mut Self, mut expression: *mut Expression, pos: i32) -> *mut Await {
        if expression.is_null() {
            expression = Self::new_undefined_literal(this, pos) as *mut Expression;
        }
        Zone::make::<Await>((*this).zone, Await::new(expression, pos))
    }

    #[inline]
    pub unsafe fn new_throw(this: *mut Self, exception: *mut Expression, pos: i32) -> *mut Throw {
        Zone::make::<Throw>((*this).zone, Throw::new(exception, pos))
    }

    #[inline]
    pub unsafe fn new_function_literal(
        this: *mut Self,
        name: *const AstRawString,
        scope: *mut DeclarationScope,
        body: *const ScopedList<*mut Statement>,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        has_duplicate_parameters: ParameterFlag,
        function_syntax_kind: FunctionSyntaxKind,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) -> *mut FunctionLiteral {
        let a = if !name.is_null() {
            AstValueFactory::new_cons_string_with_str((*this).ast_value_factory, name)
        } else {
            std::ptr::null_mut::<AstConsString>()
        };
        Zone::make_function_literal(
            (*this).zone,
            (*this).zone,
            a,
            (*this).ast_value_factory,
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
        this: *mut Self,
        scope: *mut DeclarationScope,
        body: *const ScopedList<*mut Statement>,
        expected_property_count: i32,
        parameter_count: i32,
    ) -> *mut FunctionLiteral {
        // has_braces
        Zone::make_function_literal(
            (*this).zone,
            (*this).zone,
            AstValueFactory::empty_cons_string((*this).ast_value_factory),
            (*this).ast_value_factory,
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
            std::ptr::null_mut::<ProducedPreparseData>(),
        )
    }

    #[inline]
    pub unsafe fn new_auto_accessor_info(
        this: *mut Self,
        generated_getter: *mut FunctionLiteral,
        generated_setter: *mut FunctionLiteral,
        accessor_storage_name_proxy: *mut VariableProxy,
    ) -> *mut AutoAccessorInfo {
        Zone::make::<AutoAccessorInfo>(
            (*this).zone,
            AutoAccessorInfo::new(generated_getter, generated_setter, accessor_storage_name_proxy),
        )
    }

    #[inline]
    pub unsafe fn new_class_literal_property(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        Zone::make_class_literal_property_class_literal_property_kind(
            (*this).zone,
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
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        auto_accessor_info: *mut AutoAccessorInfo,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> *mut ClassLiteralProperty {
        Zone::make_class_literal_property_auto_accessor_info(
            (*this).zone,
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
        this: *mut Self,
        property: *mut ClassLiteralProperty,
    ) -> *mut ClassLiteralStaticElement {
        Zone::make::<ClassLiteralStaticElement>((*this).zone, ClassLiteralStaticElement::new(property))
    }

    #[inline]
    pub unsafe fn new_class_literal_static_element_block(
        this: *mut Self,
        static_block: *mut Block,
    ) -> *mut ClassLiteralStaticElement {
        Zone::make::<ClassLiteralStaticElement>((*this).zone, ClassLiteralStaticElement::from_block(static_block))
    }

    #[inline]
    pub unsafe fn new_class_literal(
        this: *mut Self,
        scope: *mut ClassScope,
        extends: *mut Expression,
        constructor: *mut FunctionLiteral,
        public_members: *mut ZoneList<*mut ClassLiteralProperty>,
        private_members: *mut ZoneList<*mut ClassLiteralProperty>,
        static_initializer: *mut FunctionLiteral,
        instance_members_initializer_function: *mut FunctionLiteral,
        start_position: i32,
        end_position: i32,
        has_static_computed_names: bool,
        is_anonymous: bool,
        home_object: *mut Variable,
        static_home_object: *mut Variable,
    ) -> *mut ClassLiteral {
        Zone::make_class_literal(
            (*this).zone,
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
        this: *mut Self,
        name: *const AstRawString,
        extension: *mut Extension,
        pos: i32,
    ) -> *mut NativeFunctionLiteral {
        Zone::make::<NativeFunctionLiteral>((*this).zone, NativeFunctionLiteral::new(name, extension, pos))
    }

    #[inline]
    pub unsafe fn new_super_property_reference(
        this: *mut Self,
        home_object_var: *mut VariableProxy,
        pos: i32,
    ) -> *mut SuperPropertyReference {
        Zone::make::<SuperPropertyReference>((*this).zone, SuperPropertyReference::new(home_object_var, pos))
    }

    #[inline]
    pub unsafe fn new_super_call_reference(
        this: *mut Self,
        new_target_var: *mut VariableProxy,
        this_function_var: *mut VariableProxy,
        pos: i32,
    ) -> *mut SuperCallReference {
        Zone::make::<SuperCallReference>((*this).zone, SuperCallReference::new(new_target_var, this_function_var, pos))
    }

    #[inline]
    pub unsafe fn new_empty_parentheses(this: *mut Self, pos: i32) -> *mut EmptyParentheses {
        Zone::make::<EmptyParentheses>((*this).zone, EmptyParentheses::new(pos))
    }

    #[inline]
    pub unsafe fn new_get_template_object(
        this: *mut Self,
        cooked_strings: *const ZoneList<*const AstRawString>,
        raw_strings: *const ZoneList<*const AstRawString>,
        pos: i32,
    ) -> *mut GetTemplateObject {
        Zone::make::<GetTemplateObject>((*this).zone, GetTemplateObject::new(cooked_strings, raw_strings, pos))
    }

    #[inline]
    pub unsafe fn new_template_literal(
        this: *mut Self,
        string_parts: *const ZoneList<*const AstRawString>,
        substitutions: *const ZoneList<*mut Expression>,
        pos: i32,
    ) -> *mut TemplateLiteral {
        Zone::make::<TemplateLiteral>((*this).zone, TemplateLiteral::new(string_parts, substitutions, pos))
    }

    #[inline]
    pub unsafe fn new_import_call_expression(
        this: *mut Self,
        specifier: *mut Expression,
        phase: ModuleImportPhase,
        pos: i32,
    ) -> *mut ImportCallExpression {
        Zone::make::<ImportCallExpression>((*this).zone, ImportCallExpression::new(specifier, phase, pos))
    }

    #[inline]
    pub unsafe fn new_import_call_expression_expression(
        this: *mut Self,
        specifier: *mut Expression,
        phase: ModuleImportPhase,
        import_options: *mut Expression,
        pos: i32,
    ) -> *mut ImportCallExpression {
        Zone::make::<ImportCallExpression>(
            (*this).zone,
            ImportCallExpression::with_import_options(specifier, phase, import_options, pos),
        )
    }

    #[inline]
    pub unsafe fn new_initialize_class_members_statement(
        this: *mut Self,
        args: *mut ZoneList<*mut ClassLiteralProperty>,
        pos: i32,
    ) -> *mut InitializeClassMembersStatement {
        Zone::make::<InitializeClassMembersStatement>((*this).zone, InitializeClassMembersStatement::new(args, pos))
    }

    #[inline]
    pub unsafe fn new_initialize_class_static_elements_statement(
        this: *mut Self,
        args: *mut ZoneList<*mut ClassLiteralStaticElement>,
        pos: i32,
    ) -> *mut InitializeClassStaticElementsStatement {
        Zone::make::<InitializeClassStaticElementsStatement>(
            (*this).zone,
            InitializeClassStaticElementsStatement::new(args, pos),
        )
    }

    #[inline]
    pub unsafe fn new_auto_accessor_getter_body(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        pos: i32,
    ) -> *mut AutoAccessorGetterBody {
        Zone::make::<AutoAccessorGetterBody>((*this).zone, AutoAccessorGetterBody::new(name_proxy, pos))
    }

    #[inline]
    pub unsafe fn new_auto_accessor_setter_body(
        this: *mut Self,
        name_proxy: *mut VariableProxy,
        pos: i32,
    ) -> *mut AutoAccessorSetterBody {
        Zone::make::<AutoAccessorSetterBody>((*this).zone, AutoAccessorSetterBody::new(name_proxy, pos))
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

rt::forward!(AstNodeFactory as parser_base::AstNodeFactory: ast_node_factory(this: *mut Self) -> *mut Self = Self::ast_node_factory);

impl AstNode {
    #[inline(always)]
    pub unsafe fn as_array_literal(this: *const Self) -> *const ArrayLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ArrayLiteral) {
            this as *const ArrayLiteral
        } else {
            std::ptr::null::<ArrayLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_array_literal_mut(this: *mut Self) -> *mut ArrayLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ArrayLiteral) {
            this as *mut ArrayLiteral
        } else {
            std::ptr::null_mut::<ArrayLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_assignment(this: *mut Self) -> *mut Assignment {
        if matches!((*this).node_type(), AstNodeNodeType::Assignment) {
            this as *mut Assignment
        } else {
            std::ptr::null_mut::<Assignment>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_binary_operation(this: *mut Self) -> *mut BinaryOperation {
        if matches!((*this).node_type(), AstNodeNodeType::BinaryOperation) {
            this as *mut BinaryOperation
        } else {
            std::ptr::null_mut::<BinaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_block(this: *mut Self) -> *mut Block {
        if matches!((*this).node_type(), AstNodeNodeType::Block) {
            this as *mut Block
        } else {
            std::ptr::null_mut::<Block>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_call(this: *mut Self) -> *mut Call {
        if matches!((*this).node_type(), AstNodeNodeType::Call) {
            this as *mut Call
        } else {
            std::ptr::null_mut::<Call>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_class_literal(this: *const Self) -> *const ClassLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ClassLiteral) {
            this as *const ClassLiteral
        } else {
            std::ptr::null::<ClassLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_class_literal_mut(this: *mut Self) -> *mut ClassLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ClassLiteral) {
            this as *mut ClassLiteral
        } else {
            std::ptr::null_mut::<ClassLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_conditional(this: *mut Self) -> *mut Conditional {
        if matches!((*this).node_type(), AstNodeNodeType::Conditional) {
            this as *mut Conditional
        } else {
            std::ptr::null_mut::<Conditional>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_conditional_chain(this: *mut Self) -> *mut ConditionalChain {
        if matches!((*this).node_type(), AstNodeNodeType::ConditionalChain) {
            this as *mut ConditionalChain
        } else {
            std::ptr::null_mut::<ConditionalChain>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_expression_statement(this: *mut Self) -> *mut ExpressionStatement {
        if matches!((*this).node_type(), AstNodeNodeType::ExpressionStatement) {
            this as *mut ExpressionStatement
        } else {
            std::ptr::null_mut::<ExpressionStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_function_declaration(this: *mut Self) -> *mut FunctionDeclaration {
        if matches!((*this).node_type(), AstNodeNodeType::FunctionDeclaration) {
            this as *mut FunctionDeclaration
        } else {
            std::ptr::null_mut::<FunctionDeclaration>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_function_literal(this: *const Self) -> *const FunctionLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::FunctionLiteral) {
            this as *const FunctionLiteral
        } else {
            std::ptr::null::<FunctionLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_function_literal_mut(this: *mut Self) -> *mut FunctionLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::FunctionLiteral) {
            this as *mut FunctionLiteral
        } else {
            std::ptr::null_mut::<FunctionLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_if_statement(this: *mut Self) -> *mut IfStatement {
        if matches!((*this).node_type(), AstNodeNodeType::IfStatement) {
            this as *mut IfStatement
        } else {
            std::ptr::null_mut::<IfStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_literal(this: *const Self) -> *const Literal {
        if matches!((*this).node_type(), AstNodeNodeType::Literal) {
            this as *const Literal
        } else {
            std::ptr::null::<Literal>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_literal_mut(this: *mut Self) -> *mut Literal {
        if matches!((*this).node_type(), AstNodeNodeType::Literal) {
            this as *mut Literal
        } else {
            std::ptr::null_mut::<Literal>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_nary_operation(this: *mut Self) -> *mut NaryOperation {
        if matches!((*this).node_type(), AstNodeNodeType::NaryOperation) {
            this as *mut NaryOperation
        } else {
            std::ptr::null_mut::<NaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_object_literal(this: *const Self) -> *const ObjectLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ObjectLiteral) {
            this as *const ObjectLiteral
        } else {
            std::ptr::null::<ObjectLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_object_literal_mut(this: *mut Self) -> *mut ObjectLiteral {
        if matches!((*this).node_type(), AstNodeNodeType::ObjectLiteral) {
            this as *mut ObjectLiteral
        } else {
            std::ptr::null_mut::<ObjectLiteral>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_optional_chain(this: *mut Self) -> *mut OptionalChain {
        if matches!((*this).node_type(), AstNodeNodeType::OptionalChain) {
            this as *mut OptionalChain
        } else {
            std::ptr::null_mut::<OptionalChain>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_property(this: *mut Self) -> *mut Property {
        if matches!((*this).node_type(), AstNodeNodeType::Property) {
            this as *mut Property
        } else {
            std::ptr::null_mut::<Property>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_return_statement(this: *mut Self) -> *mut ReturnStatement {
        if matches!((*this).node_type(), AstNodeNodeType::ReturnStatement) {
            this as *mut ReturnStatement
        } else {
            std::ptr::null_mut::<ReturnStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_spread(this: *mut Self) -> *mut Spread {
        if matches!((*this).node_type(), AstNodeNodeType::Spread) {
            this as *mut Spread
        } else {
            std::ptr::null_mut::<Spread>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_super_call_reference(this: *mut Self) -> *mut SuperCallReference {
        if matches!((*this).node_type(), AstNodeNodeType::SuperCallReference) {
            this as *mut SuperCallReference
        } else {
            std::ptr::null_mut::<SuperCallReference>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_super_property_reference(this: *mut Self) -> *mut SuperPropertyReference {
        if matches!((*this).node_type(), AstNodeNodeType::SuperPropertyReference) {
            this as *mut SuperPropertyReference
        } else {
            std::ptr::null_mut::<SuperPropertyReference>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_switch_statement(this: *mut Self) -> *mut SwitchStatement {
        if matches!((*this).node_type(), AstNodeNodeType::SwitchStatement) {
            this as *mut SwitchStatement
        } else {
            std::ptr::null_mut::<SwitchStatement>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_throw(this: *mut Self) -> *mut Throw {
        if matches!((*this).node_type(), AstNodeNodeType::Throw) {
            this as *mut Throw
        } else {
            std::ptr::null_mut::<Throw>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_unary_operation(this: *mut Self) -> *mut UnaryOperation {
        if matches!((*this).node_type(), AstNodeNodeType::UnaryOperation) {
            this as *mut UnaryOperation
        } else {
            std::ptr::null_mut::<UnaryOperation>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_variable_declaration(this: *mut Self) -> *mut VariableDeclaration {
        if matches!((*this).node_type(), AstNodeNodeType::VariableDeclaration) {
            this as *mut VariableDeclaration
        } else {
            std::ptr::null_mut::<VariableDeclaration>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_variable_proxy(this: *const Self) -> *const VariableProxy {
        if matches!((*this).node_type(), AstNodeNodeType::VariableProxy) {
            this as *const VariableProxy
        } else {
            std::ptr::null::<VariableProxy>()
        }
    }

    #[inline(always)]
    pub unsafe fn as_variable_proxy_mut(this: *mut Self) -> *mut VariableProxy {
        if matches!((*this).node_type(), AstNodeNodeType::VariableProxy) {
            this as *mut VariableProxy
        } else {
            std::ptr::null_mut::<VariableProxy>()
        }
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

    pub unsafe fn as_iteration_statement(this: *mut Self) -> *mut IterationStatement {
        match (*this).node_type() {
            AstNodeNodeType::DoWhileStatement => this as *mut IterationStatement,
            AstNodeNodeType::WhileStatement => this as *mut IterationStatement,
            AstNodeNodeType::ForStatement => this as *mut IterationStatement,
            AstNodeNodeType::ForInStatement => &raw mut (*(this as *mut ForInStatement)).base.base,
            AstNodeNodeType::ForOfStatement => &raw mut (*(this as *mut ForOfStatement)).base.base,
            _ => std::ptr::null_mut::<IterationStatement>(),
        }
    }

    pub unsafe fn as_materialized_literal(this: *mut Self) -> *mut MaterializedLiteral {
        match (*this).node_type() {
            AstNodeNodeType::RegExpLiteral => this as *mut MaterializedLiteral,
            AstNodeNodeType::ObjectLiteral => &raw mut (*(this as *mut ObjectLiteral)).base.base,
            AstNodeNodeType::ArrayLiteral => &raw mut (*(this as *mut ArrayLiteral)).base.base,
            _ => std::ptr::null_mut::<MaterializedLiteral>(),
        }
    }
}

impl Expression {
    /// True iff the expression is a literal represented as a smi.
    pub unsafe fn is_smi_literal(this: *const Self) -> bool {
        (*this).base.is_literal() && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::Smi)
    }

    pub unsafe fn is_number_literal(this: *const Self) -> bool {
        (*this).base.is_literal() && (*AstNode::as_literal(this as *const AstNode)).is_number()
    }

    /// True iff the expression is a string literal.
    pub unsafe fn is_string_literal(this: *const Self) -> bool {
        (*this).base.is_literal()
            && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::String)
    }

    /// True iff the expression is a cons string literal.
    pub unsafe fn is_cons_string_literal(this: *const Self) -> bool {
        (*this).base.is_literal()
            && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::ConsString)
    }

    /// Symbols that cannot be parsed as array indices are considered property
    /// names.  We do not treat symbols that can be array indexes as property
    /// names because [] for string objects is handled only by keyed ICs.
    pub unsafe fn is_property_name(this: *const Self) -> bool {
        (*this).base.is_literal() && Literal::is_property_name(AstNode::as_literal(this as *const AstNode))
    }

    /// True iff the expression is the null literal.
    pub unsafe fn is_null_literal(this: *const Self) -> bool {
        (*this).base.is_literal() && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::Null)
    }

    pub unsafe fn is_boolean_literal(this: *const Self) -> bool {
        (*this).base.is_literal()
            && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::Boolean)
    }

    /// True iff the expression is the hole literal.
    pub unsafe fn is_the_hole_literal(this: *const Self) -> bool {
        (*this).base.is_literal()
            && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::TheHole)
    }

    pub unsafe fn is_compile_time_value(this: *mut Self) -> bool {
        if (*this).base.is_literal() {
            return true;
        }
        let literal = AstNode::as_materialized_literal(this as *mut AstNode);
        if literal.is_null() {
            return false;
        }
        MaterializedLiteral::is_simple(literal)
    }

    /// True if we can prove that the expression is the undefined literal. Note
    /// that this also checks for loads of the global "undefined" variable.
    pub unsafe fn is_undefined_literal(this: *const Self) -> bool {
        if (*this).base.is_literal()
            && matches!((*AstNode::as_literal(this as *const AstNode)).type_(), LiteralType::Undefined)
        {
            return true;
        }
        let var_proxy = AstNode::as_variable_proxy(this as *const AstNode);
        if var_proxy.is_null() {
            return false;
        }
        let var = VariableProxy::var(var_proxy);
        // The global identifier "undefined" is immutable. Everything
        // else could be reassigned.
        !var.is_null()
            && Variable::is_unallocated(var)
            && AstRawString::is_one_byte_equal_to(VariableProxy::raw_name(var_proxy), c"undefined".as_ptr())
    }

    /// True if a literal and not null or undefined.
    pub unsafe fn is_literal_but_not_null_or_undefined(this: *const Self) -> bool {
        (*this).base.is_literal() && !Self::is_null_or_undefined_literal(this)
    }

    /// Helpers for ToBoolean conversion.
    pub unsafe fn to_boolean_is_true(this: *const Self) -> bool {
        (*this).base.is_literal() && Literal::to_boolean_is_true(AstNode::as_literal(this as *const AstNode))
    }

    pub unsafe fn to_boolean_is_false(this: *const Self) -> bool {
        (*this).base.is_literal() && Literal::to_boolean_is_false(AstNode::as_literal(this as *const AstNode))
    }

    /// True iff the expression is a private name.
    pub unsafe fn is_private_name(this: *const Self) -> bool {
        (*this).base.is_variable_proxy()
            && VariableProxy::is_private_name(AstNode::as_variable_proxy(this as *const AstNode))
    }

    /// True iff the expression is a valid reference expression.
    pub unsafe fn is_valid_reference_expression(this: *const Self) -> bool {
        (*this).base.is_property()
            || ((*this).base.is_variable_proxy()
                && VariableProxy::is_valid_reference_expression(AstNode::as_variable_proxy(this as *const AstNode)))
    }

    /// True iff the expression is a class or function expression without
    /// a syntactic name.
    pub unsafe fn is_anonymous_function_definition(this: *const Self) -> bool {
        ((*this).base.is_function_literal()
            && FunctionLiteral::is_anonymous_function_definition(AstNode::as_function_literal(this as *const AstNode)))
            || ((*this).base.is_class_literal()
                && ClassLiteral::is_anonymous_function_definition(AstNode::as_class_literal(this as *const AstNode)))
    }

    /// True iff the expression is a concise method definition.
    pub unsafe fn is_concise_method_definition(this: *const Self) -> bool {
        (*this).base.is_function_literal()
            && is_concise_method(FunctionLiteral::kind(AstNode::as_function_literal(this as *const AstNode)))
    }

    /// True iff the expression is an accessor function definition.
    pub unsafe fn is_accessor_function_definition(this: *const Self) -> bool {
        (*this).base.is_function_literal()
            && is_accessor_function(FunctionLiteral::kind(AstNode::as_function_literal(this as *const AstNode)))
    }
}

impl VariableProxy {
    pub unsafe fn construct_with_var(this: *mut Self, var: *mut Variable, start_position: i32) {
        *(this as *mut Expression) = Expression::new(start_position, AstNodeNodeType::VariableProxy);
        (*this).raw_name = Variable::raw_name(var);
        (*this).next_unresolved = std::ptr::null_mut::<Self>();
        (*this).base.base.bit_field |= <BitField<bool, 7, 1>>::encode::<{ BIT_FIELD_SHIFT_7 }>(false)
            | <BitField<bool, 8, 1>>::encode::<{ BIT_FIELD_SHIFT_8 }>(false)
            | <BitField<HoleCheckMode, 12, 1>>::encode(HoleCheckMode::Elided);
        Self::bind_to(this, var, BindingMode::MarkUse);
    }

    pub unsafe fn construct(this: *mut Self, copy_from: *const Self) {
        *(this as *mut Expression) = Expression::new((*copy_from).base.base.position(), AstNodeNodeType::VariableProxy);
        (*this).next_unresolved = std::ptr::null_mut::<Self>();
        (*this).base.base.bit_field = (*copy_from).base.base.bit_field;
        (*this).raw_name = (*copy_from).raw_name;
    }

    /// Bind this proxy to the variable var.
    pub unsafe fn bind_to(this: *mut Self, var: *mut Variable, mode: BindingMode) {
        Self::set_var(this, var);
        Self::set_is_resolved(this);
        if matches!(mode, BindingMode::MarkUse) {
            Variable::set_is_used(var);
        }
        if Self::is_assigned(this) {
            Variable::set_maybe_assigned_2(var);
        }
    }
}

impl Assignment {
    pub unsafe fn construct(
        this: *mut Self,
        node_type: AstNodeNodeType,
        op: TokenValue,
        target: *mut Expression,
        value: *mut Expression,
        pos: i32,
    ) {
        *(this as *mut Expression) = Expression::new(pos, node_type);
        (*this).target = target;
        (*this).value = value;
        (*this).base.base.bit_field |= <BitField<TokenValue, 7, 7>>::encode::<{ BIT_FIELD_SHIFT_7 }>(op);
    }
}

impl FunctionLiteral {
    /// This should only be called if we don't have a shared function info yet.
    pub unsafe fn set_raw_inferred_name(this: *mut Self, raw_inferred_name: *mut AstConsString) {
        (*this).raw_inferred_name = raw_inferred_name;
        DeclarationScope::set_has_inferred_function_name(Self::scope(this), true);
    }

    pub unsafe fn get_inferred_name_isolate(this: *mut Self, isolate: *mut isolate::Isolate) -> Handle<String> {
        if !(*this).raw_inferred_name.is_null() {
            return AstConsString::get_string::<isolate::Isolate, factory::Factory>((*this).raw_inferred_name, isolate);
        }
        handle::<Tagged<String>, String>(
            SharedFunctionInfo::inferred_name((*this).shared_function_info.arrow().arrow()),
            isolate,
        )
    }

    pub unsafe fn set_shared_function_info(this: *mut Self, shared_function_info: Handle<SharedFunctionInfo>) {
        check_eq!(
            SharedFunctionInfo::function_literal_id(shared_function_info.arrow().arrow(), RELAXED_LOAD),
            (*this).function_literal_id,
            c"shared_function_info->function_literal_id(kRelaxedLoad) == function_literal_id_"
        );
        (*this).shared_function_info = shared_function_info;
    }

    pub unsafe fn should_eager_compile(this: *const Self) -> bool {
        DeclarationScope::should_eager_compile(Self::scope(this))
    }

    pub unsafe fn set_should_eager_compile(this: *mut Self) {
        DeclarationScope::set_should_eager_compile(Self::scope(this));
    }

    pub unsafe fn allows_lazy_compilation(this: *mut Self) -> bool {
        DeclarationScope::allows_lazy_compilation(Self::scope(this))
    }

    pub unsafe fn start_position(this: *const Self) -> i32 { Scope::start_position(Self::scope(this) as *const Scope) }

    pub unsafe fn end_position(this: *const Self) -> i32 { Scope::end_position(Self::scope(this) as *const Scope) }

    pub unsafe fn is_hoisted_in_context(this: *const Self) -> bool {
        Scope::is_hoisted_in_context((*this).scope as *const Scope)
    }

    pub unsafe fn language_mode(this: *const Self) -> LanguageMode {
        Scope::language_mode(Self::scope(this) as *const Scope)
    }

    pub unsafe fn kind(this: *const Self) -> FunctionKind { DeclarationScope::function_kind(Self::scope(this)) }

    /// Returns either name or inferred name as a cstring.
    pub unsafe fn get_debug_name(this: *const Self) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        let cons_string: *const AstConsString =
            if !(*this).raw_name.is_null() && !AstConsString::is_empty((*this).raw_name) {
                (*this).raw_name
            } else if !(*this).raw_inferred_name.is_null() && !AstConsString::is_empty((*this).raw_inferred_name) {
                (*this).raw_inferred_name
            } else if !(*this).shared_function_info.base.is_null() {
                return String::to_c_string(
                    SharedFunctionInfo::inferred_name((*this).shared_function_info.arrow().arrow()).arrow(),
                    std::ptr::null_mut::<usize>(),
                );
            } else {
                let empty_str = rt::operator_new_array(size_of::<[i8; 1]>()) as *mut i8;
                *empty_str.add(0) = 0;
                return UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(empty_str);
            };
        // TODO(rmcilroy): Deal with two-character strings.
        rt::scoped!(vector<i8, allocator<i8>>, result_vec = vector::<i8, allocator<i8>>::new());
        rt::object!(ForwardListAstRawString, strings = AstConsString::to_raw_strings(cons_string));
        let mut begin = ForwardListAstRawString::begin_mut(strings);
        let end = ForwardListAstRawString::end_mut(strings);
        while ne::<*const AstRawString>(begin, end) {
            let string =
                *__forward_list_iterator::<*mut __forward_list_node<*const AstRawString>>::deref(&raw const begin);
            if !AstRawString::is_one_byte(string) {
                break;
            }
            let mut i: i32 = 0;
            while i < AstRawString::length(string) {
                vector::<i8, allocator<i8>>::push_back_move_3(
                    &raw mut result_vec,
                    *AstRawString::raw_data(string).offset(i as isize) as i8,
                );
                i += 1;
            }
            __forward_list_iterator::<*mut __forward_list_node<*const AstRawString>>::inc(&raw mut begin);
        }
        let mut result = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(rt::array_size::<i8>(
            vector::<i8, allocator<i8>>::size(&raw const result_vec).wrapping_add(1),
            0,
        )) as *mut i8);
        let _result = rt::guard(&raw mut result);
        if vector::<i8, allocator<i8>>::size(&raw const result_vec) != 0 {
            rt::memcpy(
                result.get() as *mut rt::c_void,
                vector::<i8, allocator<i8>>::data_mut(&raw mut result_vec) as *const rt::c_void,
                vector::<i8, allocator<i8>>::size(&raw const result_vec),
            );
        }
        *result.index(vector::<i8, allocator<i8>>::size(&raw const result_vec)) = 0;
        core::mem::forget(_result);
        result
    }

    pub unsafe fn private_name_lookup_skips_outer_class(this: *const Self) -> bool {
        Scope::private_name_lookup_skips_outer_class(Self::scope(this) as *const Scope)
    }

    pub unsafe fn class_scope_has_private_brand(this: *const Self) -> bool {
        DeclarationScope::class_scope_has_private_brand(Self::scope(this))
    }

    pub unsafe fn set_class_scope_has_private_brand(this: *mut Self, value: bool) {
        DeclarationScope::set_class_scope_has_private_brand(Self::scope(this), value);
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn construct(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind = kind;
        (*this).emit_store = true;
        (*this).is_first_instance_of_key = true;
        (*this).is_complementary_accessor_candidate = false;
        (*this).value_index = -1;
    }

    pub unsafe fn construct_with_ast_value_factory(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        key: *mut Expression,
        value: *mut Expression,
        is_computed_name: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).emit_store = true;
        (*this).is_first_instance_of_key = true;
        (*this).is_complementary_accessor_candidate = false;
        (*this).value_index = -1;
        if !is_computed_name
            && (*AstNode::as_literal_mut(key as *mut AstNode)).is_raw_string()
            && Literal::as_raw_string(AstNode::as_literal_mut(key as *mut AstNode))
                == AstValueFactory::proto_string(ast_value_factory)
        {
            (*this).kind = ObjectLiteralPropertyKind::PROTOTYPE;
        } else if !AstNode::as_materialized_literal((*this).base.value as *mut AstNode).is_null() {
            (*this).kind = ObjectLiteralPropertyKind::MATERIALIZED_LITERAL;
        } else if (*(*this).base.value).base.is_literal() {
            (*this).kind = ObjectLiteralPropertyKind::CONSTANT;
        } else {
            (*this).kind = ObjectLiteralPropertyKind::COMPUTED;
        }
    }
}

impl LiteralProperty {
    pub unsafe fn needs_set_function_name(this: *const Self) -> bool {
        (*this).is_computed_name()
            && (Expression::is_anonymous_function_definition((*this).value)
                || Expression::is_concise_method_definition((*this).value)
                || Expression::is_accessor_function_definition((*this).value))
    }
}

impl ClassLiteralProperty {
    pub unsafe fn construct(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind = kind;
        (*this).is_static = is_static;
        (*this).is_private = is_private;
        (*this).private_or_computed_name_proxy = std::ptr::null_mut::<VariableProxy>();
    }

    pub unsafe fn construct_with_info(
        this: *mut Self,
        key: *mut Expression,
        value: *mut Expression,
        info: *mut AutoAccessorInfo,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) {
        *(this as *mut LiteralProperty) = LiteralProperty::new(key, value, is_computed_name);
        (*this).kind = ClassLiteralPropertyKind::AUTO_ACCESSOR;
        (*this).is_static = is_static;
        (*this).is_private = is_private;
        *(*this).auto_accessor_info_value() = info;
    }
}

impl ObjectLiteralProperty {
    pub unsafe fn is_compile_time_value(this: *const Self) -> bool {
        matches!((*this).kind, ObjectLiteralPropertyKind::CONSTANT)
            || (matches!((*this).kind, ObjectLiteralPropertyKind::MATERIALIZED_LITERAL)
                && Expression::is_compile_time_value((*this).base.value))
    }

    pub unsafe fn set_emit_store(this: *mut Self, emit_store: bool) { (*this).emit_store = emit_store; }

    pub unsafe fn emit_store(this: *const Self) -> bool { (*this).emit_store }
}

impl ObjectLiteral {
    /// Mark all computed expressions that are bound to a key that
    /// is shadowed by a later occurrence of the same key. For the
    /// marked expressions, no store code is emitted.
    pub unsafe fn calculate_emit_store(this: *mut Self, zone: *mut Zone) {
        let getter = ObjectLiteralPropertyKind::GETTER;
        let setter = ObjectLiteralPropertyKind::SETTER;
        rt::local!(
            table = TemplateHashMapImplLiteral::construct_with_initial_capacity(
                DEFAULT_HASH_MAP_CAPACITY,
                HashEqualityThenKeyMatcher::<*mut Literal>::new(Some(Literal::match_)),
                ZoneAllocationPolicy::with_zone(zone)
            )
        );
        // We iterate backwards, so the first property we see is the last one in
        // source order.
        let mut i = ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)).wrapping_sub(1);
        while i >= 0 {
            'next: {
                let property = *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), i);
                if (*property).base.is_computed_name() {
                    break 'next;
                }
                if ObjectLiteralProperty::is_prototype(property) {
                    break 'next;
                }
                let literal = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                let hash = Literal::hash(literal);
                let entry = TemplateHashMapImplLiteral::lookup_or_insert_with_value_func(
                    table,
                    &raw const literal,
                    hash,
                    || -> i32 { -1 },
                );
                if (*entry).value == -1 {
                    // First time we see this key (it's the last property in the literal).
                    (*entry).value = i;
                    ObjectLiteralProperty::set_last_instance_index(property, i);
                } else {
                    let previous_index = (*entry).value;
                    let previous_prop =
                        *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), previous_index);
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

                    let last_index = ObjectLiteralProperty::last_instance_index(previous_prop);
                    let is_candidate: bool = if last_index == previous_index {
                        // This is the first duplicate we've found for this key. previous_prop
                        // is the absolute last instance in source order.
                        ObjectLiteralProperty::kind(previous_prop) == getter
                            || ObjectLiteralProperty::kind(previous_prop) == setter
                    } else {
                        ObjectLiteralProperty::is_complementary_accessor_candidate(previous_prop)
                    };
                    if is_candidate {
                        let last_prop = *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), last_index);
                        let last_kind = ObjectLiteralProperty::kind(last_prop);
                        let complementary_accessors = (ObjectLiteralProperty::kind(property) == getter
                            && last_kind == setter)
                            || (ObjectLiteralProperty::kind(property) == setter && last_kind == getter);
                        if complementary_accessors {
                            // The current property is a complementary accessor to the last one.
                            // It stays emit_store = true. We don't propagate the candidate bit
                            // so that any further accessors of the same kind are disabled.
                        } else {
                            ObjectLiteralProperty::set_emit_store(property, false);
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
                            if ObjectLiteralProperty::kind(property) == last_kind {
                                ObjectLiteralProperty::set_is_complementary_accessor_candidate(property, true);
                            }
                        }
                    } else {
                        // No accessor candidate, so this duplicate definitely doesn't need to
                        // emit a store.
                        ObjectLiteralProperty::set_emit_store(property, false);
                    }
                    // Transition the previous instance. It's no longer the first instance.
                    ObjectLiteralProperty::set_is_first_instance_of_key(previous_prop, false);
                    // The current property (at index i) is now the earliest instance of this
                    // key we've seen so far. We mark it as the "first instance" to preserve
                    // insertion order in the boilerplate, and link it to the absolute last
                    // instance (which provides the final value for this key).
                    ObjectLiteralProperty::set_last_instance_index(property, last_index);
                    (*entry).value = i;
                }
            }
            i -= 1;
        }
    }
}

impl ObjectLiteralBoilerplateBuilder {
    /// Assemble bitfield of flags for the CreateObjectLiteral helper.
    pub unsafe fn compute_flags(this: *const Self) -> i32 {
        let mut flags = (*this).base.compute_flags();
        if Self::fast_elements(this) {
            flags |= ObjectLiteral::FAST_ELEMENTS as i32;
        }
        if Self::has_null_prototype(this) {
            flags |= ObjectLiteral::HAS_NULL_PROTOTYPE as i32;
        }
        flags
    }

    pub unsafe fn init_flags_for_pending_null_prototype(this: *mut Self, mut i: i32) {
        // We still check for __proto__:null after computed property names.
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)) {
            if ObjectLiteralProperty::is_null_prototype(*ZoneList::<*mut ObjectLiteralProperty>::at(
                Self::properties(this),
                i,
            )) {
                Self::set_has_null_protoype(this, true);
                break;
            }
            i += 1;
        }
    }

    pub unsafe fn encode_literal_type(this: *mut Self) -> i32 {
        let mut flags = AggregateLiteralFlags::NoFlags as i32;
        if Self::fast_elements(this) {
            flags |= ObjectLiteral::FAST_ELEMENTS as i32;
        }
        if Self::has_null_prototype(this) {
            flags |= ObjectLiteral::HAS_NULL_PROTOTYPE as i32;
        }
        flags
    }

    /// Populate the depth field and flags, returns the depth.
    pub unsafe fn init_depth_and_flags(this: *mut Self) {
        if (*this).base.is_initialized() {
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
        'outer: while i < ZoneList::<*mut ObjectLiteralProperty>::length(Self::properties(this)) {
            'next: {
                let property = *ZoneList::<*mut ObjectLiteralProperty>::at(Self::properties(this), i);
                if ObjectLiteralProperty::is_prototype(property) {
                    has_seen_prototype = true;
                    // __proto__:null has no side-effects and is set directly on the
                    // boilerplate.
                    if ObjectLiteralProperty::is_null_prototype(property) {
                        Self::set_has_null_protoype(this, true);
                        break 'next;
                    }
                    is_simple = false;
                    break 'next;
                }
                if nof_properties == (*this).boilerplate_properties {
                    is_simple = false;
                    if !has_seen_prototype {
                        Self::init_flags_for_pending_null_prototype(this, i);
                    }
                    break 'outer;
                }
                let literal = AstNode::as_materialized_literal((*property).base.value() as *mut AstNode);
                if !literal.is_null() {
                    LiteralBoilerplateBuilder::init_depth_and_flags(literal);
                    depth_acc = DepthKind::NotShallow;
                    needs_initial_allocation_site |= MaterializedLiteral::needs_initial_allocation_site(literal);
                }
                let key = AstNode::as_literal_mut((*property).base.key() as *mut AstNode);
                let value = (*property).base.value();
                let is_compile_time_value = Expression::is_compile_time_value(value);
                is_simple = is_simple && is_compile_time_value;
                // Keep track of the number of elements in the object literal and
                // the largest element index.  If the largest element index is
                // much larger than the number of elements, creating an object
                // literal with fast elements will be a waste of space.
                let mut element_index: u32 = 0;
                if Literal::as_array_index(key, &raw mut element_index) {
                    max_element_index = element_index.max(max_element_index);
                    elements = elements.wrapping_add(1);
                }
                nof_properties = nof_properties.wrapping_add(1);
            }
            i += 1;
        }
        LiteralBoilerplateBuilder::set_depth(this as *mut LiteralBoilerplateBuilder, depth_acc);
        LiteralBoilerplateBuilder::set_is_simple(this as *mut LiteralBoilerplateBuilder, is_simple);
        LiteralBoilerplateBuilder::set_needs_initial_allocation_site(
            this as *mut LiteralBoilerplateBuilder,
            needs_initial_allocation_site,
        );
        Self::set_has_elements(this, elements > 0);
        Self::set_fast_elements(this, max_element_index <= 32 || 2u32.wrapping_mul(elements) >= max_element_index);
    }

    /// Determines whether the {CreateShallowArrayLiteral} builtin can be used.
    pub unsafe fn is_fast_cloning_supported(this: *const Self) -> bool {
        // The CreateShallowObjectLiteratal builtin doesn't copy elements, and object
        // literals don't support copy-on-write (COW) elements for now.
        // TODO(mvstanton): make object literals support COW elements.
        Self::fast_elements(this)
            && (*this).base.is_shallow()
            && Self::properties_count(this) <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES
    }
}

impl LiteralBoilerplateBuilder {
    /// If the expression is a literal, return the literal value;
    /// if the expression is a materialized literal and is_simple
    /// then return an Array or Object Boilerplate Description
    /// Otherwise, return undefined literal as the placeholder
    /// in the object literal boilerplate.
    pub unsafe fn get_boilerplate_value<IsolateT: Copy, T: Copy>(
        expression: *mut Expression,
        isolate: *mut IsolateT,
    ) -> handles::DirectHandle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: DirectHandle<IsolateT, Smi>,
        FactoryBase<T>: NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>
            + UninitializedValue,
        IsolateT: Factory<T> + BigintProcessor,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        if (*expression).base.is_literal() {
            return Literal::build_value::<IsolateT, T>(AstNode::as_literal_mut(expression as *mut AstNode), isolate);
        }
        if Expression::is_compile_time_value(expression) {
            if (*expression).base.is_object_literal() {
                let object_literal = AstNode::as_object_literal_mut(expression as *mut AstNode);
                return handles::DirectHandle::<Object>::from_direct_handle_object_boilerplate_description(
                    ObjectLiteralBoilerplateBuilder::boilerplate_description(ObjectLiteral::builder_mut(
                        object_literal,
                    )),
                );
            } else {
                let array_literal = AstNode::as_array_literal_mut(expression as *mut AstNode);
                return handles::DirectHandle::<Object>::from_direct_handle_array_boilerplate_description(
                    ArrayLiteralBoilerplateBuilder::boilerplate_description(ArrayLiteral::builder_mut(array_literal)),
                );
            }
        }
        handles::DirectHandle::<Object>::from_handle_uninitialized_hole(
            <FactoryBase<T> as UninitializedValue>::uninitialized_value(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>
            ),
        )
    }

    /// Populate the constant properties/elements fixed array.
    pub unsafe fn build_constants<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        expr: *mut MaterializedLiteral,
    ) where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        ObjectBoilerplateDescription: MakeWithIsolateAndBoilerplate<IsolateT>,
        FactoryBase<T>: Isolate<IsolateT>
            + NewHeapNumber<{ AllocationType::Old as u8 }>
            + NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + UninitializedValue,
        IsolateT: Factory<T> + BigintProcessor,
        TaggedSmi: modules::Handle<IsolateT, Smi> + DirectHandle<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        if (*expr).base.base.is_array_literal() {
            <ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<IsolateT>>::build_boilerplate_description(
                ArrayLiteral::builder_mut(AstNode::as_array_literal_mut(&raw mut (*expr).base.base)),
                isolate,
            );
            return;
        }
        if (*expr).base.base.is_object_literal() {
            ObjectLiteralBoilerplateBuilder::build_boilerplate_description::<IsolateT, T>(
                ObjectLiteral::builder_mut(AstNode::as_object_literal_mut(&raw mut (*expr).base.base)),
                isolate,
            );
        }
    }
}

pub trait UninitializedValue: Sized {
    unsafe fn uninitialized_value(this: *mut Self) -> Handle<UninitializedHole>;
}

impl ArrayLiteralBoilerplateBuilder {
    /// Populate the depth field and flags
    pub unsafe fn init_depth_and_flags(this: *mut Self) {
        if (*this).base.is_initialized() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index >= 0 {
            (*this).first_spread_index
        } else {
            ZoneList::<*mut Expression>::length((*this).values)
        };
        // Fill in the literals.
        let mut is_simple = (*this).first_spread_index < 0;
        let mut is_holey = false;
        let mut kind = ElementsKind::FIRST_FAST_ELEMENTS_KIND;
        let mut depth_acc = DepthKind::Shallow;
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            let element = *ZoneList::<*mut Expression>::at((*this).values, array_index);
            let materialized_literal = AstNode::as_materialized_literal(element as *mut AstNode);
            if !materialized_literal.is_null() {
                LiteralBoilerplateBuilder::init_depth_and_flags(materialized_literal);
                depth_acc = DepthKind::NotShallow;
            }
            if !Expression::is_compile_time_value(element) {
                is_simple = false;
                // Don't change kind here: non-compile time values resolve to an unknown
                // elements kind, so we allow them to be considered as any one of them.

                // TODO(leszeks): It would be nice to DCHECK here that get_boilerplate_value
                // will return is_uninitialized, but that would require being on the main
                // thread which we may not be.
            } else {
                let literal = AstNode::as_literal_mut(element as *mut AstNode);
                if literal.is_null() {
                    // Only arrays and objects are compile-time values but not (primitive)
                    // literals.
                    kind = ElementsKind::PACKED_ELEMENTS;
                } else {
                    match (*literal).type_() {
                        LiteralType::TheHole => {
                            is_holey = true;
                        }
                        LiteralType::HeapNumber => {
                            if matches!(kind, ElementsKind::PACKED_SMI_ELEMENTS) {
                                kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                            }
                        }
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
        LiteralBoilerplateBuilder::set_depth(this as *mut LiteralBoilerplateBuilder, depth_acc);
        LiteralBoilerplateBuilder::set_is_simple(this as *mut LiteralBoilerplateBuilder, is_simple);
        LiteralBoilerplateBuilder::set_boilerplate_descriptor_kind(this as *mut LiteralBoilerplateBuilder, kind);
        // Array literals always need an initial allocation site to properly track
        // elements transitions.
        LiteralBoilerplateBuilder::set_needs_initial_allocation_site(this as *mut LiteralBoilerplateBuilder, true);
    }

    /// Populate the boilerplate description.
    pub unsafe fn build_boilerplate_description_isolate(this: *mut Self, isolate: *mut isolate::Isolate) {
        if !(*this).boilerplate_description.base.is_null() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index >= 0 {
            (*this).first_spread_index
        } else {
            ZoneList::<*mut Expression>::length((*this).values)
        };
        let kind = (*this).base.boilerplate_descriptor_kind();
        let use_doubles = is_double_elements_kind(kind);
        let elements: handles::DirectHandle<FixedArrayBase> = if use_doubles {
            handles::DirectHandle::<FixedArrayBase>::from_handle(
                FactoryBase::<factory::Factory>::new_fixed_double_array(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    constants_length as u32,
                    AllocationType::Old,
                ),
            )
        } else {
            handles::DirectHandle::<FixedArrayBase>::from_handle_fixed_array(
                FactoryBase::<factory::Factory>::new_fixed_array_with_holes::<isolate::Isolate>(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    constants_length as u32,
                    AllocationType::Old,
                ),
            )
        };
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *ZoneList::<*mut Expression>::at((*this).values, array_index);
                if use_doubles {
                    let literal = AstNode::as_literal_mut(element as *mut AstNode);
                    if !literal.is_null() && matches!((*literal).type_(), LiteralType::TheHole) {
                        FixedDoubleArray::set_the_hole(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                        );
                    } else if !literal.is_null() && (*literal).is_number() {
                        FixedDoubleArray::set(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                            (*literal).as_number(),
                        );
                    } else {
                        FixedDoubleArray::set(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                            0.0,
                        );
                    }
                } else {
                    let m_literal = AstNode::as_materialized_literal(element as *mut AstNode);
                    if !m_literal.is_null() {
                        LiteralBoilerplateBuilder::build_constants::<isolate::Isolate, factory::Factory>(
                            this as *mut LiteralBoilerplateBuilder,
                            isolate,
                            m_literal,
                        );
                    }
                    // New handle scope here, needs to be after build_constants().
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    let mut boilerplate_value = LiteralBoilerplateBuilder::get_boilerplate_value::<
                        isolate::Isolate,
                        factory::Factory,
                    >(element, isolate)
                    .deref_object();
                    // We shouldn't allocate after creating the boilerplate value.
                    if is_the_hole_object(boilerplate_value) {
                        break 'next;
                    }
                    if is_uninitialized_hole_object(boilerplate_value) {
                        TaggedObject::assign(&raw mut boilerplate_value, Smi::zero().base);
                    }
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(elements.deref())
                            .arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
        if (*this).base.is_simple()
            && matches!((*this).base.depth(), DepthKind::Shallow)
            && array_index > 0
            && is_smi_or_object_elements_kind(kind)
        {
            HeapObject::set_map_safe_transition::<isolate::Isolate>(
                elements.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                <Tagged<Map>>::from_tagged_read_only(roots::ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map()),
                RELEASE_STORE,
            );
        }
        (*this).boilerplate_description =
            FactoryBase::<factory::Factory>::new_array_boilerplate_description::<isolate::Isolate>(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                kind,
                elements,
            );
    }

    pub unsafe fn build_boilerplate_description_local_isolate(this: *mut Self, isolate: *mut LocalIsolate) {
        if !(*this).boilerplate_description.base.is_null() {
            return;
        }
        let constants_length: i32 = if (*this).first_spread_index >= 0 {
            (*this).first_spread_index
        } else {
            ZoneList::<*mut Expression>::length((*this).values)
        };
        let kind = (*this).base.boilerplate_descriptor_kind();
        let use_doubles = is_double_elements_kind(kind);
        let elements: handles::DirectHandle<FixedArrayBase> = if use_doubles {
            handles::DirectHandle::<FixedArrayBase>::from_handle(FactoryBase::<LocalFactory>::new_fixed_double_array(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                constants_length as u32,
                AllocationType::Old,
            ))
        } else {
            handles::DirectHandle::<FixedArrayBase>::from_handle_fixed_array(
                FactoryBase::<LocalFactory>::new_fixed_array_with_holes::<LocalIsolate>(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    constants_length as u32,
                    AllocationType::Old,
                ),
            )
        };
        // Fill in the literals.
        let mut array_index: i32 = 0;
        while array_index < constants_length {
            'next: {
                let element = *ZoneList::<*mut Expression>::at((*this).values, array_index);
                if use_doubles {
                    let literal = AstNode::as_literal_mut(element as *mut AstNode);
                    if !literal.is_null() && matches!((*literal).type_(), LiteralType::TheHole) {
                        FixedDoubleArray::set_the_hole(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                        );
                    } else if !literal.is_null() && (*literal).is_number() {
                        FixedDoubleArray::set(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                            (*literal).as_number(),
                        );
                    } else {
                        FixedDoubleArray::set(
                            cast::<Tagged<FixedArrayBase>, Tagged<FixedDoubleArray>, FixedDoubleArray, FixedArrayBase>(
                                elements.deref(),
                            )
                            .arrow(),
                            array_index as u32,
                            0.0,
                        );
                    }
                } else {
                    let m_literal = AstNode::as_materialized_literal(element as *mut AstNode);
                    if !m_literal.is_null() {
                        LiteralBoilerplateBuilder::build_constants::<LocalIsolate, LocalFactory>(
                            this as *mut LiteralBoilerplateBuilder,
                            isolate,
                            m_literal,
                        );
                    }
                    // New handle scope here, needs to be after build_constants().
                    rt::object!(scope = LocalHandleScope::construct(isolate));
                    let mut boilerplate_value = LiteralBoilerplateBuilder::get_boilerplate_value::<
                        LocalIsolate,
                        LocalFactory,
                    >(element, isolate)
                    .deref_object();
                    // We shouldn't allocate after creating the boilerplate value.
                    if is_the_hole_object(boilerplate_value) {
                        break 'next;
                    }
                    if is_uninitialized_hole_object(boilerplate_value) {
                        TaggedObject::assign(&raw mut boilerplate_value, Smi::zero().base);
                    }
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cast::<Tagged<FixedArrayBase>, Tagged<FixedArray>, FixedArray, FixedArrayBase>(elements.deref())
                            .arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
        if (*this).base.is_simple()
            && matches!((*this).base.depth(), DepthKind::Shallow)
            && array_index > 0
            && is_smi_or_object_elements_kind(kind)
        {
            HeapObject::set_map_safe_transition::<LocalIsolate>(
                elements.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                <Tagged<Map>>::from_tagged_read_only(
                    roots::ReadOnlyRoots::from_local_isolate(isolate).fixed_cow_array_map(),
                ),
                RELEASE_STORE,
            );
        }
        (*this).boilerplate_description = FactoryBase::<LocalFactory>::new_array_boilerplate_description::<LocalIsolate>(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            kind,
            elements,
        );
    }
}

rt::forward!(ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<isolate::Isolate>: build_boilerplate_description(this: *mut Self, isolate: *mut isolate::Isolate) = Self::build_boilerplate_description_isolate);
rt::forward!(ArrayLiteralBoilerplateBuilder as BuildBoilerplateDescription<LocalIsolate>: build_boilerplate_description(this: *mut Self, isolate: *mut LocalIsolate) = Self::build_boilerplate_description_local_isolate);

impl ArrayLiteralBoilerplateBuilder {
    /// Determines whether the {CreateShallowArrayLiteral} builtin can be used.
    pub unsafe fn is_fast_cloning_supported(this: *const Self) -> bool {
        (*this).base.depth() as i32 <= DepthKind::Shallow as i32
            && ZoneList::<*mut Expression>::length((*this).values)
                <= ConstructorBuiltins::MAXIMUM_CLONED_SHALLOW_ARRAY_ELEMENTS
    }
}

impl MaterializedLiteral {
    /// A Materializedliteral is simple if the values consist of only
    /// constants and simple object and array literals.
    pub unsafe fn is_simple(this: *const Self) -> bool {
        if (*this).base.base.is_array_literal() {
            return (*ArrayLiteral::builder(AstNode::as_array_literal(&raw const (*this).base.base))).base.is_simple();
        }
        if (*this).base.base.is_object_literal() {
            return (*ObjectLiteral::builder(AstNode::as_object_literal(&raw const (*this).base.base)))
                .base
                .is_simple();
        }
        false
    }
}

impl LiteralBoilerplateBuilder {
    /// Populate the depth field and any flags the literal builder has
    pub unsafe fn init_depth_and_flags(expr: *mut MaterializedLiteral) {
        if (*expr).base.base.is_array_literal() {
            ArrayLiteralBoilerplateBuilder::init_depth_and_flags(ArrayLiteral::builder_mut(
                AstNode::as_array_literal_mut(&raw mut (*expr).base.base),
            ));
            return;
        }
        if (*expr).base.base.is_object_literal() {
            ObjectLiteralBoilerplateBuilder::init_depth_and_flags(ObjectLiteral::builder_mut(
                AstNode::as_object_literal_mut(&raw mut (*expr).base.base),
            ));
        }
    }
}

impl MaterializedLiteral {
    pub unsafe fn needs_initial_allocation_site(this: *mut Self) -> bool {
        if (*this).base.base.is_array_literal() {
            return (*ArrayLiteral::builder_mut(AstNode::as_array_literal_mut(&raw mut (*this).base.base)))
                .base
                .needs_initial_allocation_site();
        }
        if (*this).base.base.is_object_literal() {
            return (*ObjectLiteral::builder_mut(AstNode::as_object_literal_mut(&raw mut (*this).base.base)))
                .base
                .needs_initial_allocation_site();
        }
        false
    }
}

pub trait BuildBoilerplateDescription<IsolateT>: Sized {
    unsafe fn build_boilerplate_description(this: *mut ArrayLiteralBoilerplateBuilder, isolate: *mut IsolateT);
}

impl GetTemplateObject {
    pub unsafe fn get_or_build_description_isolate(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
    ) -> Handle<TemplateObjectDescription> {
        let raw_strings_handle =
            handles::DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                ZoneList::<*const AstRawString>::length(Self::raw_strings(this)) as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
        let mut raw_and_cooked_match = true;
        let raw_strings = raw_strings_handle.deref();
        let raw_strings_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(raw_strings.arrow() as *const FixedArrayBase));
        for i in 0..raw_strings_len {
            if *ZoneList::<*const AstRawString>::at(Self::raw_strings(this), i as i32)
                != *ZoneList::<*const AstRawString>::at(Self::cooked_strings(this), i as i32)
            {
                // If the AstRawStrings don't match, then neither should the allocated
                // Strings, since the AstValueFactory should have deduplicated them
                // already.
                raw_and_cooked_match = false;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                raw_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(
                    AstRawString::string(*ZoneList::<*const AstRawString>::at(Self::raw_strings(this), i as i32))
                        .deref()
                        .base
                        .base,
                ),
                DEFAULT_MODE,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle =
                handles::DirectHandle::<FixedArray>::from_handle(FactoryBase::<factory::Factory>::new_fixed_array(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    ZoneList::<*const AstRawString>::length(Self::cooked_strings(this)) as u32,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
            let cooked_strings = cooked_strings_handle.deref();
            let cooked_strings_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                cooked_strings.arrow() as *const FixedArrayBase,
            ));
            let roots = roots::ReadOnlyRoots::from_isolate(isolate);
            for i in 0..cooked_strings_len {
                if !(*ZoneList::<*const AstRawString>::at(Self::cooked_strings(this), i as i32)).is_null() {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cooked_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(
                            AstRawString::string(*ZoneList::<*const AstRawString>::at(
                                Self::cooked_strings(this),
                                i as i32,
                            ))
                            .deref()
                            .base
                            .base,
                        ),
                        DEFAULT_MODE,
                    );
                } else {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cooked_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        FactoryBase::<factory::Factory>::new_template_object_description::<isolate::Isolate>(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            raw_strings_handle,
            cooked_strings_handle,
        )
    }

    pub unsafe fn get_or_build_description_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> Handle<TemplateObjectDescription> {
        let raw_strings_handle =
            handles::DirectHandle::<FixedArray>::from_handle(FactoryBase::<LocalFactory>::new_fixed_array(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                ZoneList::<*const AstRawString>::length(Self::raw_strings(this)) as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
        let mut raw_and_cooked_match = true;
        let raw_strings = raw_strings_handle.deref();
        let raw_strings_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(raw_strings.arrow() as *const FixedArrayBase));
        for i in 0..raw_strings_len {
            if *ZoneList::<*const AstRawString>::at(Self::raw_strings(this), i as i32)
                != *ZoneList::<*const AstRawString>::at(Self::cooked_strings(this), i as i32)
            {
                // If the AstRawStrings don't match, then neither should the allocated
                // Strings, since the AstValueFactory should have deduplicated them
                // already.
                raw_and_cooked_match = false;
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                raw_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                TaggedObject::from_tagged_impl(
                    AstRawString::string(*ZoneList::<*const AstRawString>::at(Self::raw_strings(this), i as i32))
                        .deref()
                        .base
                        .base,
                ),
                DEFAULT_MODE,
            );
        }
        let mut cooked_strings_handle = raw_strings_handle;
        if !raw_and_cooked_match {
            cooked_strings_handle =
                handles::DirectHandle::<FixedArray>::from_handle(FactoryBase::<LocalFactory>::new_fixed_array(
                    LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                    ZoneList::<*const AstRawString>::length(Self::cooked_strings(this)) as u32,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
            let cooked_strings = cooked_strings_handle.deref();
            let cooked_strings_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                cooked_strings.arrow() as *const FixedArrayBase,
            ));
            let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
            for i in 0..cooked_strings_len {
                if !(*ZoneList::<*const AstRawString>::at(Self::cooked_strings(this), i as i32)).is_null() {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cooked_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(
                            AstRawString::string(*ZoneList::<*const AstRawString>::at(
                                Self::cooked_strings(this),
                                i as i32,
                            ))
                            .deref()
                            .base
                            .base,
                        ),
                        DEFAULT_MODE,
                    );
                } else {
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        cooked_strings.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        i,
                        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
                        WriteBarrierMode::SKIP_WRITE_BARRIER,
                    );
                }
            }
        }
        FactoryBase::<LocalFactory>::new_template_object_description::<LocalIsolate>(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            raw_strings_handle,
            cooked_strings_handle,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(GetTemplateObject as GetOrBuildDescription<isolate::Isolate>: get_or_build_description(this: *mut Self, isolate: *mut isolate::Isolate) -> Handle<TemplateObjectDescription> = Self::get_or_build_description_isolate);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GetTemplateObject as GetOrBuildDescription<LocalIsolate>: get_or_build_description(this: *mut Self, isolate: *mut LocalIsolate) -> Handle<TemplateObjectDescription> = Self::get_or_build_description_local_isolate);

pub unsafe fn is_commutative_operation_with_smi_literal(op: TokenValue) -> bool {
    // Add is not commutative due to potential for string addition.
    matches!(op, TokenValue::Mul | TokenValue::BitAnd | TokenValue::BitOr | TokenValue::BitXor)
}

/// Check for the pattern: x + 1.
pub unsafe fn match_smi_literal_operation(
    left: *mut Expression,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut TaggedSmi,
) -> bool {
    if Expression::is_smi_literal(right) {
        *expr = left;
        *literal = (*AstNode::as_literal_mut(right as *mut AstNode)).as_smi_literal();
        return true;
    }
    false
}

impl BinaryOperation {
    /// Returns true if one side is a Smi literal, returning the other side's
    /// sub-expression in |subexpr| and the literal Smi in |literal|.
    pub unsafe fn is_smi_literal_operation(
        this: *mut Self,
        subexpr: *mut *mut Expression,
        literal: *mut TaggedSmi,
    ) -> bool {
        match_smi_literal_operation((*this).left, (*this).right, subexpr, literal)
            || (is_commutative_operation_with_smi_literal(Self::op(this))
                && match_smi_literal_operation((*this).right, (*this).left, subexpr, literal))
    }
}

pub unsafe fn is_void_of_literal(expr: *mut Expression) -> bool {
    let maybe_unary = AstNode::as_unary_operation(expr as *mut AstNode);
    !maybe_unary.is_null()
        && matches!((*maybe_unary).op(), TokenValue::Void)
        && (*(*maybe_unary).expression()).base.is_literal()
}

pub unsafe fn match_literal_strict_compare_boolean(
    left: *mut Expression,
    op: TokenValue,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut *mut Literal,
) -> bool {
    if Expression::is_boolean_literal(left) && matches!(op, TokenValue::EqStrict) {
        *expr = right;
        *literal = AstNode::as_literal_mut(left as *mut AstNode);
        return true;
    }
    false
}

impl CompareOperation {
    /// Match special cases.
    pub unsafe fn is_literal_strict_compare_boolean(
        this: *mut Self,
        expr: *mut *mut Expression,
        literal: *mut *mut Literal,
    ) -> bool {
        match_literal_strict_compare_boolean((*this).left, Self::op(this), (*this).right, expr, literal)
            || match_literal_strict_compare_boolean((*this).right, Self::op(this), (*this).left, expr, literal)
    }
}

/// Check for the pattern: void <literal> equals <expression> or
/// undefined equals <expression>
pub unsafe fn match_literal_compare_undefined(
    left: *mut Expression,
    op: TokenValue,
    right: *mut Expression,
    expr: *mut *mut Expression,
) -> bool {
    if is_void_of_literal(left) && Token::is_equality_op(op) {
        *expr = right;
        return true;
    }
    if Expression::is_undefined_literal(left) && Token::is_equality_op(op) {
        *expr = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_undefined(this: *mut Self, expr: *mut *mut Expression) -> bool {
        match_literal_compare_undefined((*this).left, Self::op(this), (*this).right, expr)
            || match_literal_compare_undefined((*this).right, Self::op(this), (*this).left, expr)
    }
}

/// Check for the pattern: null equals <expression>
pub unsafe fn match_literal_compare_null(
    left: *mut Expression,
    op: TokenValue,
    right: *mut Expression,
    expr: *mut *mut Expression,
) -> bool {
    if Expression::is_null_literal(left) && Token::is_equality_op(op) {
        *expr = right;
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_null(this: *mut Self, expr: *mut *mut Expression) -> bool {
        match_literal_compare_null((*this).left, Self::op(this), (*this).right, expr)
            || match_literal_compare_null((*this).right, Self::op(this), (*this).left, expr)
    }
}

pub unsafe fn match_literal_compare_equal_variable(
    left: *mut Expression,
    op: TokenValue,
    right: *mut Expression,
    expr: *mut *mut Expression,
    literal: *mut *mut Literal,
) -> bool {
    if Token::is_equality_op(op)
        && !AstNode::as_variable_proxy_mut(left as *mut AstNode).is_null()
        && Expression::is_string_literal(right)
    {
        *expr = AstNode::as_variable_proxy_mut(left as *mut AstNode) as *mut Expression;
        *literal = AstNode::as_literal_mut(right as *mut AstNode);
        return true;
    }
    false
}

impl CompareOperation {
    pub unsafe fn is_literal_compare_equal_variable(
        this: *mut Self,
        expr: *mut *mut Expression,
        literal: *mut *mut Literal,
    ) -> bool {
        match_literal_compare_equal_variable((*this).left, Self::op(this), (*this).right, expr, literal)
            || match_literal_compare_equal_variable((*this).right, Self::op(this), (*this).left, expr, literal)
    }
}

impl CallBase {
    /// Only valid to be called if there is a spread in arguments.
    pub unsafe fn compute_spread_position(this: *mut Self) {
        let arguments_length = ZoneList::<*mut Expression>::length(&raw const (*this).arguments);
        let mut first_spread_index: i32 = 0;
        while first_spread_index < arguments_length {
            if (**ZoneList::<*mut Expression>::at(&raw const (*this).arguments, first_spread_index)).base.is_spread() {
                break;
            }
            first_spread_index += 1;
        }
        let mut position = SpreadPosition::NoSpread;
        if first_spread_index == arguments_length.wrapping_sub(1) {
            position = SpreadPosition::HasFinalSpread;
        } else {
            position = SpreadPosition::HasNonFinalSpread;
        }
        (*this).base.base.bit_field |= <BitField<SpreadPosition, 7, 2>>::encode(position);
    }
}

impl Call {
    /// Helpers to determine how to handle the call.
    pub unsafe fn get_call_type(this: *const Self) -> CallType {
        let proxy = AstNode::as_variable_proxy_mut(CallBase::expression(this as *const CallBase) as *mut AstNode);
        if !proxy.is_null() {
            if Variable::is_unallocated(VariableProxy::var(proxy)) {
                return CallType::GLOBAL_CALL;
            } else if Variable::is_lookup_slot(VariableProxy::var(proxy)) {
                // Calls going through 'with' always use VariableMode::Dynamic rather
                // than VariableMode::DynamicLocal or VariableMode::DynamicGlobal.
                return if matches!(Variable::mode(VariableProxy::var(proxy)), VariableMode::Dynamic) {
                    CallType::WITH_CALL
                } else {
                    CallType::OTHER_CALL
                };
            }
        }
        if (*CallBase::expression(this as *const CallBase)).base.is_super_call_reference() {
            return CallType::SUPER_CALL;
        }
        let mut property = AstNode::as_property(CallBase::expression(this as *const CallBase) as *mut AstNode);
        let mut is_optional_chain = false;
        if property.is_null() && (*CallBase::expression(this as *const CallBase)).base.is_optional_chain() {
            is_optional_chain = true;
            property = AstNode::as_property(
                (*AstNode::as_optional_chain(CallBase::expression(this as *const CallBase) as *mut AstNode))
                    .expression() as *mut AstNode,
            );
        }
        if !property.is_null() {
            if Property::is_private_reference(property) {
                if is_optional_chain {
                    return CallType::PRIVATE_OPTIONAL_CHAIN_CALL;
                }
                return CallType::PRIVATE_CALL;
            }
            let is_super = Property::is_super_access(property);
            // `super?.` is not syntactically valid, so a property load cannot be both
            // super and an optional chain.
            if Expression::is_property_name(Property::key(property)) {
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
        this: *mut Self,
        zone: *mut Zone,
        label: *mut Expression,
        statements: *const ScopedList<*mut Statement>,
    ) {
        (*this).label = label;
        (*this).statements = ZoneList::<*mut Statement>::with_other_vector(
            <ScopedList<*mut Statement>>::to_const_vector(statements),
            zone,
        );
    }
}

impl Literal {
    /// Returns true if literal represents a property name (i.e. cannot be parsed
    /// as array indices).
    pub unsafe fn is_property_name(this: *const Self) -> bool {
        if !matches!((*this).type_(), LiteralType::String) {
            return false;
        }
        let mut index: u32 = 0;
        !AstRawString::as_array_index((*this).string, &raw mut index)
    }

    pub unsafe fn to_uint32(this: *const Self, value: *mut u32) -> bool {
        match (*this).type_() {
            LiteralType::String => AstRawString::as_array_index((*this).string, value),
            LiteralType::Smi => {
                if *(*this).smi() < 0 {
                    return false;
                }
                *value = *(*this).smi() as u32;
                true
            }
            LiteralType::HeapNumber => double_to_uint32_if_equal_to_self((*this).as_number(), value),
            _ => false,
        }
    }

    /// Returns true if literal represents an array index.
    /// Note, that in general the following statement is not true:
    ///   key->is_property_name() != key->as_array_index(...)
    /// but for non-computed LiteralProperty properties the following is true:
    ///   property->key()->is_property_name() != property->key()->as_array_index(...)
    pub unsafe fn as_array_index(this: *const Self, value: *mut u32) -> bool {
        Self::to_uint32(this, value) && *value != MAX_UINT32
    }

    /// Returns an appropriate Object representing this Literal, allocating
    /// a heap object if needed.
    pub unsafe fn build_value<IsolateT: Copy, T: Copy>(
        this: *const Self,
        isolate: *mut IsolateT,
    ) -> handles::DirectHandle<Object>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        TaggedSmi: DirectHandle<IsolateT, Smi>,
        FactoryBase<T>: NewNumber
            + EmptyString
            + ReadOnlyRoots
            + NewRawStringWithMap<SeqOneByteString>
            + NewRawStringWithMap<SeqTwoByteString>
            + ToBoolean
            + NullValue
            + UndefinedValue
            + TheHoleValue
            + AllocateRawWithImmortalMap
            + Isolate<IsolateT>,
        IsolateT: Factory<T> + BigintProcessor,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: modules::Handle<IsolateT, FreshlyAllocatedBigInt>,
    {
        match (*this).type_() {
            LiteralType::Smi => {
                handles::DirectHandle::<Object>::from_direct_handle_smi(
                    <TaggedSmi as DirectHandle<IsolateT, Smi>>::direct_handle(Smi::from_int(*(*this).smi()), isolate),
                )
            }
            LiteralType::HeapNumber => {
                handles::DirectHandle::<Object>::from_handle_number(<FactoryBase<T> as NewNumber>::new_number(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    *(*this).number(),
                ))
            }
            LiteralType::String => {
                handles::DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string((*this).string))
            }
            LiteralType::ConsString => handles::DirectHandle::<Object>::from_handle_string(
                AstConsString::allocate_flat::<IsolateT, T>(*(*this).cons_string(), isolate),
            ),
            LiteralType::Boolean => {
                handles::DirectHandle::<Object>::from_handle_boolean(<FactoryBase<T> as ToBoolean>::to_boolean(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    *(*this).boolean(),
                ))
            }
            LiteralType::Null => {
                handles::DirectHandle::<Object>::from_handle_null(<FactoryBase<T> as NullValue>::null_value(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            LiteralType::Undefined => handles::DirectHandle::<Object>::from_handle_undefined(
                <FactoryBase<T> as UndefinedValue>::undefined_value(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>
                ),
            ),
            LiteralType::TheHole => {
                handles::DirectHandle::<Object>::from_handle_the_hole(<FactoryBase<T> as TheHoleValue>::the_hole_value(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ))
            }
            LiteralType::BigInt => {
                // This should never fail: the parser will never create a BigInt
                // literal that cannot be allocated.
                handles::DirectHandle::<Object>::from_handle_bigint(
                    bigint_literal::<IsolateT, T>(isolate, (*(*this).bigint()).c_str()).to_handle_checked(),
                )
            }
        }
    }
}

pub trait DirectHandle<T, T_2>: Sized {
    unsafe fn direct_handle(object: Self, isolate: *mut T) -> handles::DirectHandle<T_2>;
}

pub trait NullValue: Sized {
    unsafe fn null_value(this: *mut Self) -> Handle<Null>;
}

pub trait TheHoleValue: Sized {
    unsafe fn the_hole_value(this: *mut Self) -> Handle<TheHole>;
}

pub trait UndefinedValue: Sized {
    unsafe fn undefined_value(this: *mut Self) -> Handle<Undefined>;
}

pub trait ToBoolean: Sized {
    unsafe fn to_boolean(this: *mut Self, value: bool) -> Handle<Boolean>;
}

pub trait NewNumber: Sized {
    unsafe fn new_number(this: *mut Self, value: f64) -> Handle<Number>;
}

impl Literal {
    pub unsafe fn to_boolean_is_true(this: *const Self) -> bool {
        match (*this).type_() {
            LiteralType::Smi => *(*this).smi() != 0,
            LiteralType::HeapNumber => double_to_boolean(*(*this).number()),
            LiteralType::String => !AstRawString::is_empty((*this).string),
            LiteralType::ConsString => !AstConsString::is_empty(*(*this).cons_string()),
            LiteralType::Null | LiteralType::Undefined => false,
            LiteralType::Boolean => *(*this).boolean(),
            LiteralType::BigInt => {
                let bigint_str = (*(*this).bigint()).c_str();
                let length: usize = rt::strlen(bigint_str);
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
    pub unsafe fn hash(this: *mut Self) -> u32 {
        let mut index: u32 = 0;
        if Self::as_array_index(this, &raw mut index) {
            // Treat array indices as numbers, so that array indices are de-duped
            // correctly even if one of them is a string and the other is a number.
            return hash64(index as usize) as u32;
        }
        if (*this).is_raw_string() {
            AstRawString::hash(Self::as_raw_string(this))
        } else {
            hash64(double_to_uint64((*this).as_number())) as u32
        }
    }

    pub unsafe fn match_(a: *mut rt::c_void, b: *mut rt::c_void) -> bool {
        let x = a as *mut Self;
        let y = b as *mut Self;
        let mut index_x: u32 = 0;
        let mut index_y: u32 = 0;
        if Self::as_array_index(x, &raw mut index_x) {
            return Self::as_array_index(y, &raw mut index_y) && index_x == index_y;
        }
        ((*x).is_raw_string() && (*y).is_raw_string() && Self::as_raw_string(x) == Self::as_raw_string(y))
            || ((*x).is_number() && (*y).is_number() && (*x).as_number() == (*y).as_number())
    }
}

impl AstNodeFactory {
    pub unsafe fn new_number_literal(this: *mut Self, number: f64, pos: i32) -> *mut Literal {
        let mut int_value: i32 = 0;
        if double_to_smi_integer(number, &raw mut int_value) {
            return Self::new_smi_literal(this, int_value, pos);
        }
        Zone::make::<Literal>((*this).zone, Literal::with_number(number, pos))
    }
}
