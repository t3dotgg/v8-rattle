// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-generator.cc, src/interpreter/bytecode-generator.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::map::{MapCaseClause, MapI32SlotKind, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalContextScope_2, OptionalCurrentScope, OptionalHoleCheckElisionScope, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::tree::TreeNodeCaseClause;
use crate::lib::tuple::{make_tuple_with_3_args, tuple};
use crate::lib::utility::{make_pair, pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::ast::ast::{
    ArrayLiteral, ArrayLiteralBoilerplateBuilder, AssignType, Assignment, AstNode, AstNodeNodeType, AstVisitor,
    AutoAccessorGetterBody, AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement, BreakableStatement,
    Call, CallNew, CallRuntime, CallType, CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind,
    ClassLiteralStaticElementKind, CompareOperation, CompoundAssignment, Conditional, ConditionalChain,
    ContinueStatement, CountOperation, DebuggerStatement, Declaration, DoWhileStatement, EmptyParentheses,
    EmptyStatement, Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration,
    FunctionLiteral, GetTemplateObject, HoleCheckMode, IfStatement, ImportCallExpression,
    InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IterationStatement, IteratorType, Literal,
    LiteralProperty, LiteralType, NaryOperation, NativeFunctionLiteral, ObjectLiteral, ObjectLiteralBoilerplateBuilder,
    ObjectLiteralProperty, ObjectLiteralPropertyKind, OnAbruptResume, OptionalChain, Property, RegExpLiteral,
    ReturnStatement, SloppyBlockFunctionStatement, Spread, SpreadPosition, Statement, SuperCallForwardArgs,
    SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression, Throw,
    TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement,
    WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_source_ranges::SourceRangeKind;
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants};
use crate::src::ast::scopes::{DeclarationScope, HeritageParsingScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags};
use crate::src::base::hashmap::TemplateHashMap;
use crate::src::base::logging::{check_eq, check_eq_5, check_lt, unreachable, v8_fatal};
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AddStringConstantAndInternalizeVariant, AllocationHint, AllocationType, ContextMode,
    CreateArgumentsType, DefineKeyedOwnPropertyFlag, DefineKeyedOwnPropertyInLiteralFlag, FEEDBACK_IS_EMBEDDED,
    LanguageMode, LookupHoistingMode, MaybeAssignedFlag, NO_SOURCE_POSITION, RELEASE_STORE, ScopeType, TypeofMode,
    VariableLocation, VariableMode, is_immutable_lexical_variable_mode, is_private_method_or_accessor_variable_mode,
    is_strict, js_parameter_count, kDontAdaptArgumentsSentinel,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::iterator::iterate_without_first;
use crate::src::copies::lib::memory::make_unique_with_args_prototype_assignments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_2, indirect_handle_with_isolate, indirect_handle_with_isolate_local_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{BytecodeArrayBuilder, NilValue, ThrowTrackingScope, ToBooleanMode};
use crate::src::interpreter::bytecode_flags_and_tokens::{
    CreateArrayLiteralFlags, CreateClosureFlags, CreateObjectLiteralFlags, LiteralFlag, ResolveEvalFlags,
    TestTypeOfFlags, TryFinallyContinuationToken,
};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::control_flow_builders::{
    BlockBuilder, BreakableControlFlowBuilder, ConditionalChainControlFlowBuilder, ConditionalControlFlowBuilder,
    LoopBuilder, SwitchBuilder, TryCatchBuilder, TryFinallyBuilder,
};
use crate::src::interpreter::interpreter::{FinalizeBytecode, FinalizeSourcePositionTable};
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::{FeedbackSlotKind, FeedbackVector, FeedbackVectorSpec, SharedFeedbackSlot};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::function_kind::{
    FunctionKind, is_async_function, is_async_generator_function, is_base_constructor, is_default_constructor,
    is_derived_constructor, is_module_with_top_level_await, is_resumable_function,
};
use crate::src::objects::js_disposable_stack::DisposableStackResourcesType;
use crate::src::objects::js_generator::ResumeMode;
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::name::Name;
use crate::src::objects::property_details::NONE;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion, make_weak};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{FeedbackSlot, get_current_stack_position};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::src::zone::zone_containers::{ZoneMapI32, ZoneVector};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetAstRawString, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_2;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::is_declared_variable_mode, src::common::globals::is_lexical_variable_mode,
    src::common::globals::is_sloppy, src::numbers::conversions::is_smi_double,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeAssignments {
    pub var: Ptr<Variable>,
    pub hole_check_mode: HoleCheckMode,
    pub properties: ZoneVector<pair<Ptr<AstRawString>, Ptr<Expression>>>,
    pub duplicates: FlatHashSetAstRawString,
}

impl PrototypeAssignments {
    #[inline]
    pub unsafe fn destroy(&self) { self.duplicates.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator {
    pub stack_limit: usize,
    pub stack_overflow: bool,
    pub local_isolate: Ptr<LocalIsolate>,
    pub zone: Ptr<Zone>,
    pub builder: BytecodeArrayBuilder,
    pub info: Ptr<UnoptimizedCompilationInfo>,
    pub ast_string_constants: Ptr<AstStringConstants>,
    pub closure_scope: Ptr<DeclarationScope>,
    pub current_scope: Ptr<Scope>,
    /// External vector of literals to be eagerly compiled.
    pub eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
    pub script: Handle_2<Script>,
    pub feedback_slot_cache: Ptr<FeedbackSlotCache>,
    pub top_level_builder: Ptr<TopLevelDeclarationsBuilder>,
    pub block_coverage_builder: Ptr<BlockCoverageBuilder>,
    pub function_literals: ZoneVector<pair<Ptr<FunctionLiteral>, usize>>,
    pub native_function_literals: ZoneVector<pair<Ptr<NativeFunctionLiteral>, usize>>,
    pub object_literals: ZoneVector<pair<Ptr<ObjectLiteralBoilerplateBuilder>, usize>>,
    pub array_literals: ZoneVector<pair<Ptr<ArrayLiteralBoilerplateBuilder>, usize>>,
    pub class_literals: ZoneVector<pair<Ptr<ClassLiteral>, usize>>,
    pub template_objects: ZoneVector<pair<Ptr<GetTemplateObject>, usize>>,
    pub vars_in_hole_check_bitmap: ZoneVector<Ptr<Variable>>,
    pub eval_calls: ZoneVector<pair<Ptr<Call>, Ptr<Scope>>>,
    pub proto_assign_seq: ZoneVector<pair<Ptr<ProtoAssignmentSeqBuilder>, usize>>,
    pub execution_control: Ptr<ControlScope>,
    pub execution_context: Ptr<BytecodeGeneratorContextScope>,
    pub execution_result: Ptr<ExpressionResultScope>,
    pub incoming_new_target_or_generator: Register,
    pub current_disposables_stack: Register,
    pub optional_chaining_null_labels: Ptr<BytecodeLabels>,
    /// Dummy feedback slot for compare operations, where we don't care about
    /// feedback
    pub dummy_feedback_slot: SharedFeedbackSlot,
    pub generator_jump_table: Ptr<BytecodeJumpTable>,
    pub suspend_count: i32,
    /// TODO(solanes): assess if we can move loop_depth into LoopScope.
    pub loop_depth: i32,
    /// Variables for which hole checks have been emitted in the current basic
    /// block. Managed by HoleCheckElisionScope and HoleCheckElisionMergeScope.
    pub hole_check_bitmap: usize,
    pub current_loop_scope: Ptr<BytecodeGeneratorLoopScope>,
    pub current_for_in_scope: Ptr<ForInScope>,
    pub catch_prediction: CatchPrediction,
}

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn destroy(&self) { self.builder.destroy(); }
}

pub type TypeHint = u8;
impl BytecodeGenerator {
    pub const BOOLEAN: TypeHint = 1 << 0;
    pub const INTERNALIZED_STRING: TypeHint = 1 << 1;
    pub const STRING: TypeHint = Self::INTERNALIZED_STRING | (1 << 2);
    pub const ANY: TypeHint = Self::BOOLEAN | Self::STRING;
    pub const UNKNOWN: TypeHint = 0xFF;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestFallthrough {
    Then,
    Else,
    None,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccumulatorPreservingMode {
    None,
    Preserve,
}

/// An assignment has to evaluate its LHS before its RHS, but has to assign
/// to the LHS after both evaluations are done. This class stores the data
/// computed in the LHS evaluation that has to live across the RHS
/// evaluation, and is used in the actual LHS assignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentLhsData {
    pub assign_type: AssignType,
    /// Different assignment types use different fields:
    ///
    /// NON_PROPERTY: expr
    /// NAMED_PROPERTY: object_expr, object, name
    /// KEYED_PROPERTY, PRIVATE_METHOD: object, key
    /// NAMED_SUPER_PROPERTY: super_property_args
    /// KEYED_SUPER_PROPERT:  super_property_args
    /// PRIVATE_FIELD: object, name
    pub expr: Ptr<Expression>,
    pub super_property_args: RegisterList,
    pub object: Register,
    pub key: Register,
    pub object_expr: Ptr<Expression>,
    pub name: Ptr<AstRawString>,
    pub is_private_field: bool,
    pub slot_index: i32,
    pub depth: i32,
}

impl AssignmentLhsData {
    #[inline]
    pub unsafe fn assign_type(&self) -> AssignType { self.assign_type }

    #[inline]
    pub unsafe fn is_private_field(&self) -> bool { self.is_private_field }

    #[inline]
    // DCHECK(assign_type == NON_PROPERTY || is_private_assign_type() || (v8_flags.private_field_bytecodes &&
    //     is_private_field()));
    pub unsafe fn expr(&self) -> Ptr<Expression> { self.expr }

    #[inline]
    // DCHECK_EQ(assign_type, NAMED_PROPERTY);
    pub unsafe fn object_expr(&self) -> Ptr<Expression> { self.object_expr }

    #[inline]
    // DCHECK(assign_type == NAMED_PROPERTY || assign_type == KEYED_PROPERTY || is_private_assign_type());
    pub unsafe fn object(&self) -> Register { self.object }

    #[inline]
    // DCHECK((assign_type == KEYED_PROPERTY || is_private_assign_type()) && assign_type !=
    //     PRIVATE_DEBUG_DYNAMIC);
    pub unsafe fn key(&self) -> Register { self.key }

    #[inline]
    // DCHECK(assign_type == NAMED_PROPERTY || (v8_flags.private_field_bytecodes && is_private_field));
    pub unsafe fn name(&self) -> Ptr<AstRawString> { self.name }

    #[inline]
    // DCHECK(assign_type == NAMED_SUPER_PROPERTY || assign_type == KEYED_SUPER_PROPERTY);
    pub unsafe fn super_property_args(&self) -> RegisterList { self.super_property_args }

    #[inline]
    // DCHECK(is_private_field);
    pub unsafe fn slot_index(&self) -> i32 { self.slot_index }

    #[inline]
    // DCHECK(is_private_field);
    pub unsafe fn depth(&self) -> i32 { self.depth }

    #[inline]
    pub unsafe fn new(
        assign_type: AssignType,
        expr: Ptr<Expression>,
        super_property_args: RegisterList,
        object: Register,
        key: Register,
        object_expr: Ptr<Expression>,
        name: Ptr<AstRawString>,
        is_private_field: bool,
        slot_index: i32,
        depth: i32,
    ) -> Self {
        Self {
            assign_type,
            expr,
            super_property_args,
            object,
            key,
            object_expr,
            name,
            is_private_field,
            slot_index,
            depth,
        }
    }
}

impl BytecodeGenerator {
    /// Check if hint2 is same or the subtype of hint1.
    #[inline]
    pub unsafe fn is_same_or_sub_type_hint(hint1: TypeHint, hint2: TypeHint) -> bool { hint1 == (hint1 | hint2) }

    #[inline]
    pub unsafe fn is_string_type_hint(hint: TypeHint) -> bool { Self::is_same_or_sub_type_hint(Self::STRING, hint) }

    #[inline]
    pub unsafe fn check_stack_overflow(&self) -> bool {
        if self.stack_overflow {
            return true;
        }
        if get_current_stack_position() < self.stack_limit {
            self.m().stack_overflow = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn has_stack_overflow(&self) -> bool { self.stack_overflow }

    #[inline]
    pub unsafe fn initialize_ast_visitor(&self, stack_limit: usize) {
        self.m().stack_limit = stack_limit;
        self.m().stack_overflow = false;
    }

    #[inline]
    pub unsafe fn set_stack_overflow(&self) { self.m().stack_overflow = true; }

    #[inline]
    pub unsafe fn visit(&self, node: Ptr<AstNode>) {
        if self.check_stack_overflow() {
            return;
        }
        self.visit_no_stack_overflow_check(node);
    }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(&self, node: Ptr<AstNode>) {
        match node.node_type() {
            AstNodeNodeType::VariableDeclaration => {
                self.impl_().visit_variable_declaration(node.cast());
            }
            AstNodeNodeType::FunctionDeclaration => {
                self.impl_().visit_function_declaration(node.cast());
            }
            AstNodeNodeType::DoWhileStatement => {
                self.impl_().visit_do_while_statement(node.cast());
            }
            AstNodeNodeType::WhileStatement => {
                self.impl_().visit_while_statement(node.cast());
            }
            AstNodeNodeType::ForStatement => {
                self.impl_().visit_for_statement(node.cast());
            }
            AstNodeNodeType::ForInStatement => {
                self.impl_().visit_for_in_statement(node.cast());
            }
            AstNodeNodeType::ForOfStatement => {
                self.impl_().visit_for_of_statement(node.cast());
            }
            AstNodeNodeType::Block => {
                self.impl_().visit_block(node.cast());
            }
            AstNodeNodeType::SwitchStatement => {
                self.impl_().visit_switch_statement(node.cast());
            }
            AstNodeNodeType::ExpressionStatement => {
                self.impl_().visit_expression_statement(node.cast());
            }
            AstNodeNodeType::EmptyStatement => {
                self.impl_().visit_empty_statement(node.cast());
            }
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                self.impl_().visit_sloppy_block_function_statement(node.cast());
            }
            AstNodeNodeType::IfStatement => {
                self.impl_().visit_if_statement(node.cast());
            }
            AstNodeNodeType::ContinueStatement => {
                self.impl_().visit_continue_statement(node.cast());
            }
            AstNodeNodeType::BreakStatement => {
                self.impl_().visit_break_statement(node.cast());
            }
            AstNodeNodeType::ReturnStatement => {
                self.impl_().visit_return_statement(node.cast());
            }
            AstNodeNodeType::WithStatement => {
                self.impl_().visit_with_statement(node.cast());
            }
            AstNodeNodeType::TryCatchStatement => {
                self.impl_().visit_try_catch_statement(node.cast());
            }
            AstNodeNodeType::TryFinallyStatement => {
                self.impl_().visit_try_finally_statement(node.cast());
            }
            AstNodeNodeType::DebuggerStatement => {
                self.impl_().visit_debugger_statement(node.cast());
            }
            AstNodeNodeType::InitializeClassMembersStatement => {
                self.impl_().visit_initialize_class_members_statement(node.cast());
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                self.impl_().visit_initialize_class_static_elements_statement(node.cast());
            }
            AstNodeNodeType::AutoAccessorGetterBody => {
                self.impl_().visit_auto_accessor_getter_body(node.cast());
            }
            AstNodeNodeType::AutoAccessorSetterBody => {
                self.impl_().visit_auto_accessor_setter_body(node.cast());
            }
            AstNodeNodeType::RegExpLiteral => {
                self.impl_().visit_regexp_literal(node.cast());
            }
            AstNodeNodeType::ObjectLiteral => {
                self.impl_().visit_object_literal(node.cast());
            }
            AstNodeNodeType::ArrayLiteral => {
                self.impl_().visit_array_literal(node.cast());
            }
            AstNodeNodeType::Assignment => {
                self.impl_().visit_assignment(node.cast());
            }
            AstNodeNodeType::Await => {
                self.impl_().visit_await(node.cast());
            }
            AstNodeNodeType::BinaryOperation => {
                self.impl_().visit_binary_operation(node.cast());
            }
            AstNodeNodeType::NaryOperation => {
                self.impl_().visit_nary_operation(node.cast());
            }
            AstNodeNodeType::Call => {
                self.impl_().visit_call(node.cast());
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                self.impl_().visit_super_call_forward_args(node.cast());
            }
            AstNodeNodeType::CallNew => {
                self.impl_().visit_call_new(node.cast());
            }
            AstNodeNodeType::CallRuntime => {
                self.impl_().visit_call_runtime(node.cast());
            }
            AstNodeNodeType::ClassLiteral => {
                self.impl_().visit_class_literal(node.cast());
            }
            AstNodeNodeType::CompareOperation => {
                self.impl_().visit_compare_operation(node.cast());
            }
            AstNodeNodeType::CompoundAssignment => {
                self.impl_().visit_compound_assignment(node.cast());
            }
            AstNodeNodeType::ConditionalChain => {
                self.impl_().visit_conditional_chain(node.cast());
            }
            AstNodeNodeType::Conditional => {
                self.impl_().visit_conditional(node.cast());
            }
            AstNodeNodeType::CountOperation => {
                self.impl_().visit_count_operation(node.cast());
            }
            AstNodeNodeType::EmptyParentheses => {
                self.impl_().visit_empty_parentheses(node.cast());
            }
            AstNodeNodeType::FunctionLiteral => {
                self.impl_().visit_function_literal(node.cast());
            }
            AstNodeNodeType::GetTemplateObject => {
                self.impl_().visit_get_template_object(node.cast());
            }
            AstNodeNodeType::ImportCallExpression => {
                self.impl_().visit_import_call_expression(node.cast());
            }
            AstNodeNodeType::Literal => {
                self.impl_().visit_literal(node.cast());
            }
            AstNodeNodeType::NativeFunctionLiteral => {
                self.impl_().visit_native_function_literal(node.cast());
            }
            AstNodeNodeType::OptionalChain => {
                self.impl_().visit_optional_chain(node.cast());
            }
            AstNodeNodeType::Property => {
                self.impl_().visit_property(node.cast());
            }
            AstNodeNodeType::Spread => {
                self.impl_().visit_spread(node.cast());
            }
            AstNodeNodeType::SuperCallReference => {
                self.impl_().visit_super_call_reference(node.cast());
            }
            AstNodeNodeType::SuperPropertyReference => {
                self.impl_().visit_super_property_reference(node.cast());
            }
            AstNodeNodeType::TemplateLiteral => {
                self.impl_().visit_template_literal(node.cast());
            }
            AstNodeNodeType::ThisExpression => {
                self.impl_().visit_this_expression(node.cast());
            }
            AstNodeNodeType::Throw => {
                self.impl_().visit_throw(node.cast());
            }
            AstNodeNodeType::UnaryOperation => {
                self.impl_().visit_unary_operation(node.cast());
            }
            AstNodeNodeType::VariableProxy => {
                self.impl_().visit_variable_proxy(node.cast());
            }
            AstNodeNodeType::Yield => {
                self.impl_().visit_yield(node.cast());
            }
            AstNodeNodeType::YieldStar => {
                self.impl_().visit_yield_star(node.cast());
            }
            AstNodeNodeType::FailureExpression => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn to_boolean_mode_from_type_hint(type_hint: TypeHint) -> ToBooleanMode {
        if type_hint == Self::BOOLEAN { ToBooleanMode::AlreadyBoolean } else { ToBooleanMode::ConvertToBoolean }
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<BytecodeArrayBuilder> { self.builder.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn closure_scope(&self) -> Ptr<DeclarationScope> { self.closure_scope }

    #[inline]
    pub unsafe fn info(&self) -> Ptr<UnoptimizedCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn ast_string_constants(&self) -> Ptr<AstStringConstants> { self.ast_string_constants }

    #[inline]
    pub unsafe fn current_scope(&self) -> Ptr<Scope> { self.current_scope }

    #[inline]
    pub unsafe fn set_current_scope(&self, scope: Ptr<Scope>) { self.m().current_scope = scope; }

    #[inline]
    pub unsafe fn execution_control(&self) -> Ptr<ControlScope> { self.execution_control }

    #[inline]
    pub unsafe fn set_execution_control(&self, scope: Ptr<ControlScope>) { self.m().execution_control = scope; }

    #[inline]
    pub unsafe fn execution_context(&self) -> Ptr<BytecodeGeneratorContextScope> { self.execution_context }

    #[inline]
    pub unsafe fn set_execution_context(&self, context: Ptr<BytecodeGeneratorContextScope>) {
        self.m().execution_context = context;
    }

    #[inline]
    pub unsafe fn set_execution_result(&self, execution_result: Ptr<ExpressionResultScope>) {
        self.m().execution_result = execution_result;
    }

    #[inline]
    pub unsafe fn execution_result(&self) -> Ptr<ExpressionResultScope> { self.execution_result }

    #[inline]
    pub unsafe fn register_allocator(&self) -> Ptr<BytecodeRegisterAllocator> {
        self.builder().register_allocator_mut()
    }

    #[inline]
    // DCHECK_NOT_NULL(top_level_builder);
    pub unsafe fn top_level_builder(&self) -> Ptr<TopLevelDeclarationsBuilder> { self.top_level_builder }

    #[inline]
    pub unsafe fn feedback_slot_cache(&self) -> Ptr<FeedbackSlotCache> { self.feedback_slot_cache }

    #[inline]
    pub unsafe fn catch_prediction(&self) -> CatchPrediction { self.catch_prediction }

    #[inline]
    pub unsafe fn set_catch_prediction(&self, value: CatchPrediction) { self.m().catch_prediction = value; }

    #[inline]
    pub unsafe fn current_loop_scope(&self) -> Ptr<BytecodeGeneratorLoopScope> { self.current_loop_scope }

    #[inline]
    pub unsafe fn set_current_loop_scope(&self, loop_scope: Ptr<BytecodeGeneratorLoopScope>) {
        self.m().current_loop_scope = loop_scope;
    }

    #[inline]
    pub unsafe fn current_for_in_scope(&self) -> Ptr<ForInScope> { self.current_for_in_scope }

    #[inline]
    pub unsafe fn set_current_for_in_scope(&self, for_in_scope: Ptr<ForInScope>) {
        self.m().current_for_in_scope = for_in_scope;
    }

    #[inline]
    pub unsafe fn current_disposables_stack(&self) -> Register {
        sbxcheck!(self.current_disposables_stack.is_valid(), c"current_disposables_stack_.is_valid()");
        self.current_disposables_stack
    }

    #[inline]
    pub unsafe fn set_current_disposables_stack(&self, disposables_stack: Register) {
        self.m().current_disposables_stack = disposables_stack;
    }
}

rt::derives!(BytecodeGenerator as AstVisitor<BytecodeGenerator>);

/// Scoped class tracking context objects created by the visitor. Represents
/// mutations of the context chain within the function body, allowing pushing and
/// popping of the current {context_register} during visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorContextScope {
    pub generator: Ptr<BytecodeGenerator>,
    pub scope: Ptr<Scope>,
    pub outer: Ptr<BytecodeGeneratorContextScope>,
    pub register: Register,
    pub depth: i32,
}

impl BytecodeGeneratorContextScope {
    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        scope: Ptr<Scope>,
        mut outer_context_reg: Register,
    ) {
        self.m().generator = generator;
        self.m().scope = scope;
        self.m().outer = self.generator.execution_context();
        self.m().register = Register::current_context();
        self.m().depth = 0;
        rt::dcheck!(scope.needs_context() || self.outer.is_null());
        if !self.outer.is_null() {
            self.m().depth = self.outer.depth.wrapping_add(1);
            // Push the outer context into a new context register.
            if !outer_context_reg.is_valid() {
                outer_context_reg = self.generator.register_allocator().new_register();
            }
            self.outer.set_register(outer_context_reg);
            self.generator.builder().push_context(outer_context_reg);
        }
        self.generator.set_execution_context(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.outer.is_null() {
            rt::dcheck!(self.register.index() == Register::current_context().index());
            self.generator.builder().pop_context(self.outer.reg());
            self.outer.set_register(self.register);
        }
        self.generator.set_execution_context(self.outer);
    }

    /// Returns the depth of the given |scope| for the current execution context.
    #[inline]
    pub unsafe fn context_chain_depth(&self, scope: Ptr<Scope>) -> i32 { self.scope.context_chain_length(scope) }

    /// Returns the execution context at |depth| in the current context chain if it
    /// is a function local execution context, otherwise returns nullptr.
    #[inline]
    pub unsafe fn previous(&self, depth: i32) -> Ptr<Self> {
        if depth > self.depth {
            return Ptr::null();
        }
        let mut previous = self.p();
        let mut i = depth;
        while i > 0 {
            previous = previous.outer;
            i -= 1;
        }
        previous
    }

    #[inline]
    pub unsafe fn reg(&self) -> Register { self.register }

    #[inline]
    pub unsafe fn set_register(&self, reg: Register) { self.m().register = reg; }
}

impl rt::Destroy for BytecodeGeneratorContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorContextScope) { BytecodeGeneratorContextScope::destroy(&*this) }
}

/// Scoped class for tracking control statements entered by the
/// visitor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScope {
    pub vptr: Ptr<rt::Table>,
    pub generator: Ptr<BytecodeGenerator>,
    pub outer: Ptr<ControlScope>,
    pub context: Ptr<BytecodeGeneratorContextScope>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlScopeCommand {
    CMD_BREAK,
    CMD_CONTINUE,
    CMD_RETURN,
    CMD_ASYNC_RETURN,
    CMD_RETHROW,
}

impl ControlScope {
    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>) {
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_VTABLE));
        self.m().generator = generator;
        self.m().outer = generator.execution_control();
        self.m().context = generator.execution_context();
        self.generator.set_execution_control(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_VTABLE));
        self.generator.set_execution_control(self.outer());
    }

    #[inline]
    pub unsafe fn break_(&self, stmt: Ptr<Statement>) {
        self.perform_command(ControlScopeCommand::CMD_BREAK, stmt, NO_SOURCE_POSITION);
    }

    #[inline]
    pub unsafe fn continue_(&self, stmt: Ptr<Statement>) {
        self.perform_command(ControlScopeCommand::CMD_CONTINUE, stmt, NO_SOURCE_POSITION);
    }

    #[inline]
    pub unsafe fn return_accumulator(&self, source_position: i32) {
        self.perform_command(ControlScopeCommand::CMD_RETURN, Ptr::null(), source_position);
    }

    #[inline]
    pub unsafe fn async_return_accumulator(&self, source_position: i32) {
        self.perform_command(ControlScopeCommand::CMD_ASYNC_RETURN, Ptr::null(), source_position);
    }
}

impl ControlScopeCommand {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::CMD_RETHROW as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ControlScope {
    #[inline]
    pub unsafe fn command_uses_accumulator(command: ControlScopeCommand) -> bool {
        !matches!(command, ControlScopeCommand::CMD_BREAK | ControlScopeCommand::CMD_CONTINUE)
    }

    #[inline(always)]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        ((*self.p().cast::<Ptr<ControlScopeVtable>>()).execute)(
            self.p().raw(),
            command as u32,
            statement.raw(),
            source_position,
        )
    }

    #[inline]
    pub unsafe fn generator(&self) -> Ptr<BytecodeGenerator> { self.generator }

    #[inline]
    pub unsafe fn outer(&self) -> Ptr<Self> { self.outer }

    #[inline]
    pub unsafe fn context(&self) -> Ptr<BytecodeGeneratorContextScope> { self.context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeVtable {
    pub execute: unsafe fn(*mut ControlScope, u32, *mut Statement, i32) -> bool,
}

pub static CONTROL_SCOPE_VTABLE: rt::Const<(rt::VTable<ControlScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlScopeVtable { execute: |p0, p1, p2, p3| rt::pure_virtual() },
},));

/// Helper class for a try-finally control scope. It can record intercepted
/// control-flow commands that cause entry into a finally-block, and re-apply
/// them after again leaving that block. Special tokens are used to identify
/// paths going through the finally-block to dispatch after leaving the block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCommands {
    pub generator: Ptr<BytecodeGenerator>,
    pub deferred: ZoneVector<DeferredCommandsEntry>,
    pub token_register: Register,
    pub result_register: Register,
    pub message_register: Register,
    /// Tokens for commands that don't need a statement.
    pub return_token: i32,
    pub async_return_token: i32,
    /// Whether a fallthrough is possible.
    pub fallthrough_from_try_block_needed: bool,
}

/// One recorded control-flow command.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCommandsEntry {
    /// The command type being applied on this path.
    pub command: ControlScopeCommand,
    /// The target statement for the command or {nullptr}.
    pub statement: Ptr<Statement>,
    /// A token identifying this particular path.
    pub token: i32,
}

impl DeferredCommands {
    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        token_register: Register,
        result_register: Register,
        message_register: Register,
    ) {
        self.m().generator = generator;
        self.m().deferred = ZoneVector::<DeferredCommandsEntry>::new(generator.zone());
        self.m().token_register = token_register;
        self.m().result_register = result_register;
        self.m().message_register = message_register;
        self.m().return_token = -1;
        self.m().async_return_token = -1;
        self.m().fallthrough_from_try_block_needed = false;
        // There's always a rethrow path.
        // TODO(leszeks): We could decouple deferred index and token to allow us
        // to still push this lazily.
        const { assert!(TryFinallyContinuationToken::RethrowToken as i32 == 0) };
        self.deferred.push_back(Ptr::to(&mut DeferredCommandsEntry {
            command: ControlScopeCommand::CMD_RETHROW,
            statement: Ptr::null(),
            token: TryFinallyContinuationToken::RethrowToken as i32,
        }));
    }

    /// Records a control-flow command while entering the finally-block. This also
    /// generates a new dispatch token that identifies one particular path. This
    /// expects the result to be in the accumulator.
    #[inline]
    pub unsafe fn record_command(&self, command: ControlScopeCommand, statement: Ptr<Statement>) {
        let token = self.get_token_for_command(command, statement);
        // DCHECK_LT(token, deferred.size());
        // DCHECK_EQ(deferred[token].command, command);
        // DCHECK_EQ(deferred[token].statement, statement);
        // DCHECK_EQ(deferred[token].token, token);
        if ControlScope::command_uses_accumulator(command) {
            self.builder().store_accumulator_in_register(self.result_register);
        }
        self.builder().load_literal(Smi::from_int(token));
        self.builder().store_accumulator_in_register(self.token_register);
        if !ControlScope::command_uses_accumulator(command) {
            // If we're not saving the accumulator in the result register, shove a
            // harmless value there instead so that it is still considered "killed" in
            // the liveness analysis. Normally we would LdaUndefined first, but the
            // Smi token value is just as good, and by reusing it we save a bytecode.
            self.builder().store_accumulator_in_register(self.result_register);
        }
        if matches!(command, ControlScopeCommand::CMD_RETHROW) {
            // Clear message object as we enter the catch block. It will be restored
            // if we rethrow.
            self.builder().load_the_hole().set_pending_message().store_accumulator_in_register(self.message_register);
        }
    }

    /// Records the dispatch token to be used to identify the re-throw path when
    /// the finally-block has been entered through the exception handler. This
    /// expects the exception to be in the accumulator.
    #[inline]
    pub unsafe fn record_handler_re_throw_path(&self) {
        // The accumulator contains the exception object.
        self.record_command(ControlScopeCommand::CMD_RETHROW, Ptr::null());
    }

    /// Records the dispatch token to be used to identify the implicit fall-through
    /// path at the end of a try-block into the corresponding finally-block.
    #[inline]
    pub unsafe fn record_fall_through_path(&self) {
        self.m().fallthrough_from_try_block_needed = true;
        self.builder().load_literal(Smi::from_int(TryFinallyContinuationToken::FallthroughToken as i32));
        self.builder().store_accumulator_in_register(self.token_register);
        // Since we're not saving the accumulator in the result register, shove a
        // harmless value there instead so that it is still considered "killed" in
        // the liveness analysis. Normally we would LdaUndefined first, but the Smi
        // token value is just as good, and by reusing it we save a bytecode.
        self.builder().store_accumulator_in_register(self.result_register);
    }

    #[inline]
    pub unsafe fn apply_deferred_command(&self, entry: Ptr<DeferredCommandsEntry>) {
        if matches!(entry.command, ControlScopeCommand::CMD_RETHROW) {
            // Pending message object is restored on exit.
            self.builder().load_accumulator_with_register(self.message_register).set_pending_message();
        }
        if ControlScope::command_uses_accumulator(entry.command) {
            self.builder().load_accumulator_with_register(self.result_register);
        }
        self.execution_control().perform_command(entry.command, entry.statement, NO_SOURCE_POSITION);
    }

    /// Applies all recorded control-flow commands after the finally-block again.
    /// This generates a dynamic dispatch on the token from the entry point.
    #[inline]
    pub unsafe fn apply_deferred_commands(&self) {
        if self.deferred.empty() || self.builder().remainder_of_block_is_dead() {
            return;
        }
        let mut fall_through_from_try_block = BytecodeLabel::new();
        if self.deferred.size() == 1 {
            // For a single entry, just jump to the fallthrough if we don't match the
            // entry token.
            let entry = self.deferred.index_mut(0);
            if self.fallthrough_from_try_block_needed {
                self.builder()
                    .load_literal(Smi::from_int(entry.token))
                    .compare_reference(self.token_register)
                    .jump_if_false(ToBooleanMode::AlreadyBoolean, fall_through_from_try_block.p());
            }
            self.apply_deferred_command(entry);
        } else {
            // For multiple entries, build a jump table and switch on the token,
            // jumping to the fallthrough if none of them match.
            //
            // If fallthrough from the try block is not needed, generate a jump table
            // with one (1) fewer entries and reuse the fallthrough path for the final
            // entry.
            let jump_table_base_value: i32 = if self.fallthrough_from_try_block_needed { 0 } else { 1 };
            let jump_table_size = (self.deferred.size() as i32).wrapping_sub(jump_table_base_value);
            if jump_table_size == 1 {
                // DCHECK_EQ(2, deferred.size());
                let mut fall_through_to_final_entry = BytecodeLabel::new();
                let first_entry = self.deferred.index_mut(0);
                let final_entry = self.deferred.index_mut(1);
                self.builder()
                    .load_literal(Smi::from_int(first_entry.token))
                    .compare_reference(self.token_register)
                    .jump_if_false(ToBooleanMode::AlreadyBoolean, fall_through_to_final_entry.p());
                self.apply_deferred_command(first_entry);
                self.builder().bind(fall_through_to_final_entry.p());
                self.apply_deferred_command(final_entry);
            } else {
                let jump_table = self.builder().allocate_jump_table(jump_table_size, jump_table_base_value);
                self.builder()
                    .load_accumulator_with_register(self.token_register)
                    .switch_on_smi_no_feedback(jump_table);
                let first_entry = self.deferred.front_mut();
                if self.fallthrough_from_try_block_needed {
                    self.builder().jump(fall_through_from_try_block.p());
                    self.builder().bind_bytecode_jump_table(jump_table, first_entry.token);
                }
                self.apply_deferred_command(first_entry);
                let range = iterate_without_first(self.deferred.p());
                for entry in rt::each(range.begin_2(), range.end_2()) {
                    self.builder().bind_bytecode_jump_table(jump_table, entry.token);
                    self.apply_deferred_command(entry);
                }
            }
        }
        if self.fallthrough_from_try_block_needed {
            self.builder().bind(fall_through_from_try_block.p());
        }
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<BytecodeArrayBuilder> { self.generator.builder() }

    #[inline]
    pub unsafe fn execution_control(&self) -> Ptr<ControlScope> { self.generator.execution_control() }

    #[inline]
    pub unsafe fn get_token_for_command(&self, command: ControlScopeCommand, statement: Ptr<Statement>) -> i32 {
        match command {
            ControlScopeCommand::CMD_RETURN => self.get_return_token(),
            ControlScopeCommand::CMD_ASYNC_RETURN => self.get_async_return_token(),
            ControlScopeCommand::CMD_RETHROW => TryFinallyContinuationToken::RethrowToken as i32,
            _ => {
                // TODO(leszeks): We could also search for entries with the same
                // command and statement.
                self.get_new_token_for_command(command, statement)
            }
        }
    }

    #[inline]
    pub unsafe fn get_return_token(&self) -> i32 {
        if self.return_token == -1 {
            self.m().return_token = self.get_new_token_for_command(ControlScopeCommand::CMD_RETURN, Ptr::null());
        }
        self.return_token
    }

    #[inline]
    pub unsafe fn get_async_return_token(&self) -> i32 {
        if self.async_return_token == -1 {
            self.m().async_return_token =
                self.get_new_token_for_command(ControlScopeCommand::CMD_ASYNC_RETURN, Ptr::null());
        }
        self.async_return_token
    }

    #[inline]
    pub unsafe fn get_new_token_for_command(&self, command: ControlScopeCommand, statement: Ptr<Statement>) -> i32 {
        let token = self.deferred.size() as i32;
        self.deferred.push_back(Ptr::to(&mut DeferredCommandsEntry { command, statement, token }));
        token
    }
}

/// Scoped class for dealing with control flow reaching the function level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTopLevel {
    pub base: ControlScope,
}

rt::derives!(ControlScopeForTopLevel, base: ControlScope);

impl ControlScopeForTopLevel {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_TOP_LEVEL_VTABLE));
    }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        match command {
            // We should never see break/continue in top-level.
            ControlScopeCommand::CMD_BREAK | ControlScopeCommand::CMD_CONTINUE => unreachable!(),
            ControlScopeCommand::CMD_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                self.generator().build_return(source_position);
                true
            }
            ControlScopeCommand::CMD_ASYNC_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                self.generator().build_async_return(source_position);
                true
            }
            ControlScopeCommand::CMD_RETHROW => {
                // No need to pop contexts, execution leaves the method body.
                self.generator().build_re_throw();
                true
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTopLevelVtable {
    pub execute: unsafe fn(*mut ControlScopeForTopLevel, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForTopLevel {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForTopLevel) { ControlScopeForTopLevel::destroy(&*this) }
}

pub static CONTROL_SCOPE_FOR_TOP_LEVEL_VTABLE: rt::Const<(rt::VTable<ControlScopeForTopLevelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlScopeForTopLevelVtable {
            execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
        },
    },));

/// Scoped class to help elide hole checks within a conditionally executed basic
/// block. Each conditionally executed basic block must have a scope to emit
/// hole checks correctly.
///
/// The duration of the scope must correspond to a basic block. Numbered
/// Variables (see Variable::HoleCheckBitmap) are remembered in the bitmap when
/// the first hole check is emitted. Subsequent hole checks are elided.
///
/// On scope exit, the hole check state at construction time is restored.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleCheckElisionScope {
    pub bitmap: Ptr<usize>,
    pub prev_bitmap_value: usize,
}

impl HoleCheckElisionScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: Ptr<BytecodeGenerator>) -> Self {
        Self::from_usize(bytecode_generator.hole_check_bitmap.p())
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.bitmap.m() = self.prev_bitmap_value; }

    #[inline]
    pub unsafe fn from_usize(bitmap: Ptr<usize>) -> Self { Self { bitmap, prev_bitmap_value: *bitmap } }
}

impl rt::Destroy for HoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HoleCheckElisionScope) { HoleCheckElisionScope::destroy(&*this) }
}

rt::forward!(HoleCheckElisionScope as NewWithZone<Ptr<BytecodeGenerator>, false, (), (), (), false>: new(bytecode_generator: Ptr<BytecodeGenerator>) -> Self = Self::new);

/// Scoped class to help elide hole checks within control flow that branch and
/// merge.
///
/// Each such control flow construct (e.g., if-else, ternary expressions) must
/// have a scope to emit hole checks correctly. Additionally, each branch must
/// have a Branch.
///
/// The Merge or merge_if method must be called to merge variables that have been
/// hole-checked along every branch are marked as no longer needing a hole check.
///
/// Example:
///
///   HoleCheckElisionMergeScope merge_elider(this);
///   {
///      HoleCheckElisionMergeScope::Branch branch_elider(merge_elider);
///      Visit(then_branch);
///   }
///   {
///      HoleCheckElisionMergeScope::Branch branch_elider(merge_elider);
///      Visit(else_branch);
///   }
///   merge_elider.Merge();
///
/// Conversely, it is incorrect to use this class for control flow constructs
/// that do not merge (e.g., if without else). HoleCheckElisionScope should be
/// used for those cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleCheckElisionMergeScope {
    pub bitmap: Ptr<usize>,
    pub merge_value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleCheckElisionMergeScopeBranch {
    pub base: HoleCheckElisionScope,
    pub merge_into_bitmap: Ptr<usize>,
}

rt::derives!(HoleCheckElisionMergeScopeBranch, base: HoleCheckElisionScope);

impl HoleCheckElisionMergeScopeBranch {
    #[inline]
    pub unsafe fn new(merge_into: Ptr<HoleCheckElisionMergeScope>) -> Self {
        Self {
            base: HoleCheckElisionScope::from_usize(merge_into.bitmap),
            merge_into_bitmap: merge_into.merge_value.p(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.merge_into_bitmap.m() &= *self.bitmap;
        HoleCheckElisionScope::destroy(self);
    }
}

impl rt::Destroy for HoleCheckElisionMergeScopeBranch {
    #[inline(always)]
    unsafe fn destroy(this: *mut HoleCheckElisionMergeScopeBranch) { HoleCheckElisionMergeScopeBranch::destroy(&*this) }
}

impl HoleCheckElisionMergeScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: Ptr<BytecodeGenerator>) -> Self {
        Self { bitmap: bytecode_generator.hole_check_bitmap.p(), merge_value: usize::MAX }
    }

    #[inline]
    pub unsafe fn merge_branch(&self, generator: Ptr<BytecodeGenerator>) {
        self.m().merge_value &= generator.hole_check_bitmap;
    }

    #[inline]
    pub unsafe fn merge(&self) {
        rt::dcheck!(usize::MAX != self.merge_value);
        *self.bitmap.m() = self.merge_value;
    }

    #[inline]
    pub unsafe fn merge_if(&self, cond: bool) {
        if cond {
            self.merge();
        }
    }
}

/// Scoped class for enabling break inside blocks and switch blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForBreakable {
    pub base: ControlScope,
    pub statement: Ptr<Statement>,
    pub control_builder: Ptr<BreakableControlFlowBuilder>,
    pub merge_elider: HoleCheckElisionMergeScope,
}

rt::derives!(ControlScopeForBreakable, base: ControlScope);

impl ControlScopeForBreakable {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        statement: Ptr<BreakableStatement>,
        control_builder: Ptr<BreakableControlFlowBuilder>,
    ) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_BREAKABLE_VTABLE));
        self.m().statement = statement.cast();
        self.m().control_builder = control_builder;
        self.m().merge_elider = HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(&self) -> Ptr<HoleCheckElisionMergeScope> { self.merge_elider.p() }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        if statement != self.statement {
            return false;
        }
        match command {
            ControlScopeCommand::CMD_BREAK => {
                self.merge_elider.merge_branch(self.generator());
                self.pop_context_to_expected_depth();
                self.control_builder.break_();
                return true;
            }
            ControlScopeCommand::CMD_CONTINUE
            | ControlScopeCommand::CMD_RETURN
            | ControlScopeCommand::CMD_ASYNC_RETURN
            | ControlScopeCommand::CMD_RETHROW => {}
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForBreakableVtable {
    pub execute: unsafe fn(*mut ControlScopeForBreakable, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForBreakable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForBreakable) { ControlScopeForBreakable::destroy(&*this) }
}

pub static CONTROL_SCOPE_FOR_BREAKABLE_VTABLE: rt::Const<(rt::VTable<ControlScopeForBreakableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlScopeForBreakableVtable {
            execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
        },
    },));

/// Scoped class for enabling 'break' and 'continue' in iteration
/// constructs, e.g. do...while, while..., for...
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForIteration {
    pub base: ControlScope,
    pub statement: Ptr<Statement>,
    pub loop_builder: Ptr<LoopBuilder>,
    pub merge_elider: HoleCheckElisionMergeScope,
}

rt::derives!(ControlScopeForIteration, base: ControlScope);

impl ControlScopeForIteration {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        statement: Ptr<IterationStatement>,
        loop_builder: Ptr<LoopBuilder>,
    ) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_ITERATION_VTABLE));
        self.m().statement = statement.base.base.p();
        self.m().loop_builder = loop_builder;
        self.m().merge_elider = HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(&self) -> Ptr<HoleCheckElisionMergeScope> { self.merge_elider.p() }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        if statement != self.statement {
            return false;
        }
        match command {
            ControlScopeCommand::CMD_BREAK => {
                self.pop_context_to_expected_depth();
                self.loop_builder.break_();
                return true;
            }
            ControlScopeCommand::CMD_CONTINUE => {
                self.merge_elider.merge_branch(self.generator());
                self.pop_context_to_expected_depth();
                self.loop_builder.continue_();
                return true;
            }
            ControlScopeCommand::CMD_RETURN
            | ControlScopeCommand::CMD_ASYNC_RETURN
            | ControlScopeCommand::CMD_RETHROW => {}
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForIterationVtable {
    pub execute: unsafe fn(*mut ControlScopeForIteration, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForIteration {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForIteration) { ControlScopeForIteration::destroy(&*this) }
}

pub static CONTROL_SCOPE_FOR_ITERATION_VTABLE: rt::Const<(rt::VTable<ControlScopeForIterationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlScopeForIterationVtable {
            execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
        },
    },));

/// Scoped class for enabling 'throw' in try-catch constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryCatch {
    pub base: ControlScope,
}

rt::derives!(ControlScopeForTryCatch, base: ControlScope);

impl ControlScopeForTryCatch {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>, try_catch_builder: Ptr<TryCatchBuilder>) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_TRY_CATCH_VTABLE));
    }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        match command {
            ControlScopeCommand::CMD_BREAK
            | ControlScopeCommand::CMD_CONTINUE
            | ControlScopeCommand::CMD_RETURN
            | ControlScopeCommand::CMD_ASYNC_RETURN => {}
            ControlScopeCommand::CMD_RETHROW => {
                // No need to pop contexts, execution re-enters the method body via the
                // stack unwinding mechanism which itself restores contexts correctly.
                self.generator().build_re_throw();
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryCatchVtable {
    pub execute: unsafe fn(*mut ControlScopeForTryCatch, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForTryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForTryCatch) { ControlScopeForTryCatch::destroy(&*this) }
}

pub static CONTROL_SCOPE_FOR_TRY_CATCH_VTABLE: rt::Const<(rt::VTable<ControlScopeForTryCatchVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlScopeForTryCatchVtable {
            execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
        },
    },));

/// Scoped class for enabling control flow through try-finally constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryFinally {
    pub base: ControlScope,
    pub try_finally_builder: Ptr<TryFinallyBuilder>,
    pub commands: Ptr<DeferredCommands>,
}

rt::derives!(ControlScopeForTryFinally, base: ControlScope);

impl ControlScopeForTryFinally {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        try_finally_builder: Ptr<TryFinallyBuilder>,
        commands: Ptr<DeferredCommands>,
    ) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_TRY_FINALLY_VTABLE));
        self.m().try_finally_builder = try_finally_builder;
        self.m().commands = commands;
    }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        match command {
            ControlScopeCommand::CMD_BREAK
            | ControlScopeCommand::CMD_CONTINUE
            | ControlScopeCommand::CMD_RETURN
            | ControlScopeCommand::CMD_ASYNC_RETURN
            | ControlScopeCommand::CMD_RETHROW => {
                self.pop_context_to_expected_depth();
                // We don't record source_position here since we don't generate return
                // bytecode right here and will generate it later as part of finally
                // block. Each return bytecode generated in finally block will get own
                // return source position from corresponded return statement or we'll
                // use end of function if no return statement is presented.
                self.commands.record_command(command, statement);
                self.try_finally_builder.leave_try();
                true
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryFinallyVtable {
    pub execute: unsafe fn(*mut ControlScopeForTryFinally, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForTryFinally {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForTryFinally) { ControlScopeForTryFinally::destroy(&*this) }
}

pub static CONTROL_SCOPE_FOR_TRY_FINALLY_VTABLE: rt::Const<(rt::VTable<ControlScopeForTryFinallyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ControlScopeForTryFinallyVtable {
            execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
        },
    },));

/// Scoped class for collecting 'return' statements in a derived constructor.
/// Derived constructors can only return undefined or objects, and this check
/// must occur right before return (e.g., after `finally` blocks execute).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForDerivedConstructor {
    pub base: ControlScope,
    pub result_register: Register,
    pub check_return_value_labels: Ptr<BytecodeLabels>,
}

rt::derives!(ControlScopeForDerivedConstructor, base: ControlScope);

impl ControlScopeForDerivedConstructor {
    #[inline]
    pub unsafe fn destroy(&self) { ControlScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        result_register: Register,
        check_return_value_labels: Ptr<BytecodeLabels>,
    ) {
        ControlScope::construct(self, generator);
        self.m().vptr = Ptr::new(rt::table!(CONTROL_SCOPE_FOR_DERIVED_CONSTRUCTOR_VTABLE));
        self.m().result_register = result_register;
        self.m().check_return_value_labels = check_return_value_labels;
    }

    #[inline]
    pub unsafe fn execute(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) -> bool {
        // Constructors are never async.
        rt::dcheck!(!matches!(command, ControlScopeCommand::CMD_ASYNC_RETURN));
        if matches!(command, ControlScopeCommand::CMD_RETURN) {
            self.pop_context_to_expected_depth();
            self.generator().builder().set_statement_position_i32(source_position, true);
            self.generator().builder().store_accumulator_in_register(self.result_register);
            self.generator().builder().jump(self.check_return_value_labels.make());
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForDerivedConstructorVtable {
    pub execute: unsafe fn(*mut ControlScopeForDerivedConstructor, u32, *mut Statement, i32) -> bool,
}

impl rt::Destroy for ControlScopeForDerivedConstructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ControlScopeForDerivedConstructor) {
        ControlScopeForDerivedConstructor::destroy(&*this)
    }
}

pub static CONTROL_SCOPE_FOR_DERIVED_CONSTRUCTOR_VTABLE: rt::Const<(
    rt::VTable<ControlScopeForDerivedConstructorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ControlScopeForDerivedConstructorVtable {
        execute: |p0, p1, p2, p3| unsafe { (*p0).execute(ControlScopeCommand::from_raw(p1), Ptr::new(p2), p3) },
    },
},));

/// Allocate and fetch the coverage indices tracking NaryLogical Expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryCodeCoverageSlots {
    pub generator: Ptr<BytecodeGenerator>,
    pub coverage_slots: vector<i32, allocator<i32>>,
}

impl NaryCodeCoverageSlots {
    #[inline]
    pub unsafe fn destroy(&self) { self.coverage_slots.destroy(); }

    #[inline]
    pub unsafe fn new(generator: Ptr<BytecodeGenerator>, expr: Ptr<NaryOperation>) -> Self {
        let this = Self { generator, coverage_slots: vector::new() };
        if this.generator.block_coverage_builder.is_null() {
            return this;
        }
        let mut i: usize = 0;
        while i < expr.subsequent_length() {
            this.coverage_slots.push_back_move(this.generator.allocate_nary_block_coverage_slot_if_enabled(expr, i));
            i += 1;
        }
        this
    }

    #[inline]
    pub unsafe fn get_slot_for(&self, subsequent_expr_index: usize) -> i32 {
        if self.generator.block_coverage_builder.is_null() {
            return BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT;
        }
        // DCHECK(coverage_slots.size() > subsequent_expr_index);
        *self.coverage_slots.index(subsequent_expr_index)
    }
}

impl rt::Destroy for NaryCodeCoverageSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut NaryCodeCoverageSlots) { NaryCodeCoverageSlots::destroy(&*this) }
}

impl ControlScope {
    pub unsafe fn perform_command(
        &self,
        command: ControlScopeCommand,
        statement: Ptr<Statement>,
        source_position: i32,
    ) {
        let mut current = self.p();
        loop {
            if current.execute(command, statement, source_position) {
                return;
            }
            current = current.outer();
            if current.is_null() {
                break;
            }
        }
        unreachable!()
    }

    /// Helper to pop the context chain to a depth expected by this control scope.
    /// Note that it is the responsibility of each individual {Execute} method to
    /// trigger this when commands are handled and control-flow continues locally.
    pub unsafe fn pop_context_to_expected_depth(&self) {
        // Pop context to the expected depth. Note that this can in fact pop multiple
        // contexts at once because the {pop_context} bytecode takes a saved register.
        if self.generator().execution_context() != self.context() {
            self.generator().builder().pop_context(self.context().reg());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationScope {
    pub generator: Ptr<BytecodeGenerator>,
    pub outer_next_register_index: i32,
}

impl RegisterAllocationScope {
    #[inline]
    pub unsafe fn new(generator: Ptr<BytecodeGenerator>) -> Self {
        Self { generator, outer_next_register_index: generator.register_allocator().next_register_index() }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generator.register_allocator().release_registers(self.outer_next_register_index);
    }

    #[inline]
    pub unsafe fn generator(&self) -> Ptr<BytecodeGenerator> { self.generator }
}

impl rt::Destroy for RegisterAllocationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterAllocationScope) { RegisterAllocationScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccumulatorPreservingScope {
    pub generator: Ptr<BytecodeGenerator>,
    pub saved_accumulator_register: Register,
}

impl AccumulatorPreservingScope {
    #[inline]
    pub unsafe fn new(generator: Ptr<BytecodeGenerator>, mode: AccumulatorPreservingMode) -> Self {
        let mut this = Self { generator, saved_accumulator_register: Register::new(Register::INVALID_INDEX) };
        if matches!(mode, AccumulatorPreservingMode::Preserve) {
            this.saved_accumulator_register = this.generator.register_allocator().new_register();
            this.generator.builder().store_accumulator_in_register(this.saved_accumulator_register);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.saved_accumulator_register.is_valid() {
            self.generator.builder().load_accumulator_with_register(self.saved_accumulator_register);
        }
    }
}

impl rt::Destroy for AccumulatorPreservingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulatorPreservingScope) { AccumulatorPreservingScope::destroy(&*this) }
}

/// Scoped base class for determining how the result of an expression will be
/// used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionResultScope {
    pub outer: Ptr<ExpressionResultScope>,
    pub allocator: RegisterAllocationScope,
    pub kind: ExpressionResultScopeKind,
    pub type_hint: TypeHint,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpressionResultScopeKind {
    /// Evaluated for its side effects.
    Effect,
    /// Evaluated for its value (and side effects).
    Value,
    ValueAsPropertyKey,
    /// Evaluated for control flow (and side effects).
    Test,
}

impl ExpressionResultScope {
    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>, kind: ExpressionResultScopeKind) {
        self.m().outer = generator.execution_result();
        self.m().allocator = RegisterAllocationScope::new(generator);
        self.m().kind = kind;
        self.m().type_hint = BytecodeGenerator::UNKNOWN;
        generator.set_execution_result(self.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocator.generator().set_execution_result(self.outer);
        self.allocator.destroy();
    }

    #[inline]
    pub unsafe fn is_effect(&self) -> bool { matches!(self.kind, ExpressionResultScopeKind::Effect) }

    #[inline]
    pub unsafe fn is_value_as_property_key(&self) -> bool {
        matches!(self.kind, ExpressionResultScopeKind::ValueAsPropertyKey)
    }

    #[inline]
    pub unsafe fn is_test(&self) -> bool { matches!(self.kind, ExpressionResultScopeKind::Test) }

    #[inline]
    // DCHECK(is_test());
    pub unsafe fn as_test(&self) -> Ptr<TestResultScope> { self.p().cast() }

    /// Specify expression always returns a Boolean result value.
    #[inline]
    pub unsafe fn set_result_is_boolean(&self) {
        rt::dcheck!(self.type_hint == BytecodeGenerator::UNKNOWN);
        self.m().type_hint = BytecodeGenerator::BOOLEAN;
    }

    #[inline]
    pub unsafe fn set_result_is_string(&self) {
        rt::dcheck!(self.type_hint == BytecodeGenerator::UNKNOWN);
        self.m().type_hint = BytecodeGenerator::STRING;
    }

    #[inline]
    pub unsafe fn set_result_is_internalized_string(&self) {
        rt::dcheck!(self.type_hint == BytecodeGenerator::UNKNOWN);
        self.m().type_hint = BytecodeGenerator::INTERNALIZED_STRING;
    }

    #[inline]
    pub unsafe fn type_hint(&self) -> TypeHint { self.type_hint }
}

/// Scoped class used when the result of the current expression is not
/// expected to produce a result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectResultScope {
    pub base: ExpressionResultScope,
}

rt::derives!(EffectResultScope, base: ExpressionResultScope);

impl EffectResultScope {
    #[inline]
    pub unsafe fn destroy(&self) { ExpressionResultScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>) {
        ExpressionResultScope::construct(self, generator, ExpressionResultScopeKind::Effect);
    }
}

impl rt::Destroy for EffectResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EffectResultScope) { EffectResultScope::destroy(&*this) }
}

/// Scoped class used when the result of the current expression to be
/// evaluated should go into the interpreter's accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueResultScope {
    pub base: ExpressionResultScope,
}

rt::derives!(ValueResultScope, base: ExpressionResultScope);

impl ValueResultScope {
    #[inline]
    pub unsafe fn destroy(&self) { ExpressionResultScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>) {
        self.construct_with_kind(generator, ExpressionResultScopeKind::Value);
    }

    #[inline]
    pub unsafe fn construct_with_kind(&self, generator: Ptr<BytecodeGenerator>, kind: ExpressionResultScopeKind) {
        ExpressionResultScope::construct(self, generator, kind);
        rt::dcheck!(matches!(kind, ExpressionResultScopeKind::Value | ExpressionResultScopeKind::ValueAsPropertyKey));
    }
}

impl rt::Destroy for ValueResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueResultScope) { ValueResultScope::destroy(&*this) }
}

/// Scoped class used when the result of the current expression to be
/// evaluated is only tested with jumps to two branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResultScope {
    pub outer: Ptr<ExpressionResultScope>,
    pub allocator: RegisterAllocationScope,
    pub kind: ExpressionResultScopeKind,
    pub type_hint: TypeHint,
    pub result_consumed_by_test: bool,
    pub fallthrough: TestFallthrough,
    pub then_labels: Ptr<BytecodeLabels>,
    pub else_labels: Ptr<BytecodeLabels>,
}

impl TestResultScope {
    #[inline]
    pub unsafe fn destroy(&self) { ExpressionResultScope::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        generator: Ptr<BytecodeGenerator>,
        then_labels: Ptr<BytecodeLabels>,
        else_labels: Ptr<BytecodeLabels>,
        fallthrough: TestFallthrough,
    ) {
        ExpressionResultScope::construct(self, generator, ExpressionResultScopeKind::Test);
        self.m().result_consumed_by_test = false;
        self.m().fallthrough = fallthrough;
        self.m().then_labels = then_labels;
        self.m().else_labels = else_labels;
    }

    /// Used when code special cases for TestResultScope and consumes any
    /// possible value by testing and jumping to a then/else label.
    #[inline]
    pub unsafe fn set_result_consumed_by_test(&self) { self.m().result_consumed_by_test = true; }

    #[inline]
    pub unsafe fn result_consumed_by_test(&self) -> bool { self.result_consumed_by_test }

    /// Inverts the control flow of the operation, swapping the then and else
    /// labels and the fallthrough.
    #[inline]
    pub unsafe fn invert_control_flow(&self) {
        swap_mut(self.then_labels.p(), self.else_labels.p());
        self.m().fallthrough = self.inverted_fallthrough();
    }

    #[inline]
    pub unsafe fn new_then_label(&self) -> Ptr<BytecodeLabel> { self.then_labels.make() }

    #[inline]
    pub unsafe fn new_else_label(&self) -> Ptr<BytecodeLabel> { self.else_labels.make() }

    #[inline]
    pub unsafe fn then_labels(&self) -> Ptr<BytecodeLabels> { self.then_labels }

    #[inline]
    pub unsafe fn else_labels(&self) -> Ptr<BytecodeLabels> { self.else_labels }

    #[inline]
    pub unsafe fn fallthrough(&self) -> TestFallthrough { self.fallthrough }

    #[inline]
    pub unsafe fn inverted_fallthrough(&self) -> TestFallthrough {
        match self.fallthrough {
            TestFallthrough::Then => TestFallthrough::Else,
            TestFallthrough::Else => TestFallthrough::Then,
            _ => TestFallthrough::None,
        }
    }
}

impl rt::Destroy for TestResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestResultScope) { TestResultScope::destroy(&*this) }
}

rt::derives!(TestResultScope as ExpressionResultScope);

/// Used to build a list of toplevel declaration data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelDeclarationsBuilder {
    pub global_variable_declaration_size: i32,
    pub global_function_declaration_size: i32,
    pub module_variable_declaration_size: i32,
    pub module_function_declaration_size: i32,
    pub constant_pool_entry: usize,
    pub entry_slots: i32,
    pub has_constant_pool_entry: bool,
    pub processed: bool,
}

impl TopLevelDeclarationsBuilder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            global_variable_declaration_size: 1,
            global_function_declaration_size: 2,
            module_variable_declaration_size: 1,
            module_function_declaration_size: 3,
            constant_pool_entry: 0,
            entry_slots: 0,
            has_constant_pool_entry: false,
            processed: false,
        }
    }

    #[inline]
    pub unsafe fn allocate_declarations_isolate(
        &self,
        info: Ptr<UnoptimizedCompilationInfo>,
        generator: Ptr<BytecodeGenerator>,
        script: Handle_2<Script>,
        isolate: Ptr<Isolate>,
    ) -> Handle_2<FixedArray> {
        // DCHECK(has_constant_pool_entry);
        let data =
            isolate.factory().new_fixed_array(self.entry_slots as u32, AllocationType::Old, AllocationHint::new());
        let mut array_index: u32 = 0;
        if info.scope().is_module_scope() {
            let range = info.scope().declarations();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                'next: {
                    let decl = *begin.deref();
                    let var = decl.var();
                    if !var.is_used() {
                        break 'next;
                    }
                    if !matches!(var.location(), VariableLocation::MODULE) {
                        break 'next;
                    }
                    if decl.is_function_declaration() {
                        let f = decl.cast::<FunctionDeclaration>().fun();
                        let sfi =
                            Compiler::get_shared_function_info_isolate(f, DirectHandle::from_handle(script), isolate);
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle_2::new();
                        }
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = generator.get_new_closure_slot(f);
                        data.set(array_index, Smi::from_int(literal_index));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK(var->is_export());
                        data.set(array_index, Smi::from_int(var.index()));
                        array_index = array_index.wrapping_add(1);
                    // DCHECK_EQ(start + kModuleFunctionDeclarationSize, array_index);
                    } else if var.is_export() && var.binding_needs_init() {
                        data.set(array_index, Smi::from_int(var.index()));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK_EQ(start + kModuleVariableDeclarationSize, array_index);
                    }
                }
                begin.inc();
            }
        } else {
            let range = info.scope().declarations();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                'next: {
                    let decl = *begin.deref();
                    let var = decl.var();
                    if !var.is_used() {
                        break 'next;
                    }
                    if !matches!(var.location(), VariableLocation::UNALLOCATED) {
                        break 'next;
                    }
                    if decl.is_variable_declaration() {
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(var.raw_name().string().deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                    // DCHECK_EQ(start + kGlobalVariableDeclarationSize, array_index);
                    } else {
                        let f = decl.cast::<FunctionDeclaration>().fun();
                        let sfi =
                            Compiler::get_shared_function_info_isolate(f, DirectHandle::from_handle(script), isolate);
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle_2::new();
                        }
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = generator.get_new_closure_slot(f);
                        data.set(array_index, Smi::from_int(literal_index));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK_EQ(start + kGlobalFunctionDeclarationSize, array_index);
                    }
                }
                begin.inc();
            }
        }
        // DCHECK_EQ(array_index, data->ulength().value());
        data
    }

    #[inline]
    pub unsafe fn allocate_declarations_local_isolate(
        &self,
        info: Ptr<UnoptimizedCompilationInfo>,
        generator: Ptr<BytecodeGenerator>,
        script: Handle_2<Script>,
        isolate: Ptr<LocalIsolate>,
    ) -> Handle_2<FixedArray> {
        // DCHECK(has_constant_pool_entry);
        let data =
            isolate.factory().new_fixed_array(self.entry_slots as u32, AllocationType::Old, AllocationHint::new());
        let mut array_index: u32 = 0;
        if info.scope().is_module_scope() {
            let range = info.scope().declarations();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                'next: {
                    let decl = *begin.deref();
                    let var = decl.var();
                    if !var.is_used() {
                        break 'next;
                    }
                    if !matches!(var.location(), VariableLocation::MODULE) {
                        break 'next;
                    }
                    if decl.is_function_declaration() {
                        let f = decl.cast::<FunctionDeclaration>().fun();
                        let sfi = Compiler::get_shared_function_info_local_isolate(
                            f,
                            DirectHandle::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle_2::new();
                        }
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = generator.get_new_closure_slot(f);
                        data.set(array_index, Smi::from_int(literal_index));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK(var->is_export());
                        data.set(array_index, Smi::from_int(var.index()));
                        array_index = array_index.wrapping_add(1);
                    // DCHECK_EQ(start + kModuleFunctionDeclarationSize, array_index);
                    } else if var.is_export() && var.binding_needs_init() {
                        data.set(array_index, Smi::from_int(var.index()));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK_EQ(start + kModuleVariableDeclarationSize, array_index);
                    }
                }
                begin.inc();
            }
        } else {
            let range = info.scope().declarations();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                'next: {
                    let decl = *begin.deref();
                    let var = decl.var();
                    if !var.is_used() {
                        break 'next;
                    }
                    if !matches!(var.location(), VariableLocation::UNALLOCATED) {
                        break 'next;
                    }
                    if decl.is_variable_declaration() {
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(var.raw_name().string().deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                    // DCHECK_EQ(start + kGlobalVariableDeclarationSize, array_index);
                    } else {
                        let f = decl.cast::<FunctionDeclaration>().fun();
                        let sfi = Compiler::get_shared_function_info_local_isolate(
                            f,
                            DirectHandle::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle_2::new();
                        }
                        data.set_value(
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = generator.get_new_closure_slot(f);
                        data.set(array_index, Smi::from_int(literal_index));
                        array_index = array_index.wrapping_add(1);
                        // DCHECK_EQ(start + kGlobalFunctionDeclarationSize, array_index);
                    }
                }
                begin.inc();
            }
        }
        // DCHECK_EQ(array_index, data->ulength().value());
        data
    }

    #[inline]
    // DCHECK(has_constant_pool_entry);
    pub unsafe fn constant_pool_entry(&self) -> usize { self.constant_pool_entry }

    #[inline]
    pub unsafe fn set_constant_pool_entry(&self, constant_pool_entry: usize) {
        rt::dcheck!(self.has_top_level_declaration());
        rt::dcheck!(!self.has_constant_pool_entry);
        self.m().constant_pool_entry = constant_pool_entry;
        self.m().has_constant_pool_entry = true;
    }

    #[inline]
    pub unsafe fn record_global_variable_declaration(&self) {
        self.m().entry_slots = self.entry_slots.wrapping_add(self.global_variable_declaration_size);
    }

    #[inline]
    pub unsafe fn record_global_function_declaration(&self) {
        self.m().entry_slots = self.entry_slots.wrapping_add(self.global_function_declaration_size);
    }

    #[inline]
    pub unsafe fn record_module_variable_declaration(&self) {
        self.m().entry_slots = self.entry_slots.wrapping_add(self.module_variable_declaration_size);
    }

    #[inline]
    pub unsafe fn record_module_function_declaration(&self) {
        self.m().entry_slots = self.entry_slots.wrapping_add(self.module_function_declaration_size);
    }

    #[inline]
    pub unsafe fn has_top_level_declaration(&self) -> bool { self.entry_slots > 0 }

    #[inline]
    pub unsafe fn mark_processed(&self) { self.m().processed = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorCurrentScope {
    pub generator: Ptr<BytecodeGenerator>,
    pub outer_scope: Ptr<Scope>,
}

impl BytecodeGeneratorCurrentScope {
    #[inline]
    pub unsafe fn new(generator: Ptr<BytecodeGenerator>, scope: Ptr<Scope>) -> Self {
        let this = Self { generator, outer_scope: generator.current_scope() };
        if !scope.is_null() {
            rt::dcheck!(this.outer_scope == scope.outer_scope());
            this.generator.set_current_scope(scope);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.outer_scope != self.generator.current_scope() {
            self.generator.set_current_scope(self.outer_scope);
        }
    }
}

impl rt::Destroy for BytecodeGeneratorCurrentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorCurrentScope) { BytecodeGeneratorCurrentScope::destroy(&*this) }
}

rt::forward!(BytecodeGeneratorCurrentScope as NewWithObject<Ptr<BytecodeGenerator>, Ptr<Scope>>: new(generator: Ptr<BytecodeGenerator>, scope: Ptr<Scope>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleEntryBlockContextScope {
    pub generator: Ptr<BytecodeGenerator>,
    pub scope: Ptr<Scope>,
    pub inner_context: Register,
    pub outer_context: Register,
    pub is_in_scope: bool,
    pub current_scope: OptionalCurrentScope,
    pub context_scope: OptionalContextScope_2,
}

impl MultipleEntryBlockContextScope {
    #[inline]
    pub unsafe fn construct(&self, generator: Ptr<BytecodeGenerator>, scope: Ptr<Scope>) {
        self.m().generator = generator;
        self.m().scope = scope;
        self.m().inner_context = Register::new(Register::INVALID_INDEX);
        self.m().outer_context = Register::new(Register::INVALID_INDEX);
        self.m().is_in_scope = false;
        self.m().current_scope = OptionalCurrentScope::new();
        self.m().context_scope = OptionalContextScope_2::new();
        if !scope.is_null() {
            self.m().inner_context = generator.register_allocator().new_register();
            self.m().outer_context = generator.register_allocator().new_register();
            generator.build_new_local_block_context(self.scope);
            generator.builder().store_accumulator_in_register(self.inner_context);
        }
    }

    #[inline]
    pub unsafe fn set_entered_if(&self, condition: bool) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.generator));
        if condition && !self.scope.is_null() && !self.is_in_scope {
            self.enter_scope();
        } else if !condition && self.is_in_scope {
            self.exit_scope();
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.is_in_scope);
        self.context_scope.destroy();
        self.current_scope.destroy();
    }

    #[inline]
    pub unsafe fn enter_scope(&self) {
        rt::dcheck!(self.inner_context.is_valid());
        rt::dcheck!(self.outer_context.is_valid());
        rt::dcheck!(!self.is_in_scope);
        self.generator.builder().load_accumulator_with_register(self.inner_context);
        self.current_scope.emplace_with_2_args_2::<BytecodeGenerator, Ptr<Scope>>(self.generator.p(), self.scope.p());
        self.context_scope.emplace_with_3_args::<Ptr<Ptr<Scope>>, Ptr<Register>, BytecodeGenerator, Ptr<Scope>, Register, Ptr<BytecodeGenerator>>(self.generator.p(), self.scope.p(), self.outer_context.p());
        self.m().is_in_scope = true;
    }

    #[inline]
    pub unsafe fn exit_scope(&self) {
        rt::dcheck!(self.inner_context.is_valid());
        rt::dcheck!(self.outer_context.is_valid());
        rt::dcheck!(self.is_in_scope);
        self.context_scope.assign(NULLOPT);
        self.current_scope.assign(NULLOPT);
        self.m().is_in_scope = false;
    }
}

impl rt::Destroy for MultipleEntryBlockContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultipleEntryBlockContextScope) { MultipleEntryBlockContextScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSlotCache {
    pub map: ZoneMapI32,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    StoreGlobalSloppy,
    StoreGlobalStrict,
    SetNamedStrict,
    SetNamedSloppy,
    LoadProperty,
    LoadSuperProperty,
    LoadGlobalNotInsideTypeof,
    LoadGlobalInsideTypeof,
    ClosureFeedbackCell,
}

impl FeedbackSlotCache {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.map.construct(zone); }

    #[inline]
    pub unsafe fn put(&self, slot_kind: SlotKind, variable: Ptr<Variable>, slot_index: i32) {
        self.put_impl(slot_kind, 0, variable.cast(), slot_index);
    }

    #[inline]
    pub unsafe fn put_i32(&self, slot_kind: SlotKind, variable_index: i32, name: Ptr<AstRawString>, slot_index: i32) {
        self.put_impl(slot_kind, variable_index, name.cast(), slot_index);
    }

    #[inline]
    pub unsafe fn put_ast_raw_string(&self, slot_kind: SlotKind, name: Ptr<AstRawString>, slot_index: i32) {
        self.put_impl(slot_kind, 0, name.cast(), slot_index);
    }

    #[inline]
    pub unsafe fn get(&self, slot_kind: SlotKind, variable: Ptr<Variable>) -> i32 {
        self.get_impl(slot_kind, 0, variable.cast())
    }

    #[inline]
    pub unsafe fn get_i32(&self, slot_kind: SlotKind, variable_index: i32, name: Ptr<AstRawString>) -> i32 {
        self.get_impl(slot_kind, variable_index, name.cast())
    }

    #[inline]
    pub unsafe fn get_ast_raw_string(&self, slot_kind: SlotKind, name: Ptr<AstRawString>) -> i32 {
        self.get_impl(slot_kind, 0, name.cast())
    }

    #[inline]
    pub unsafe fn put_impl(&self, slot_kind: SlotKind, index: i32, node: Ptr<rt::c_void>, slot_index: i32) {
        let key = make_tuple_with_3_args(slot_kind, index, node);
        let mut entry = make_pair::<
            Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
            Ptr<i32>,
            _,
            _,
            tuple<SlotKind, i32, Ptr<rt::c_void>>,
            i32,
        >(key, slot_index);
        MapI32SlotKind::insert_slot_kind(&self.map, entry.p());
    }

    #[inline]
    pub unsafe fn get_impl(&self, slot_kind: SlotKind, index: i32, node: Ptr<rt::c_void>) -> i32 {
        let key = make_tuple_with_3_args(slot_kind, index, node);
        let iter = MapI32SlotKind::find(&self.map, key.p());
        if ne_tree_const_iterator(iter, MapI32SlotKind::end(&self.map)) {
            return iter.arrow().second;
        }
        -1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorIteratorRecord {
    pub type_: IteratorType,
    pub object: Register,
    pub next: Register,
}

impl BytecodeGeneratorIteratorRecord {
    #[inline]
    // DCHECK(object.is_valid() && next.is_valid());
    pub unsafe fn new(object_register: Register, next_register: Register, type_: IteratorType) -> Self {
        Self { type_, object: object_register, next: next_register }
    }

    #[inline]
    pub unsafe fn type_(self) -> IteratorType { self.type_ }

    #[inline]
    pub unsafe fn object(self) -> Register { self.object }

    #[inline]
    pub unsafe fn next(self) -> Register { self.next }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalChainNullLabelScope {
    pub bytecode_generator: Ptr<BytecodeGenerator>,
    pub labels: BytecodeLabels,
    pub prev: Ptr<BytecodeLabels>,
    /// Use the same scope for the entire optional chain, as links earlier in the
    /// chain dominate later links, linearly.
    pub hole_check_scope: HoleCheckElisionScope,
}

impl OptionalChainNullLabelScope {
    #[inline]
    pub unsafe fn construct(&self, bytecode_generator: Ptr<BytecodeGenerator>) {
        self.m().bytecode_generator = bytecode_generator;
        self.labels.construct(bytecode_generator.zone());
        self.m().hole_check_scope = HoleCheckElisionScope::new(bytecode_generator);
        self.m().prev = self.bytecode_generator.optional_chaining_null_labels;
        self.bytecode_generator.m().optional_chaining_null_labels = self.labels.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.bytecode_generator.m().optional_chaining_null_labels = self.prev;
        self.hole_check_scope.destroy();
        self.labels.destroy();
    }

    #[inline]
    pub unsafe fn labels(&self) -> Ptr<BytecodeLabels> { self.labels.p() }
}

impl rt::Destroy for OptionalChainNullLabelScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalChainNullLabelScope) { OptionalChainNullLabelScope::destroy(&*this) }
}

/// LoopScope delimits the scope of {loop}, from its header to its final jump.
/// It should be constructed iff a (conceptual) back edge should be produced. In
/// the case of creating a LoopBuilder but never emitting the loop, it is valid
/// to skip the creation of LoopScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorLoopScope {
    pub bytecode_generator: Ptr<BytecodeGenerator>,
    pub parent_loop_scope: Ptr<BytecodeGeneratorLoopScope>,
    pub loop_builder: Ptr<LoopBuilder>,
}

impl BytecodeGeneratorLoopScope {
    #[inline]
    pub unsafe fn construct(&self, bytecode_generator: Ptr<BytecodeGenerator>, loop_: Ptr<LoopBuilder>) {
        self.m().bytecode_generator = bytecode_generator;
        self.m().parent_loop_scope = self.bytecode_generator.current_loop_scope();
        self.m().loop_builder = loop_;
        self.loop_builder.loop_header();
        self.bytecode_generator.set_current_loop_scope(self.p());
        self.bytecode_generator.m().loop_depth = self.bytecode_generator.loop_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.bytecode_generator.m().loop_depth = self.bytecode_generator.loop_depth.wrapping_sub(1);
        self.bytecode_generator.set_current_loop_scope(self.parent_loop_scope);
        rt::dcheck!(self.bytecode_generator.loop_depth >= 0);
        self.loop_builder.jump_to_header(
            self.bytecode_generator.loop_depth,
            if !self.parent_loop_scope.is_null() { self.parent_loop_scope.loop_builder } else { Ptr::null() },
        );
    }
}

impl rt::Destroy for BytecodeGeneratorLoopScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorLoopScope) { BytecodeGeneratorLoopScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInScope {
    pub bytecode_generator: Ptr<BytecodeGenerator>,
    pub parent_for_in_scope: Ptr<ForInScope>,
    pub each_var: Ptr<Variable>,
    pub enum_index: Register,
    pub cache_type: Register,
}

impl ForInScope {
    #[inline]
    pub unsafe fn construct(
        &self,
        bytecode_generator: Ptr<BytecodeGenerator>,
        stmt: Ptr<ForInStatement>,
        enum_index: Register,
        cache_type: Register,
    ) {
        self.m().bytecode_generator = bytecode_generator;
        self.m().parent_for_in_scope = self.bytecode_generator.current_for_in_scope();
        self.m().each_var = Ptr::null();
        self.m().enum_index = enum_index;
        self.m().cache_type = cache_type;
        if V8_FLAGS.enable_enumerated_keyed_access_bytecode.to_value() {
            let each = stmt.each();
            if each.is_variable_proxy() {
                let each_var = each.as_variable_proxy_mut().var();
                if each_var.is_stack_local() {
                    self.m().each_var = each_var;
                    self.bytecode_generator.set_variable_in_register(
                        self.each_var,
                        self.bytecode_generator.builder().local(self.each_var.index()),
                    );
                }
            }
            self.bytecode_generator.set_current_for_in_scope(self.p());
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if V8_FLAGS.enable_enumerated_keyed_access_bytecode.to_value() {
            self.bytecode_generator.set_current_for_in_scope(self.parent_for_in_scope);
        }
    }

    /// Get corresponding {ForInScope} for a given {each} variable.
    #[inline]
    pub unsafe fn get_for_in_scope(&self, each: Ptr<Variable>) -> Ptr<Self> {
        // DCHECK(v8_flags.enable_enumerated_keyed_access_bytecode);
        let mut scope = self.p();
        loop {
            if each == scope.each_var {
                break;
            }
            scope = scope.parent_for_in_scope;
            if scope.is_null() {
                break;
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn enum_index(&self) -> Register { self.enum_index }

    #[inline]
    pub unsafe fn cache_type(&self) -> Register { self.cache_type }
}

impl rt::Destroy for ForInScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInScope) { ForInScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisposablesStackScope {
    pub bytecode_generator: Ptr<BytecodeGenerator>,
    pub prev_disposables_stack: Register,
}

impl DisposablesStackScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: Ptr<BytecodeGenerator>) -> Self {
        let mut this = Self { bytecode_generator, prev_disposables_stack: rt::room!(Register) };
        this.prev_disposables_stack = this.bytecode_generator.current_disposables_stack;
        this.bytecode_generator.set_current_disposables_stack(bytecode_generator.register_allocator().new_register());
        bytecode_generator.builder().call_runtime(FunctionId::InitializeDisposableStack);
        bytecode_generator.builder().store_accumulator_in_register(this.bytecode_generator.current_disposables_stack());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.bytecode_generator.set_current_disposables_stack(self.prev_disposables_stack); }
}

impl rt::Destroy for DisposablesStackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisposablesStackScope) { DisposablesStackScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors<PropertyT> {
    pub getter: Ptr<PropertyT>,
    pub setter: Ptr<PropertyT>,
}

impl<PropertyT: Copy> Accessors<PropertyT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { getter: Ptr::null(), setter: Ptr::null() } }
}

/// A map from property names to getter/setter pairs allocated in the zone that
/// also provides a way of accessing the pairs in the order they were first
/// added so that the generated bytecode is always the same.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTable<PropertyT> {
    pub base: TemplateHashMap<Accessors<PropertyT>>,
    pub ordered_accessors:
        vector<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>, allocator<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>>>,
    pub zone: Ptr<Zone>,
}

rt::derives!([PropertyT: Copy] AccessorTable<PropertyT>, base: TemplateHashMap<Accessors<PropertyT>>);

impl<PropertyT: Copy> AccessorTable<PropertyT> {
    #[inline]
    pub unsafe fn destroy(&self) { self.ordered_accessors.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        TemplateHashMap::<Accessors<PropertyT>>::construct(
            self,
            Some(Literal::match_plain),
            ZoneAllocationPolicy::with_zone(zone),
        );
        self.m().ordered_accessors = vector::<
            pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>,
            allocator<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>>,
        >::new();
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn lookup_or_insert(&self, key: Ptr<Literal>) -> Ptr<Accessors<PropertyT>>
    where
        __split_buffer<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>>: rt::Destroy,
    {
        let it = self.find(key, true);
        if it.arrow().second.is_null() {
            it.arrow().m().second = self.zone.make(Accessors::<PropertyT>::new());
            self.ordered_accessors.push_back_move(pair::with_u1(key, it.arrow().second));
        }
        it.arrow().second
    }

    #[inline]
    pub unsafe fn ordered_accessors(
        &self,
    ) -> Ptr<
        vector<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>, allocator<pair<Ptr<Literal>, Ptr<Accessors<PropertyT>>>>>,
    > {
        self.ordered_accessors.p()
    }
}

impl<PropertyT: Copy> rt::Destroy for AccessorTable<PropertyT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorTable<PropertyT>) { AccessorTable::<PropertyT>::destroy(&*this) }
}

impl BytecodeGenerator {
    pub unsafe fn construct(
        &self,
        local_isolate: Ptr<LocalIsolate>,
        compile_zone: Ptr<Zone>,
        info: Ptr<UnoptimizedCompilationInfo>,
        ast_string_constants: Ptr<AstStringConstants>,
        eager_inner_literals: Ptr<vector<Ptr<FunctionLiteral>, allocator<Ptr<FunctionLiteral>>>>,
        script: Handle_2<Script>,
    ) {
        self.m().local_isolate = local_isolate;
        self.m().zone = compile_zone;
        self.builder.construct_with_zone(
            self.zone(),
            info.num_parameters_including_this(),
            info.scope().num_stack_slots(),
            info.feedback_vector_spec(),
            info.source_position_recording_mode(),
        );
        self.m().info = info;
        self.m().ast_string_constants = ast_string_constants;
        self.m().closure_scope = info.scope();
        self.m().current_scope = info.scope().cast();
        self.m().eager_inner_literals = eager_inner_literals;
        self.m().script = script;
        self.m().feedback_slot_cache = self.zone().make_feedback_slot_cache(self.zone());
        self.m().top_level_builder = self.zone().make(TopLevelDeclarationsBuilder::new());
        self.m().block_coverage_builder = Ptr::null();
        self.m().function_literals = ZoneVector::<pair<Ptr<FunctionLiteral>, usize>>::with_size(0, self.zone());
        self.m().native_function_literals =
            ZoneVector::<pair<Ptr<NativeFunctionLiteral>, usize>>::with_size(0, self.zone());
        self.m().object_literals =
            ZoneVector::<pair<Ptr<ObjectLiteralBoilerplateBuilder>, usize>>::with_size(0, self.zone());
        self.m().array_literals =
            ZoneVector::<pair<Ptr<ArrayLiteralBoilerplateBuilder>, usize>>::with_size(0, self.zone());
        self.m().class_literals = ZoneVector::<pair<Ptr<ClassLiteral>, usize>>::with_size(0, self.zone());
        self.m().template_objects = ZoneVector::<pair<Ptr<GetTemplateObject>, usize>>::with_size(0, self.zone());
        self.m().vars_in_hole_check_bitmap = ZoneVector::<Ptr<Variable>>::with_size_usize_zone(0, self.zone());
        self.m().eval_calls = ZoneVector::<pair<Ptr<Call>, Ptr<Scope>>>::with_size(0, self.zone());
        self.m().proto_assign_seq =
            ZoneVector::<pair<Ptr<ProtoAssignmentSeqBuilder>, usize>>::with_size(0, self.zone());
        self.m().execution_control = Ptr::null();
        self.m().execution_context = Ptr::null();
        self.m().execution_result = Ptr::null();
        self.m().incoming_new_target_or_generator = Register::new(Register::INVALID_INDEX);
        self.m().current_disposables_stack = Register::new(Register::INVALID_INDEX);
        self.m().optional_chaining_null_labels = Ptr::null();
        self.m().dummy_feedback_slot = SharedFeedbackSlot::new(self.feedback_spec(), FeedbackSlotKind::CompareOp);
        self.m().generator_jump_table = Ptr::null();
        self.m().suspend_count = 0;
        self.m().loop_depth = 0;
        self.m().hole_check_bitmap = 0;
        self.m().current_loop_scope = Ptr::null();
        self.m().current_for_in_scope = Ptr::null();
        self.m().catch_prediction = CatchPrediction::UNCAUGHT;
        rt::dcheck!(self.closure_scope() == Scope::get_closure_scope_mut(&*self.closure_scope()));
        if info.has_source_range_map() {
            self.m().block_coverage_builder =
                self.zone().make(BlockCoverageBuilder::new(self.zone(), self.builder(), info.source_range_map()));
        }
    }

    pub unsafe fn finalize_bytecode_isolate(
        &self,
        isolate: Ptr<Isolate>,
        script: Handle_2<Script>,
    ) -> Handle_2<BytecodeArray> {
        // DCHECK_EQ(base::ThreadId::Current(), isolate->thread_id());
        self.allocate_deferred_constants_isolate(isolate, script);
        if !self.block_coverage_builder.is_null() {
            let coverage_info = isolate.factory().new_coverage_info::<Isolate>(self.block_coverage_builder.slots());
            self.info().set_coverage_info(coverage_info);
            if V8_FLAGS.trace_block_coverage.to_value() {
                rt::object!(os = StdoutStream::construct());
                coverage_info.coverage_info_print(os.cast(), self.info().literal().get_debug_name());
            }
        }
        if self.has_stack_overflow() {
            return Handle_2::new();
        }
        let bytecode_array = self.builder().to_bytecode_array(isolate);
        bytecode_array.set_source_positions_coverage_flags(
            self.info().flags().coverage_enabled(),
            self.info().flags().block_coverage_enabled(),
        );
        if self.incoming_new_target_or_generator.is_valid() {
            bytecode_array.set_incoming_new_target_or_generator_register(self.incoming_new_target_or_generator);
        }
        bytecode_array
    }

    pub unsafe fn finalize_bytecode_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        script: Handle_2<Script>,
    ) -> Handle_2<BytecodeArray> {
        // DCHECK_EQ(base::ThreadId::Current(), isolate->thread_id());
        self.allocate_deferred_constants_local_isolate(isolate, script);
        if !self.block_coverage_builder.is_null() {
            let coverage_info =
                isolate.factory().new_coverage_info::<LocalIsolate>(self.block_coverage_builder.slots());
            self.info().set_coverage_info(coverage_info);
            if V8_FLAGS.trace_block_coverage.to_value() {
                rt::object!(os = StdoutStream::construct());
                coverage_info.coverage_info_print(os.cast(), self.info().literal().get_debug_name());
            }
        }
        if self.has_stack_overflow() {
            return Handle_2::new();
        }
        let bytecode_array = self.builder().to_bytecode_array(isolate);
        bytecode_array.set_source_positions_coverage_flags(
            self.info().flags().coverage_enabled(),
            self.info().flags().block_coverage_enabled(),
        );
        if self.incoming_new_target_or_generator.is_valid() {
            bytecode_array.set_incoming_new_target_or_generator_register(self.incoming_new_target_or_generator);
        }
        bytecode_array
    }
}

rt::forward!(BytecodeGenerator as FinalizeBytecode<Isolate>: finalize_bytecode(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) -> Handle_2<BytecodeArray> = Self::finalize_bytecode_isolate);
rt::forward!(BytecodeGenerator as FinalizeBytecode<LocalIsolate>: finalize_bytecode(&self, isolate: Ptr<LocalIsolate>, script: Handle_2<Script>) -> Handle_2<BytecodeArray> = Self::finalize_bytecode_local_isolate);

impl BytecodeGenerator {
    pub unsafe fn finalize_source_position_table_isolate(
        &self,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<TrustedByteArray> {
        // DCHECK_EQ(base::ThreadId::Current(), isolate->thread_id());
        let source_position_table = self.builder().to_source_position_table(isolate);
        let logger = isolate.v8_file_logger();
        if logger.is_listening_to_code_events() {
            logger.code_line_pos_info_record_event(
                self.info.bytecode_array().get_first_bytecode_address(),
                source_position_table.deref(),
                JitCodeEventCodeType::BYTE_CODE,
            );
        }
        source_position_table
    }

    pub unsafe fn finalize_source_position_table_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
    ) -> DirectHandle<TrustedByteArray> {
        // DCHECK_EQ(base::ThreadId::Current(), isolate->thread_id());
        let source_position_table = self.builder().to_source_position_table(isolate);
        let logger = isolate.v8_file_logger();
        if logger.is_listening_to_code_events() {
            logger.code_line_pos_info_record_event(
                self.info.bytecode_array().get_first_bytecode_address(),
                source_position_table.deref(),
                JitCodeEventCodeType::BYTE_CODE,
            );
        }
        source_position_table
    }
}

rt::forward!(BytecodeGenerator as FinalizeSourcePositionTable<Isolate>: finalize_source_position_table(&self, isolate: Ptr<Isolate>) -> DirectHandle<TrustedByteArray> = Self::finalize_source_position_table_isolate);
rt::forward!(BytecodeGenerator as FinalizeSourcePositionTable<LocalIsolate>: finalize_source_position_table(&self, isolate: Ptr<LocalIsolate>) -> DirectHandle<TrustedByteArray> = Self::finalize_source_position_table_local_isolate);

#[cfg(not(feature = "libv8.so"))]
impl BytecodeGenerator {
    pub unsafe fn allocate_deferred_constants_isolate(&self, isolate: Ptr<Isolate>, script: Handle_2<Script>) {
        if self.top_level_builder().has_top_level_declaration() {
            // Build global declaration pair array.
            let declarations =
                self.top_level_builder().allocate_declarations_isolate(self.info(), self.p(), script, isolate);
            if declarations.base.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                self.top_level_builder().constant_pool_entry(),
                Handle::from_handle(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(self.function_literals.begin_mut(), self.function_literals.end_mut()) {
            let expr = literal.first;
            let shared_info =
                Compiler::get_shared_function_info_isolate(expr, DirectHandle::from_handle(script), isolate);
            if shared_info.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                literal.second,
                Handle::from_handle(indirect_handle_with_isolate(shared_info, isolate)),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(self.native_function_literals.begin_mut(), self.native_function_literals.end_mut()) {
            // This should only happen for main-thread compilations.
            // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
            let expr = literal.first;
            let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
            // Compute the function template for the native function.
            let info = expr
                .extension()
                .dyn_get_native_function_template(v8_isolate, Utils::to_local_internalized_string(expr.name()));
            // DCHECK(!info.is_empty());
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info_isolate(
                isolate,
                Utils::open_direct_handle_function_template(info.deref()),
                MaybeDirectHandle::<Name>::from_direct_handle_internalized_string(expr.name()),
            );
            // DCHECK(!shared_info.is_null());
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(shared_info));
        }
        for call in rt::values(self.eval_calls.begin_mut(), self.eval_calls.end_mut()) {
            // DCHECK_EQ(call.second->get_closure_scope(), closure_scope());
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = call.first.eval_scope_info_index() as i32;
            if script
                .infos()
                .get_with_acquire_load_tag(index as u32, ACQUIRE_LOAD)
                .get_heap_object_if_weak_weak(current.p().cast())
            {
                check_eq_5!(current, call.second.scope_info().deref(), c"current == *call.second->scope_info()");
            } else {
                script.infos().set_value_release_store_tag(
                    call.first.eval_scope_info_index(),
                    TaggedUnion::from_tagged_weak(make_weak(call.second.scope_info().deref())),
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        // Build object literal constant properties
        for literal in rt::values(self.object_literals.begin_mut(), self.object_literals.end_mut()) {
            let object_literal_builder = literal.first;
            if object_literal_builder.properties_count() > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = object_literal_builder.get_or_build_boilerplate_description(isolate);
                self.builder()
                    .set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
            }
        }
        // Build array literal constant elements
        for literal in rt::values(self.array_literals.begin_mut(), self.array_literals.end_mut()) {
            let array_literal_builder = literal.first;
            let constant_elements = array_literal_builder.get_or_build_boilerplate_description(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_elements));
        }
        // Build class literal boilerplates.
        for literal in rt::values(self.class_literals.begin_mut(), self.class_literals.end_mut()) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_isolate(isolate, class_literal, AllocationType::Old);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(class_boilerplate));
        }
        // Build template literals.
        for literal in rt::values(self.template_objects.begin_mut(), self.template_objects.end_mut()) {
            let get_template_object = literal.first;
            let description = get_template_object.get_or_build_description_isolate(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(description));
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(self.proto_assign_seq.begin_mut(), self.proto_assign_seq.end_mut()) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = literal.first.get_or_build_boilerplate_description(isolate, script);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
        }
    }

    pub unsafe fn allocate_deferred_constants_local_isolate(
        &self,
        isolate: Ptr<LocalIsolate>,
        script: Handle_2<Script>,
    ) {
        if self.top_level_builder().has_top_level_declaration() {
            // Build global declaration pair array.
            let declarations =
                self.top_level_builder().allocate_declarations_local_isolate(self.info(), self.p(), script, isolate);
            if declarations.base.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                self.top_level_builder().constant_pool_entry(),
                Handle::from_handle(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(self.function_literals.begin_mut(), self.function_literals.end_mut()) {
            let expr = literal.first;
            let shared_info =
                Compiler::get_shared_function_info_local_isolate(expr, DirectHandle::from_handle(script), isolate);
            if shared_info.is_null() {
                self.set_stack_overflow();
                return;
            }
            self.builder().set_deferred_constant_pool_entry(
                literal.second,
                Handle::from_handle(indirect_handle_with_isolate_local_isolate(shared_info, isolate)),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(self.native_function_literals.begin_mut(), self.native_function_literals.end_mut()) {
            // This should only happen for main-thread compilations.
            // DCHECK((std::is_same_v<Isolate, v8::internal::Isolate>));
            let expr = literal.first;
            let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
            // Compute the function template for the native function.
            let info = expr
                .extension()
                .dyn_get_native_function_template(v8_isolate, Utils::to_local_internalized_string(expr.name()));
            // DCHECK(!info.is_empty());
            let shared_info = FunctionTemplateInfo::get_or_create_shared_function_info(
                isolate,
                Utils::open_direct_handle_function_template(info.deref()),
                DirectHandle::from_direct_handle_internalized_string(expr.name()),
            );
            // DCHECK(!shared_info.is_null());
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(shared_info));
        }
        for call in rt::values(self.eval_calls.begin_mut(), self.eval_calls.end_mut()) {
            // DCHECK_EQ(call.second->get_closure_scope(), closure_scope());
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = call.first.eval_scope_info_index() as i32;
            if script
                .infos()
                .get_with_acquire_load_tag(index as u32, ACQUIRE_LOAD)
                .get_heap_object_if_weak_weak(current.p().cast())
            {
                check_eq_5!(current, call.second.scope_info().deref(), c"current == *call.second->scope_info()");
            } else {
                script.infos().set_value_release_store_tag(
                    call.first.eval_scope_info_index(),
                    TaggedUnion::from_tagged_weak(make_weak(call.second.scope_info().deref())),
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        // Build object literal constant properties
        for literal in rt::values(self.object_literals.begin_mut(), self.object_literals.end_mut()) {
            let object_literal_builder = literal.first;
            if object_literal_builder.properties_count() > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = object_literal_builder.get_or_build_boilerplate_description(isolate);
                self.builder()
                    .set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
            }
        }
        // Build array literal constant elements
        for literal in rt::values(self.array_literals.begin_mut(), self.array_literals.end_mut()) {
            let array_literal_builder = literal.first;
            let constant_elements = array_literal_builder.get_or_build_boilerplate_description(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_elements));
        }
        // Build class literal boilerplates.
        for literal in rt::values(self.class_literals.begin_mut(), self.class_literals.end_mut()) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::make_local_isolate(isolate, class_literal, AllocationType::Old);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(class_boilerplate));
        }
        // Build template literals.
        for literal in rt::values(self.template_objects.begin_mut(), self.template_objects.end_mut()) {
            let get_template_object = literal.first;
            let description = get_template_object.get_or_build_description_local_isolate(isolate);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(description));
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(self.proto_assign_seq.begin_mut(), self.proto_assign_seq.end_mut()) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = literal.first.get_or_build_boilerplate_description(isolate, script);
            self.builder().set_deferred_constant_pool_entry(literal.second, Handle::from_handle(constant_properties));
        }
    }
}

pub unsafe fn needs_context_initialization(scope: Ptr<DeclarationScope>) -> bool {
    scope.needs_context() && !scope.is_script_scope() && !scope.is_module_scope()
}

impl BytecodeGenerator {
    pub unsafe fn generate_bytecode(&self, stack_limit: usize) {
        self.initialize_ast_visitor(stack_limit);
        if V8_FLAGS.stress_lazy_compilation.to_value() != 0
            && self.local_isolate.is_main_thread()
            && !self.local_isolate.as_isolate().bootstrapper().is_active()
        {
            // Trigger stack overflow with 1/stress_lazy_compilation probability.
            // Do this only for the main thread compilations because querying random
            // numbers from background threads will make the random values dependent
            // on the thread scheduling and thus non-deterministic.
            self.m().stack_overflow = self.local_isolate.fuzzer_rng().next_double()
                < 1.0 / V8_FLAGS.stress_lazy_compilation.to_value() as f64;
        }
        // Initialize the incoming context.
        rt::object!(
            incoming_context = BytecodeGeneratorContextScope::construct(
                self.p(),
                self.closure_scope().cast(),
                Register::new(Register::INVALID_INDEX)
            )
        );
        // Initialize control scope.
        rt::object!(control = ControlScopeForTopLevel::construct(self.p()));
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        self.allocate_top_level_registers();
        self.builder().emit_function_start_source_position(self.info().literal().start_position());
        if self.info().literal().can_suspend() {
            self.build_generator_prologue();
        }
        if needs_context_initialization(self.closure_scope()) {
            // Push a new inner context scope for the function.
            self.build_new_local_activation_context();
            rt::object!(
                local_function_context = BytecodeGeneratorContextScope::construct(
                    self.p(),
                    self.closure_scope().cast(),
                    Register::new(Register::INVALID_INDEX)
                )
            );
            self.build_local_activation_context_initialization();
            self.generate_bytecode_body();
        } else {
            self.generate_bytecode_body();
        }
        // Reset variables with hole check bitmap indices for subsequent compilations
        // in the same parsing zone.
        for var in rt::values(self.vars_in_hole_check_bitmap.begin_mut(), self.vars_in_hole_check_bitmap.end_mut()) {
            var.reset_hole_check_bitmap_index();
        }
        // Check that we are not falling off the end.
        rt::dcheck!(self.builder().remainder_of_block_is_dead());
        if self.info().literal().can_suspend() {
            self.build_generator_epilogue();
        }
    }

    pub unsafe fn generate_bytecode_body(&self) {
        self.generate_body_prologue();
        if is_base_constructor(self.function_kind()) {
            self.generate_base_constructor_body();
        } else if matches!(self.function_kind(), FunctionKind::DerivedConstructor) {
            self.generate_derived_constructor_body();
        } else if is_async_function(self.function_kind()) || is_module_with_top_level_await(self.function_kind()) {
            if is_async_generator_function(self.function_kind()) {
                self.generate_async_generator_function_body();
            } else {
                self.generate_async_function_body();
            }
        } else {
            let mut start: i32 = 0;
            if self.build_initialization_block_for_parameters_if_exist() {
                start = 1;
            }
            if is_resumable_function(self.info().literal().kind()) {
                self.build_generator_object_variable_initialization();
            }
            self.generate_body_statements(start);
        }
    }

    pub unsafe fn generate_body_prologue(&self) {
        // Build the arguments object if it is used.
        self.visit_arguments_object(self.closure_scope().arguments());
        // Build rest arguments array if it is used.
        let rest_parameter = self.closure_scope().rest_parameter();
        self.visit_rest_arguments_array(rest_parameter);
        // Build assignment to the function name or {.this_function}
        // variables if used.
        self.visit_this_function_variable(self.closure_scope().function_var());
        self.visit_this_function_variable(self.closure_scope().this_function_var());
        // Build assignment to {new.target} variable if it is used.
        self.visit_new_target_variable(self.closure_scope().new_target_var());
        let literal = self.info().literal();
        // Emit tracing call if requested to do so.
        if V8_FLAGS.trace.to_value() {
            self.builder().call_runtime(FunctionId::TraceEnter);
        }
        // Increment the function-scope block coverage counter.
        self.build_increment_block_coverage_counter_if_enabled_ast_node(literal.cast(), SourceRangeKind::Body);
        // Visit declarations within the function scope.
        if self.closure_scope().is_script_scope() {
            self.visit_global_declarations(self.closure_scope().declarations());
        } else if self.closure_scope().is_module_scope() {
            self.visit_module_declarations(self.closure_scope().declarations());
        } else {
            self.visit_declarations(self.closure_scope().declarations());
        }
        // Emit initializing assignments for module namespace imports (if any).
        self.visit_module_namespace_imports();
    }

    pub unsafe fn generate_base_constructor_body(&self) {
        rt::dcheck!(is_base_constructor(self.function_kind()));
        let literal = self.info().literal();
        // The derived constructor case is handled in visit_call_super.
        if literal.class_scope_has_private_brand() {
            let scope = self.info().scope().outer_scope().as_class_scope_mut();
            rt::dcheck!(!scope.brand().is_null());
            self.build_private_brand_initialization(self.builder().receiver(), scope.brand());
        }
        if literal.requires_instance_members_initializer() {
            self.build_instance_member_initialization(Register::function_closure(), self.builder().receiver());
        }
        self.generate_body_statements(0);
    }

    pub unsafe fn generate_derived_constructor_body(&self) {
        rt::dcheck!(matches!(self.function_kind(), FunctionKind::DerivedConstructor));
        let literal = self.info().literal();
        // Per spec, derived constructors can only return undefined or an object;
        // other primitives trigger an exception in ConstructStub.
        //
        // Since the receiver is popped by the callee, derived constructors return
        // <this> if the original return value was undefined.
        //
        // Also per spec, this return value check is done after all user code (e.g.,
        // finally blocks) are executed. For example, the following code does not
        // throw.
        //
        //   class C extends class {} {
        //     constructor() {
        //       try { throw 42; }
        //       catch(e) { return; }
        //       finally { super(); }
        //     }
        //   }
        //   new C();
        //
        // This check is implemented by jumping to the check instead of emitting a
        // return bytecode in-place inside derived constructors.
        //
        // Note that default derived constructors do not need this check as they
        // just forward a super call.

        rt::object!(check_return_value = BytecodeLabels::construct(self.zone()));
        let result = self.register_allocator().new_register();
        rt::object!(control = ControlScopeForDerivedConstructor::construct(self.p(), result, check_return_value));
        {
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            self.generate_body_statements_without_implicit_final_return(0);
        }
        if check_return_value.empty() {
            if !self.builder().remainder_of_block_is_dead() {
                self.build_this_variable_load();
                self.build_return(literal.return_position());
            }
        } else {
            rt::object!(return_this = BytecodeLabels::construct(self.zone()));
            if !self.builder().remainder_of_block_is_dead() {
                self.builder().jump(return_this.make());
            }
            check_return_value.bind(self.builder());
            self.builder().load_accumulator_with_register(result);
            self.builder().jump_if_undefined(return_this.make());
            self.build_return(literal.return_position());
            return_this.bind(self.builder());
            self.build_this_variable_load();
            self.build_return(literal.return_position());
        }
    }

    pub unsafe fn generate_async_function_body(&self) {
        rt::dcheck!(
            (is_async_function(self.function_kind()) && !is_async_generator_function(self.function_kind()))
                || is_module_with_top_level_await(self.function_kind())
        );
        // Async functions always return promises. Return values fulfill that promise,
        // while synchronously thrown exceptions reject that promise. This is handled
        // by surrounding the body statements in a try-catch block as follows:
        //
        // try {
        //   <inner_block>
        // } catch (.catch) {
        //   return %_AsyncFunctionReject(.generator_object, .catch);
        // }

        let literal = self.info().literal();
        self.build_generator_object_variable_initialization();
        let outer_catch_prediction = self.catch_prediction();
        // When compiling a REPL script, use UNCAUGHT_ASYNC_AWAIT to preserve the
        // pending message so DevTools can inspect it.
        self.set_catch_prediction(if literal.scope().is_repl_mode_scope() {
            CatchPrediction::UNCAUGHT_ASYNC_AWAIT
        } else {
            CatchPrediction::ASYNC_AWAIT
        });
        self.build_try_catch(
            move || {
                self.generate_body_statements(0);
                self.set_catch_prediction(outer_catch_prediction);
            },
            move |context: Register| {
                let args = self.register_allocator().new_register_list(2);
                self.builder()
                    .move_register(self.generator_object(), args.index(0))
                    .store_accumulator_in_register(args.index(1)); // exception
                if !literal.scope().is_repl_mode_scope() {
                    self.builder().load_the_hole().set_pending_message();
                }
                self.builder().call_runtime_with_args(FunctionId::InlineAsyncFunctionReject, args);
                // TODO(358404372): Should this return have a statement position?
                // Without one it is not possible to apply a debugger breakpoint.
                self.build_return(NO_SOURCE_POSITION);
            },
            self.catch_prediction(),
            Ptr::null(),
        );
    }

    pub unsafe fn build_initialization_block_for_parameters_if_exist(&self) -> bool {
        let body = self.info().literal().body();
        if body.length() > 0 && (*body.at(0)).is_block() {
            let block = (*body.at(0)).as_block();
            if block.is_initialization_block_for_parameters() {
                let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                self.visit_block_declarations_and_statements(block);
                return true;
            }
        }
        false
    }

    pub unsafe fn generate_async_generator_function_body(&self) {
        rt::dcheck!(is_async_generator_function(self.function_kind()));
        self.set_catch_prediction(CatchPrediction::ASYNC_AWAIT);
        // For ES2017 Async Generators, we produce:
        //
        // try {
        //   InitialYield;
        //   ...body...;
        // } catch (.catch) {
        //   %async_generator_reject(generator, .catch);
        // } finally {
        //   %_GeneratorClose(generator);
        // }
        //
        // - InitialYield yields the actual generator object.
        // - Any return statement inside the body will have its argument wrapped
        //   in an iterator result object with a "done" property set to `true`.
        // - If the generator terminates for whatever reason, we must close it.
        //   Hence the finally clause.
        // - BytecodeGenerator performs special handling for ReturnStatements in
        //   async generator functions, resolving the appropriate Promise with an
        //   "done" iterator result object containing a Promise-unwrapped value.

        // In async generator functions, when parameters are not simple,
        // a parameter initialization block will be added as the first block to the
        // AST. Since this block can throw synchronously, it should not be wrapped
        // in the following try-finally. We visit this block outside the try-finally
        // and remove it from the AST.
        let mut start: i32 = 0;
        if self.build_initialization_block_for_parameters_if_exist() {
            start = 1;
        }
        self.build_generator_object_variable_initialization();
        self.build_try_finally(
            move || {
                self.build_try_catch(
                    move || {
                        self.generate_body_statements(start);
                    },
                    move |context: Register| {
                        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                        let args = self.register_allocator().new_register_list(2);
                        // exception
                        self.builder()
                            .move_register(self.generator_object(), args.index(0))
                            .store_accumulator_in_register(args.index(1))
                            .load_the_hole()
                            .set_pending_message()
                            .call_runtime_with_args(FunctionId::InlineAsyncGeneratorReject, args);
                        self.execution_control().return_accumulator(NO_SOURCE_POSITION);
                    },
                    self.catch_prediction(),
                    Ptr::null(),
                );
            },
            move |body_continuation_token: Register, body_continuation_result: Register, message: Register| {
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let arg = self.register_allocator().new_register();
                self.builder()
                    .move_register(self.generator_object(), arg)
                    .call_runtime_with_arg(FunctionId::InlineGeneratorClose, arg);
            },
            self.catch_prediction(),
            Ptr::null(),
        );
    }

    pub unsafe fn generate_body_statements(&self, start: i32) {
        self.generate_body_statements_without_implicit_final_return(start);
        // Emit an implicit return instruction in case control flow can fall off the
        // end of the function without an explicit return being present on all paths.
        //
        // ControlScope is used instead of building the Return bytecode directly, as
        // the entire body is wrapped in a try-finally block for async generators.
        if !self.builder().remainder_of_block_is_dead() {
            self.builder().load_undefined();
            let pos = self.info().literal().return_position();
            if is_async_function(self.function_kind()) || is_module_with_top_level_await(self.function_kind()) {
                self.execution_control().async_return_accumulator(pos);
            } else {
                self.execution_control().return_accumulator(pos);
            }
        }
    }

    pub unsafe fn generate_body_statements_without_implicit_final_return(&self, start: i32) {
        let body = self.info().literal().body();
        if !self.closure_scope().is_null()
            && (self.closure_scope().has_using_declaration() || self.closure_scope().has_await_using_declaration())
        {
            self.build_dispose_scope(
                move || {
                    self.visit_statements(body, start);
                },
                self.closure_scope().has_await_using_declaration(),
            );
        } else {
            self.visit_statements(body, start);
        }
    }

    pub unsafe fn allocate_top_level_registers(&self) {
        if is_resumable_function(self.info().literal().kind()) {
            // Either directly use generator_object_var or allocate a new register for
            // the incoming generator object.
            let generator_object_var = self.closure_scope().generator_object_var();
            if matches!(generator_object_var.location(), VariableLocation::LOCAL) {
                self.m().incoming_new_target_or_generator = self.get_register_for_local_variable(generator_object_var);
            } else {
                self.m().incoming_new_target_or_generator = self.register_allocator().new_register();
            }
        } else if !self.closure_scope().new_target_var().is_null() {
            // Either directly use new_target_var or allocate a new register for
            // the incoming new target object.
            let new_target_var = self.closure_scope().new_target_var();
            if matches!(new_target_var.location(), VariableLocation::LOCAL) {
                self.m().incoming_new_target_or_generator = self.get_register_for_local_variable(new_target_var);
            } else {
                self.m().incoming_new_target_or_generator = self.register_allocator().new_register();
            }
        }
    }

    pub unsafe fn build_generator_prologue(&self) {
        rt::dcheck!(self.info().literal().suspend_count() > 0);
        self.m().generator_jump_table = self.builder().allocate_jump_table(self.info().literal().suspend_count(), 0);
        // If the generator is not undefined, this is a resume, so perform state
        // dispatch.
        self.builder().switch_on_generator_state(self.generator_object(), self.generator_jump_table);
        // Otherwise, fall-through to the ordinary function prologue, after which we
        // will run into the generator object creation and other extra code inserted
        // by the parser.
    }

    pub unsafe fn build_generator_epilogue(&self) {
        self.builder().trim_jump_table(self.generator_jump_table, self.suspend_count);
        check_eq!(
            self.suspend_count,
            self.generator_jump_table.size(),
            c"suspend_count_ == generator_jump_table_->size()"
        );
    }

    pub unsafe fn visit_block(&self, stmt: Ptr<Block>) {
        // Visit declarations and statements.
        let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(self.p(), stmt.scope()));
        if !stmt.scope().is_null() && stmt.scope().needs_context() {
            self.build_new_local_block_context(stmt.scope());
            rt::object!(
                scope = BytecodeGeneratorContextScope::construct(
                    self.p(),
                    stmt.scope(),
                    Register::new(Register::INVALID_INDEX)
                )
            );
            self.visit_block_maybe_dispose(stmt);
        } else {
            self.visit_block_maybe_dispose(stmt);
        }
    }

    pub unsafe fn visit_block_maybe_dispose(&self, stmt: Ptr<Block>) {
        if !stmt.scope().is_null()
            && (stmt.scope().has_using_declaration() || stmt.scope().has_await_using_declaration())
        {
            self.build_dispose_scope(
                move || {
                    self.visit_block_declarations_and_statements(stmt);
                },
                stmt.scope().has_await_using_declaration(),
            );
        } else {
            self.visit_block_declarations_and_statements(stmt);
        }
    }

    pub unsafe fn visit_block_declarations_and_statements(&self, stmt: Ptr<Block>) {
        rt::object!(block_builder = BlockBuilder::construct(self.builder(), self.block_coverage_builder, stmt.cast()));
        if !stmt.scope().is_null() {
            self.visit_declarations(stmt.scope().declarations());
        }
        if stmt.is_breakable() {
            rt::object!(
                execution_control = ControlScopeForBreakable::construct(self.p(), stmt.cast(), block_builder.cast())
            );
            {
                let _branch_elider =
                    rt::scoped(HoleCheckElisionMergeScopeBranch::new(execution_control.merge_elider()));
                self.visit_statements(stmt.statements(), 0);
            }
            execution_control.merge_elider().merge();
        } else {
            self.visit_statements(stmt.statements(), 0);
        }
    }

    pub unsafe fn visit_variable_declaration(&self, decl: Ptr<VariableDeclaration>) {
        let variable = decl.var();
        // Unused variables don't need to be visited.
        if !variable.is_used() {
            return;
        }
        match variable.location() {
            VariableLocation::UNALLOCATED | VariableLocation::MODULE => {
                unreachable!();
            }
            VariableLocation::LOCAL => {
                if variable.binding_needs_init() {
                    let destination = self.builder().local(variable.index());
                    self.builder().load_tdz_hole().store_accumulator_in_register(destination);
                }
            }
            VariableLocation::PARAMETER => {
                if variable.binding_needs_init() {
                    let destination = self.builder().parameter(variable.index());
                    self.builder().load_tdz_hole().store_accumulator_in_register(destination);
                }
            }
            // REPL let's are stored in script contexts. They get initialized
            // with the hole the same way as normal context allocated variables.
            VariableLocation::REPL_GLOBAL | VariableLocation::CONTEXT => {
                if variable.binding_needs_init() {
                    rt::dcheck!(0 == self.execution_context().context_chain_depth(variable.scope()));
                    self.builder().load_tdz_hole().store_context_slot(self.execution_context().reg(), variable, 0);
                }
            }
            VariableLocation::LOOKUP => {
                rt::dcheck!(matches!(variable.mode(), VariableMode::Dynamic));
                rt::dcheck!(!variable.binding_needs_init());
                let name = self.register_allocator().new_register();
                self.builder()
                    .load_literal_ast_raw_string(variable.raw_name())
                    .store_accumulator_in_register(name)
                    .call_runtime_with_arg(FunctionId::DeclareEvalVar, name);
            }
        }
    }

    pub unsafe fn visit_function_declaration(&self, decl: Ptr<FunctionDeclaration>) {
        let variable = decl.var();
        rt::dcheck!(
            matches!(variable.mode(), VariableMode::Let)
                || matches!(variable.mode(), VariableMode::Var)
                || matches!(variable.mode(), VariableMode::Dynamic)
        );
        // Unused variables don't need to be visited.
        if !variable.is_used() {
            return;
        }
        match variable.location() {
            VariableLocation::UNALLOCATED | VariableLocation::MODULE => {
                unreachable!();
            }
            VariableLocation::PARAMETER | VariableLocation::LOCAL => {
                self.visit_function_literal(decl.fun());
                self.build_variable_assignment(
                    variable,
                    TokenValue::Init,
                    HoleCheckMode::Elided,
                    LookupHoistingMode::Normal,
                );
            }
            VariableLocation::REPL_GLOBAL | VariableLocation::CONTEXT => {
                rt::dcheck!(0 == self.execution_context().context_chain_depth(variable.scope()));
                self.visit_function_literal(decl.fun());
                self.builder().store_context_slot(self.execution_context().reg(), variable, 0);
            }
            VariableLocation::LOOKUP => {
                let args = self.register_allocator().new_register_list(2);
                self.builder()
                    .load_literal_ast_raw_string(variable.raw_name())
                    .store_accumulator_in_register(args.index(0));
                self.visit_function_literal(decl.fun());
                self.builder()
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::DeclareEvalFunction, args);
            }
        }
        // DCHECK_IMPLIES(eager_inner_literals != nullptr && decl->fun()->should_eager_compile(),
        //     IsInEagerLiterals(decl->fun(), *eager_inner_literals));
    }

    pub unsafe fn visit_module_namespace_imports(&self) {
        if !self.closure_scope().is_module_scope() {
            return;
        }
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let module_request = self.register_allocator().new_register();
        let descriptor = self.closure_scope().as_module_scope_mut().module();
        let range = descriptor.namespace_imports();
        let begin = range.begin();
        let end = range.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let entry = *begin.deref();
                let var = self.closure_scope().lookup_in_module(entry.first);
                if !var.is_used() {
                    break 'next;
                }
                self.builder()
                    .load_literal(Smi::from_int(entry.second.module_request))
                    .store_accumulator_in_register(module_request)
                    .call_runtime_with_arg(FunctionId::GetModuleNamespace, module_request);
                self.build_variable_assignment(
                    var,
                    TokenValue::Init,
                    HoleCheckMode::Elided,
                    LookupHoistingMode::Normal,
                );
            }
            begin.inc();
        }
    }

    pub unsafe fn build_declare_call(&self, id: FunctionId) {
        if !self.top_level_builder().has_top_level_declaration() {
            return;
        }
        // DCHECK(!top_level_builder()->processed());
        self.top_level_builder().set_constant_pool_entry(self.builder().allocate_deferred_constant_pool_entry());
        // Emit code to declare globals.
        let args = self.register_allocator().new_register_list(2);
        self.builder()
            .load_constant_pool_entry(self.top_level_builder().constant_pool_entry())
            .store_accumulator_in_register(args.index(0))
            .move_register(Register::function_closure(), args.index(1))
            .call_runtime_with_args(id, args);
        self.top_level_builder().mark_processed();
    }

    /// Visiting function for declarations list and statements are overridden.
    pub unsafe fn visit_module_declarations(&self, decls: Ptr<ThreadedListBase<Declaration>>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let begin = decls.begin_mut();
        let end = decls.end_mut();
        while !begin.eq(end) {
            'next: {
                let decl = *begin.deref();
                let var = decl.var();
                if !var.is_used() {
                    break 'next;
                }
                if matches!(var.location(), VariableLocation::MODULE) {
                    if decl.is_function_declaration() {
                        rt::dcheck!(var.is_export());
                        let f = decl.cast::<FunctionDeclaration>();
                        self.add_to_eager_literals_if_eager(f.fun());
                        self.top_level_builder().record_module_function_declaration();
                    } else if var.is_export() && var.binding_needs_init() {
                        rt::dcheck!(decl.base.is_variable_declaration());
                        self.top_level_builder().record_module_variable_declaration();
                    }
                } else {
                    let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                    self.visit(decl.cast());
                }
            }
            begin.inc();
        }
        self.build_declare_call(FunctionId::DeclareModuleExports);
    }

    pub unsafe fn visit_global_declarations(&self, decls: Ptr<ThreadedListBase<Declaration>>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let begin = decls.begin_mut();
        let end = decls.end_mut();
        while !begin.eq(end) {
            let decl = *begin.deref();
            let var = decl.var();
            rt::dcheck!(var.is_used());
            if matches!(var.location(), VariableLocation::UNALLOCATED) {
                // var or function.
                if decl.is_function_declaration() {
                    self.top_level_builder().record_global_function_declaration();
                    let f = decl.cast::<FunctionDeclaration>();
                    self.add_to_eager_literals_if_eager(f.fun());
                } else {
                    self.top_level_builder().record_global_variable_declaration();
                }
            } else {
                // let or const. Handled in new_script_context.
                rt::dcheck!(decl.base.is_variable_declaration());
                rt::dcheck!(is_lexical_variable_mode(var.mode()));
            }
            begin.inc();
        }
        self.build_declare_call(FunctionId::DeclareGlobals);
    }

    pub unsafe fn visit_declarations(&self, declarations: Ptr<ThreadedListBase<Declaration>>) {
        let begin = declarations.begin_mut();
        let end = declarations.end_mut();
        while !begin.eq(end) {
            {
                let decl = *begin.deref();
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                self.visit(decl.cast());
            }
            begin.inc();
        }
    }

    // Helper to match a sequence of statements of the form:
    //   <Var>.prototype.<key> = <literal|function literal>
    // The first one in the sequence will assign <var>.
    // The subsequent ones must be about the same <var> to return true.

    pub unsafe fn is_prototype_assignment(
        &self,
        stmt: Ptr<Statement>,
        assignments: Ptr<unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>>>,
    ) -> bool {
        // The expression Statement is an assignment
        // ========================================
        let expr_stmt = stmt.as_expression_statement();
        if expr_stmt.is_null() {
            return false;
        }
        let assign = expr_stmt.expression().as_assignment();
        if assign.is_null() {
            return false;
        }
        let target = assign.target().cast::<AstNode>();
        let value = assign.value();
        rt::dcheck!(!target.is_null());
        rt::dcheck!(!value.is_null());
        if !matches!(assign.op(), TokenValue::Assign) {
            return false;
        }
        // The value (RHS) is something reasonable
        // =======================================
        if !value.is_literal() && !value.is_function_literal() {
            return false;
        }
        // The target (LHS) is a property
        // ==============================
        if !target.is_property() {
            return false;
        }
        let prop = target.as_property();
        if !prop.key().is_property_name() {
            return false;
        }
        let prop_str = prop.key().as_literal_mut().as_raw_string();
        if prop_str == self.ast_string_constants().proto_string()
            || prop_str == self.ast_string_constants().constructor_string()
        {
            return false;
        }
        // The target Object is the "prototype" property
        // =============================================
        if !prop.obj().is_property() {
            return false;
        }
        let proto_prop = prop.obj().as_property();
        if !proto_prop.key().is_string_literal()
            || self.ast_string_constants().prototype_string() != proto_prop.key().as_literal_mut().as_raw_string()
        {
            return false;
        }
        // Immediately on the left of "prototype" should be the leftmost object
        // ====================================================================
        if !proto_prop.obj().is_variable_proxy() {
            return false;
        }
        let tmp_var = proto_prop.obj().as_variable_proxy_mut().var();
        let loc = tmp_var.location();
        if !matches!(loc, VariableLocation::PARAMETER | VariableLocation::LOCAL)
            && !(matches!(loc, VariableLocation::CONTEXT)
                && matches!(tmp_var.maybe_assigned(), MaybeAssignedFlag::NotAssigned))
        {
            return false;
        }
        if !assignments.to_bool() {
            // This is the first prototype assignment in the sequence.
            assignments.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_with_args_prototype_assignments(
                    tmp_var,
                    proto_prop.obj().as_variable_proxy_mut().hole_check_mode(),
                    Ptr::to(&mut ZoneVector::<pair<Ptr<AstRawString>, Ptr<Expression>>>::new(self.zone())),
                ))
                .0,
            ));
            assignments.properties.reserve(8);
            raw_hash_set_2::<FlatHashSetPolicy<Ptr<AstRawString>>>::insert::<Ptr<AstRawString>, Ptr<AstRawString>, ()>(
                &assignments.duplicates,
                prop_str,
            );
        } else {
            if !raw_hash_set_2::<FlatHashSetPolicy<Ptr<AstRawString>>>::insert::<Ptr<AstRawString>, Ptr<AstRawString>, ()>(&assignments.duplicates, prop_str).second {
                return false;
            }
            if assignments.var != tmp_var {
                // This prototype assignment is about another var.
                return false;
            }
            // DCHECK_EQ((*assignments)->hole_check_mode, proto_prop->obj()->as_variable_proxy()->hole_check_mode());
        }
        // Success!
        assignments.properties.push_back(Ptr::to(&mut make_pair::<
            Ptr<Ptr<AstRawString>>,
            Ptr<Ptr<Expression>>,
            _,
            _,
            Ptr<AstRawString>,
            Ptr<Expression>,
        >(prop_str, value))); // This will be reused as part of an ObjectLiteral.
        true
    }

    #[inline(never)]
    pub unsafe fn visit_consecutive_prototype_assignments(
        &self,
        mut assignments: unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>>,
    ) {
        let _assignments = rt::guard(assignments.p());
        // Create a boiler plate object in the constant pool to be merged into the
        // proto.
        let entry = self.builder().allocate_deferred_constant_pool_entry();
        self.proto_assign_seq.push_back(Ptr::to(&mut make_pair::<
            Ptr<ProtoAssignmentSeqBuilder>,
            Ptr<usize>,
            _,
            _,
            Ptr<ProtoAssignmentSeqBuilder>,
            usize,
        >(
            self.zone().make_proto_assignment_seq_builder(assignments.properties.p()),
            entry,
        )));
        let props = self.proto_assign_seq.back_mut().first.properties();
        let mut first_idx: i32 = -1;
        for p in rt::each(props.begin(), props.end()) {
            let func = p.second.as_function_literal_mut();
            if !func.is_null() {
                let idx = self.get_new_closure_slot(func);
                rt::dcheck!(idx != -1);
                if first_idx == -1 {
                    first_idx = idx;
                }
                self.add_to_eager_literals_if_eager(func);
            }
        }
        // We need {first_idx} to be valid, even if it's unused.
        if first_idx == -1 {
            first_idx = 0;
        }
        // Load the variable whose prototype is to be set into the Accumulator.
        self.build_variable_load(assignments.var, assignments.hole_check_mode, TypeofMode::NotInside);
        // Merge in-place proto-def boilerplate object into the Accumulator.
        self.builder().set_prototype_properties(entry, first_idx as usize);
    }

    pub unsafe fn visit_statements(&self, statements: Ptr<ZoneList<Ptr<Statement>>>, start: i32) {
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        let mut stmt_idx = start;
        'outer: while stmt_idx < statements.length() {
            'next: {
                if V8_FLAGS.proto_assign_seq_opt.to_value() {
                    let mut proto_assign_idx = stmt_idx;
                    // {visit_statements} can be used for deep recursions, so this is a
                    // stack-friendly design: statically we only need one {unique_ptr}, and
                    // the actual storage is heap-allocated when it is needed.
                    rt::scoped!(unique_ptr<PrototypeAssignments, default_delete<PrototypeAssignments>>, assignments = unique_ptr::<PrototypeAssignments, default_delete<PrototypeAssignments>>::new());
                    while proto_assign_idx < statements.length()
                        && self.is_prototype_assignment(*statements.at(proto_assign_idx), assignments.p())
                    {
                        proto_assign_idx += 1;
                    }
                    let num_assignments = proto_assign_idx.wrapping_sub(stmt_idx);
                    if num_assignments >= V8_FLAGS.proto_assign_seq_opt_count.to_value() as i32 {
                        // DCHECK_EQ(static_cast<size_t>(num_assignments), assignments->properties.size());
                        self.visit_consecutive_prototype_assignments(unique_ptr::new_move(assignments.p()));
                        // The outer loop should now ignore
                        // these statements.
                        stmt_idx = proto_assign_idx.wrapping_sub(1);
                        rt::dcheck!(!self.builder().remainder_of_block_is_dead());
                        break 'next;
                    }
                }
                // Allocate an outer register allocations scope for the statement.
                let stmt = *statements.at(stmt_idx);
                // Allocate an outer register allocations scope for the statement.
                let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                self.visit(stmt.cast());
                if self.builder().remainder_of_block_is_dead() {
                    break 'outer;
                }
            }
            stmt_idx = stmt_idx.wrapping_add(1);
        }
    }

    pub unsafe fn visit_expression_statement(&self, stmt: Ptr<ExpressionStatement>) {
        self.builder().set_statement_position(stmt.cast(), true);
        self.visit_for_effect(stmt.expression());
    }

    pub unsafe fn visit_empty_statement(&self, stmt: Ptr<EmptyStatement>) {}

    pub unsafe fn visit_if_statement(&self, stmt: Ptr<IfStatement>) {
        rt::object!(
            conditional_builder = ConditionalControlFlowBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                stmt.base.base.p()
            )
        );
        self.builder().set_statement_position(stmt.cast(), true);
        if stmt.condition().to_boolean_is_true() {
            // Generate then block unconditionally as always true.
            conditional_builder.then();
            self.visit(stmt.then_statement().cast());
        } else if stmt.condition().to_boolean_is_false() {
            // Generate else block unconditionally if it exists.
            if stmt.has_else_statement() {
                conditional_builder.else_();
                self.visit(stmt.else_statement().cast());
            }
        } else {
            // TODO(oth): If then statement is BreakStatement or
            // ContinueStatement we can reduce number of generated
            // jump/jump_ifs here. See BasicLoops test.
            self.visit_for_test(
                stmt.condition(),
                conditional_builder.then_labels(),
                conditional_builder.else_labels(),
                TestFallthrough::Then,
            );
            let mut merge_elider = HoleCheckElisionMergeScope::new(self.p());
            {
                let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                conditional_builder.then();
                self.visit(stmt.then_statement().cast());
            }
            {
                let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                if stmt.has_else_statement() {
                    conditional_builder.jump_to_end();
                    conditional_builder.else_();
                    self.visit(stmt.else_statement().cast());
                }
            }
            merge_elider.merge();
        }
    }

    pub unsafe fn visit_sloppy_block_function_statement(&self, stmt: Ptr<SloppyBlockFunctionStatement>) {
        self.visit(stmt.statement().cast());
    }

    pub unsafe fn visit_continue_statement(&self, stmt: Ptr<ContinueStatement>) {
        self.allocate_block_coverage_slot_if_enabled(stmt.base.base.base.p(), SourceRangeKind::Continuation);
        self.builder().set_statement_position(stmt.base.base.p(), true);
        self.execution_control().continue_(stmt.target().base.base.p());
    }

    pub unsafe fn visit_break_statement(&self, stmt: Ptr<BreakStatement>) {
        self.allocate_block_coverage_slot_if_enabled(stmt.base.base.base.p(), SourceRangeKind::Continuation);
        self.builder().set_statement_position(stmt.base.base.p(), true);
        self.execution_control().break_(stmt.target().cast());
    }

    pub unsafe fn visit_return_statement(&self, stmt: Ptr<ReturnStatement>) {
        self.allocate_block_coverage_slot_if_enabled(stmt.base.base.base.p(), SourceRangeKind::Continuation);
        self.builder().set_statement_position(stmt.base.base.p(), true);
        self.visit_for_accumulator_value(stmt.expression());
        let mut return_position = stmt.end_position();
        if return_position == ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION {
            return_position = self.info().literal().return_position();
        }
        if stmt.is_async_return() {
            self.execution_control().async_return_accumulator(return_position);
        } else {
            self.execution_control().return_accumulator(return_position);
        }
    }

    pub unsafe fn visit_with_statement(&self, stmt: Ptr<WithStatement>) {
        self.builder().set_statement_position(stmt.cast(), true);
        self.visit_for_accumulator_value(stmt.expression());
        self.build_new_local_with_context(stmt.scope());
        self.visit_in_scope(stmt.statement(), stmt.scope());
    }
}

#[inline]
pub unsafe fn try_reduce_to_smi_switch_case_value(expr: Ptr<Expression>) -> optional_2<i32> {
    if expr.is_smi_literal() {
        return optional_2::from_value(expr.as_literal_mut().as_smi_literal().value());
    }
    if expr.is_literal() && expr.as_literal_mut().is_number() && expr.as_literal_mut().as_number() == 0.0 {
        return optional_2::from_value(0);
    }
    rt::dcheck!(
        !(expr.base.is_literal() && AstNode::as_literal_mut(&*expr).is_number())
            || !is_smi_double(AstNode::as_literal_mut(&*expr).as_number())
    );
    optional_2::new()
}

/// Is the range of Smi's small enough relative to number of cases?
#[inline]
pub unsafe fn is_spread_acceptable(spread: i32, ncases: i32) -> bool {
    spread < V8_FLAGS.switch_table_spread_threshold.to_value().wrapping_mul(ncases)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo {
    pub covered_cases: MapCaseClause,
    pub default_case: i32,
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn destroy(&self) { self.covered_cases.destroy_3::<allocator<TreeNodeCaseClause>>(); }

    pub const DEFAULT_NOT_FOUND: i32 = -1;

    #[inline]
    pub unsafe fn construct(&self) {
        self.covered_cases.construct();
        self.m().default_case = Self::DEFAULT_NOT_FOUND;
    }

    #[inline]
    pub unsafe fn default_exists(&self) -> bool { self.default_case != Self::DEFAULT_NOT_FOUND }

    #[inline]
    pub unsafe fn case_exists(&self, j: i32) -> bool {
        ne_tree_const_iterator(self.covered_cases.find(j.p()), self.covered_cases.end())
    }

    #[inline]
    pub unsafe fn case_exists_expression(&self, expr: Ptr<Expression>) -> bool {
        let j = try_reduce_to_smi_switch_case_value(expr);
        if !j.to_bool() {
            return false;
        }
        self.case_exists(*j.deref_mut())
    }

    /// Returns true if this clause represents a case value, but there already
    /// exists another clause with the same case value.
    #[inline]
    pub unsafe fn is_duplicate(&self, clause: Ptr<CaseClause>) -> bool {
        let j = try_reduce_to_smi_switch_case_value(clause.label());
        if !j.to_bool() {
            return false;
        }
        let it = self.covered_cases.find(j.deref_mut());
        if eq_tree_const_iterator(it, self.covered_cases.end()) {
            return false;
        }
        it.arrow().second != clause
    }

    #[inline]
    // DCHECK(!covered_cases.empty());
    pub unsafe fn min_case(&self) -> i32 { self.covered_cases.begin().arrow().first }

    #[inline]
    // DCHECK(!covered_cases.empty());
    pub unsafe fn max_case(&self) -> i32 { self.covered_cases.rbegin().arrow().first }
}

impl rt::Destroy for SwitchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchInfo) { SwitchInfo::destroy(&*this) }
}

/// Checks whether we should use a jump table to implement a switch operation.
pub unsafe fn is_switch_optimizable(stmt: Ptr<SwitchStatement>, info: Ptr<SwitchInfo>) -> bool {
    let cases = stmt.cases();
    let mut i: i32 = 0;
    while i < cases.length() {
        let clause = *cases.at(i);
        if !clause.is_default() {
            if !clause.label().is_literal() {
                // Don't consider Smi cases after a non-literal, because we
                // need to evaluate the non-literal.
                break;
            } else {
                let maybe_value = try_reduce_to_smi_switch_case_value(clause.label());
                if maybe_value.to_bool() {
                    info.covered_cases.insert_pair_move::<TreeNodeCaseClause, allocator<TreeNodeCaseClause>>(Ptr::to(
                        &mut pair::with_u1(*maybe_value.deref_mut(), clause),
                    ));
                }
            }
        }
        i += 1;
    }
    // This flag is not allowed to be <= 0.
    // DCHECK_GT(v8_flags.switch_table_min_cases, 0u);
    // GCC also jump-table optimizes switch statements with 6 cases or more.
    if info.covered_cases.size() >= V8_FLAGS.switch_table_min_cases.to_value() as usize {
        // Due to case spread will be used as the size of jump-table,
        // we need to check if it doesn't overflow by casting its
        // min and max bounds to int64_t, and calculate if the difference is less
        // than or equal to INT_MAX.
        let min = info.min_case() as isize;
        let max = info.max_case() as isize;
        let spread = max - min + 1;
        rt::dcheck!(spread > 0);
        // Check if casted spread is acceptable and doesn't overflow.
        if spread <= 2147483647 && is_spread_acceptable(spread as i32, cases.length()) {
            return true;
        }
    }
    // Invariant- covered_cases has all cases and only cases that will go in the
    // jump table.
    info.covered_cases.clear_2();
    false
}

impl BytecodeGenerator {
    // This adds a jump table optimization for switch statements with Smi cases.
    // If there are 5+ non-duplicate Smi clauses, and they are sufficiently compact,
    // we generate a jump table. In the fall-through path, we put the compare-jumps
    // for the non-Smi cases.

    // e.g.
    //
    // switch(x){
    //   case -0: out = 10;
    //   case 1: out = 11; break;
    //   case 0: out = 12; break;
    //   case 2: out = 13;
    //   case 3: out = 14; break;
    //   case 0.5: out = 15; break;
    //   case 4: out = 16;
    //   case y: out = 17;
    //   case 5: out = 18;
    //   default: out = 19; break;
    // }

    // becomes this pseudo-bytecode:

    //   lda x
    //   star r1
    //   test_type number
    //   jump_if_false @fallthrough
    //   ldar r1
    //   test_greater_than_or_equal_to smi_min
    //   jump_if_false @fallthrough
    //   ldar r1
    //   test_less_than_or_equal_to smi_max
    //   jump_if_false @fallthrough
    //   ldar r1
    //   bitwise_or 0
    //   star r2
    //   test_strict_equal r1
    //   jump_if_false @fallthrough
    //   ldar r2
    //   switch_on_smi {1: @case_1, 2: @case_2, 3: @case_3, 4: @case_4}
    // @fallthrough:
    //   jump_if_strict_equal -0.0 @case_minus_0.0
    //   jump_if_strict_equal 0.5  @case_0.5
    //   jump_if_strict_equal y    @case_y
    //   jump_if_strict_equal 5    @case_5
    //   jump @default
    // @case_minus_0.0:
    //   <out = 10>
    // @case_1
    //   <out = 11, break>
    // @case_0:
    //   <out = 12, break>
    // @case_2:
    //   <out = 13>
    // @case_3:
    //   <out = 14, break>
    // @case_0.5:
    //   <out = 15, break>
    // @case_4:
    //   <out = 16>
    // @case_y:
    //   <out = 17>
    // @case_5:
    //   <out = 18>
    // @default:
    //   <out = 19, break>

    pub unsafe fn visit_switch_statement(&self, stmt: Ptr<SwitchStatement>) {
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        // We need this scope because we visit for register values. We have to
        // maintain an execution result scope where registers can be allocated.
        let clauses = stmt.cases();
        self.builder().set_statement_position(stmt.base.base.p(), true);
        self.visit_for_accumulator_value(stmt.tag());
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        rt::object!(info = SwitchInfo::construct());
        let mut jump_table: Ptr<BytecodeJumpTable> = Ptr::null();
        let use_jump_table = is_switch_optimizable(stmt, info);
        // N_comp_cases is number of cases we will generate comparison jumps for.
        // Note we ignore duplicate cases, since they are very unlikely.

        let mut n_comp_cases = clauses.length();
        if use_jump_table {
            n_comp_cases = n_comp_cases.wrapping_sub(info.covered_cases.size() as i32);
            jump_table = self
                .builder()
                .allocate_jump_table(info.max_case().wrapping_sub(info.min_case()).wrapping_add(1), info.min_case());
        }
        // Are we still using any if-else bytecodes to evaluate the switch?
        let use_jumps = n_comp_cases != 0;
        // Does the comparison for non-jump table jumps need an elision scope?
        let mut jump_comparison_needs_hole_check_elision_scope = false;
        rt::object!(
            switch_builder =
                SwitchBuilder::construct(self.builder(), self.block_coverage_builder, stmt, n_comp_cases, jump_table)
        );
        rt::object!(scope = ControlScopeForBreakable::construct(self.p(), stmt.cast(), switch_builder.cast()));
        if use_jump_table {
            // Release temps so that they can be reused in clauses.
            let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            // This also fills empty slots in jump table.
            let r2 = self.register_allocator().new_register();
            let r1 = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(r1);
            self.builder().compare_type_of(LiteralFlag::Number);
            switch_builder.jump_to_fall_through_if_false();
            self.builder().load_accumulator_with_register(r1);
            // TODO(leszeks): Note these are duplicated range checks with the
            // SwitchOnSmi handler for the most part.

            self.builder().load_literal_f64(Smi::MIN_VALUE as f64);
            self.builder().store_accumulator_in_register(r2);
            self.builder().compare_operation(TokenValue::GreaterThanEq, r1, FEEDBACK_IS_EMBEDDED);
            switch_builder.jump_to_fall_through_if_false();
            self.builder().load_accumulator_with_register(r1);
            self.builder().load_literal_f64(Smi::MAX_VALUE as f64);
            self.builder().store_accumulator_in_register(r2);
            self.builder().compare_operation(TokenValue::LessThanEq, r1, FEEDBACK_IS_EMBEDDED);
            switch_builder.jump_to_fall_through_if_false();
            self.builder().load_accumulator_with_register(r1);
            self.builder().binary_operation_smi_literal(TokenValue::BitOr, Smi::from_int(0), FEEDBACK_IS_EMBEDDED);
            self.builder().store_accumulator_in_register(r2);
            self.builder().compare_operation(TokenValue::EqStrict, r1, FEEDBACK_IS_EMBEDDED);
            switch_builder.jump_to_fall_through_if_false();
            self.builder().load_accumulator_with_register(r2);
            switch_builder.emit_jump_table_if_exists(info.min_case(), info.max_case(), info.covered_cases.p());
            if use_jumps {
                // When using a jump table, the first jump comparison is conditionally
                // executed if the discriminant wasn't matched by anything in the jump
                // table, and so needs its own elision scope.
                jump_comparison_needs_hole_check_elision_scope = true;
                self.builder().load_accumulator_with_register(r1);
            }
        }
        let mut case_compare_ctr: i32 = 0;
        if use_jumps {
            let tag_holder = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(tag_holder);
            {
                // The comparisons linearly dominate, so no need to open a new elision
                // scope for each one.
                rt::scoped!(OptionalHoleCheckElisionScope, elider = OptionalHoleCheckElisionScope::new());
                let mut i: i32 = 0;
                while i < clauses.length() {
                    let clause = *clauses.at(i);
                    if clause.is_default() {
                        info.m().default_case = i;
                    } else if !info.case_exists_expression(clause.label()) {
                        if jump_comparison_needs_hole_check_elision_scope && !elider.to_bool() {
                            elider.emplace_with_arg_2::<Ptr<Self>, Ptr<Self>>(Ptr::to(&mut { self.p() }));
                        }
                        // Perform label comparison as if via '===' with tag.
                        self.visit_for_accumulator_value(clause.label());
                        self.builder().compare_operation(TokenValue::EqStrict, tag_holder, FEEDBACK_IS_EMBEDDED);
                        switch_builder.jump_to_case_if_true(ToBooleanMode::AlreadyBoolean, case_compare_ctr);
                        case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        // The second and subsequent non-default comparisons are always
                        // conditionally executed, and need an elision scope.
                        jump_comparison_needs_hole_check_elision_scope = true;
                    }
                    i += 1;
                }
            }
            self.register_allocator().release_register(tag_holder);
        }
        // For fall-throughs after comparisons (or out-of-range/non-Smi's for jump
        // tables).
        if info.default_exists() {
            switch_builder.jump_to_default();
        } else {
            switch_builder.break_();
        }
        case_compare_ctr = 0;
        let mut i: i32 = 0;
        while i < clauses.length() {
            {
                let clause = *clauses.at(i);
                if i != info.default_case {
                    if !info.is_duplicate(clause) {
                        let use_table = use_jump_table && info.case_exists_expression(clause.label());
                        if !use_table {
                            switch_builder.bind_case_target_for_compare_jump(case_compare_ctr, clause);
                            case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        } else {
                            // Use jump table if this is not a duplicate label.
                            switch_builder.bind_case_target_for_jump_table(
                                *(*Ptr::to(&mut try_reduce_to_smi_switch_case_value(clause.label()))).deref_move(),
                                clause,
                            );
                        }
                    }
                } else {
                    switch_builder.bind_default(clause);
                }
                // Regardless, generate code (in case of fall throughs).
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(scope.merge_elider()));
                self.visit_statements(clause.statements(), 0);
            }
            i += 1;
        }
        scope.merge_elider().merge_if(info.default_exists());
    }

    pub unsafe fn build_try_catch(
        &self,
        try_body_func: impl Fn() + Copy,
        catch_body_func: impl Fn(Register) + Copy,
        catch_prediction: CatchPrediction,
        stmt_for_coverage: Ptr<TryCatchStatement>,
    ) {
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        rt::scoped!(
            TryCatchBuilder,
            try_control_builder = TryCatchBuilder::new(
                self.builder(),
                if stmt_for_coverage.is_null() { Ptr::null() } else { self.block_coverage_builder },
                stmt_for_coverage,
                catch_prediction
            )
        );
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = self.register_allocator().new_register();
        self.builder().move_register(Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        try_control_builder.begin_try(context);
        let throw_tracker = ThrowTrackingScope::new(self.builder());
        let mut merge_elider = HoleCheckElisionMergeScope::new(self.p());
        {
            rt::object!(scope = ControlScopeForTryCatch::construct(self.p(), try_control_builder.p()));
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            //
            // try { x } catch (e) { }
            // use(x); <-- Still requires a TDZ check
            //
            // However, if both the try-block and the catch-block emit a hole check,
            // subsequent TDZ checks can be elided.
            //
            // try { x; } catch (e) { x; }
            // use(x); <-- TDZ check can be elided
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
            try_body_func();
        }
        let emit_catch = throw_tracker.has_emitted_throwing_bytecode() || !self.block_coverage_builder.is_null();
        try_control_builder.end_try(emit_catch);
        if emit_catch {
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
            catch_body_func(context);
            try_control_builder.end_catch();
        }
        merge_elider.merge();
    }

    pub unsafe fn build_try_finally(
        &self,
        try_body_func: impl Fn() + Copy,
        finally_body_func: impl Fn(Register, Register, Register) + Copy,
        catch_prediction: CatchPrediction,
        stmt_for_coverage: Ptr<TryFinallyStatement>,
    ) {
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::object!(
            try_control_builder = TryFinallyBuilder::construct(
                self.builder(),
                if stmt_for_coverage.is_null() { Ptr::null() } else { self.block_coverage_builder },
                stmt_for_coverage,
                catch_prediction
            )
        );
        // We keep a record of all paths that enter the finally-block to be able to
        // dispatch to the correct continuation point after the statements in the
        // finally-block have been evaluated.
        //
        // The try-finally construct can enter the finally-block in three ways:
        // 1. By exiting the try-block normally, falling through at the end.
        // 2. By exiting the try-block with a function-local control flow transfer
        //    (i.e. through break/continue/return statements).
        // 3. By exiting the try-block with a thrown exception.
        //
        // The result register semantics depend on how the block was entered:
        //  - ReturnStatement: It represents the return value being returned.
        //  - ThrowStatement: It represents the exception being thrown.
        //  - BreakStatement/ContinueStatement: Undefined and not used.
        //  - Falling through into finally-block: Undefined and not used.
        let token = self.register_allocator().new_register();
        let result = self.register_allocator().new_register();
        let message = self.register_allocator().new_register();
        self.builder().load_the_hole().store_accumulator_in_register(message);
        rt::local!(commands = DeferredCommands::construct(self.p(), token, result, message));
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = self.register_allocator().new_register();
        self.builder().move_register(Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        try_control_builder.begin_try(context);
        {
            rt::object!(scope = ControlScopeForTryFinally::construct(self.p(), try_control_builder, commands));
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            try_body_func();
        }
        try_control_builder.end_try();
        // Record fall-through and exception cases.
        if !self.builder().remainder_of_block_is_dead() {
            commands.record_fall_through_path();
        }
        try_control_builder.leave_try();
        try_control_builder.begin_handler();
        commands.record_handler_re_throw_path();
        try_control_builder.begin_finally();
        // Evaluate the finally-block.
        finally_body_func(token, result, message);
        try_control_builder.end_finally();
        // Dynamic dispatch after the finally-block.
        commands.apply_deferred_commands();
    }

    pub unsafe fn build_dispose_scope(&self, wrapped_func: impl Fn() + Copy, has_await_using: bool) {
        let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let _disposables_stack_scope = rt::scoped(DisposablesStackScope::new(self.p()));
        if has_await_using {
            self.set_catch_prediction(if self.info().scope().is_repl_mode_scope() {
                CatchPrediction::UNCAUGHT_ASYNC_AWAIT
            } else {
                CatchPrediction::ASYNC_AWAIT
            });
        }
        // Try block
        // Finally block
        self.build_try_finally(
            move || {
                wrapped_func();
            },
            move |body_continuation_token: Register, body_continuation_result: Register, message: Register| {
                if has_await_using {
                    let result_register = self.register_allocator().new_register();
                    let disposable_stack_register = self.register_allocator().new_register();
                    self.builder().move_register(self.current_disposables_stack(), disposable_stack_register);
                    rt::object!(
                        loop_builder =
                            LoopBuilder::construct(self.builder(), Ptr::null(), Ptr::null(), self.feedback_spec())
                    );
                    rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
                    {
                        let _allocation_scope_2 = rt::scoped(RegisterAllocationScope::new(self.p()));
                        let args = self.register_allocator().new_register_list(5);
                        self.builder()
                            .move_register(disposable_stack_register, args.index(0))
                            .move_register(body_continuation_token, args.index(1))
                            .move_register(body_continuation_result, args.index(2))
                            .move_register(message, args.index(3))
                            .load_literal(Smi::from_enum_disposable_stack_resources_type(
                                DisposableStackResourcesType::AtLeastOneAsync,
                            ))
                            .store_accumulator_in_register(args.index(4));
                        self.builder().call_runtime_with_args(FunctionId::DisposeDisposableStack, args);
                    }
                    self.builder()
                        .store_accumulator_in_register(result_register)
                        .load_true()
                        .compare_reference(result_register);
                    loop_builder.break_if_true(ToBooleanMode::ConvertToBoolean);
                    self.builder().load_accumulator_with_register(result_register);
                    self.build_try_catch(
                        move || {
                            self.build_await(NO_SOURCE_POSITION);
                        },
                        move |context: Register| {
                            let args = self.register_allocator().new_register_list(3);
                            // exception
                            self.builder()
                                .move_register(self.current_disposables_stack(), args.index(0))
                                .store_accumulator_in_register(args.index(1))
                                .load_the_hole()
                                .set_pending_message()
                                .store_accumulator_in_register(args.index(2))
                                .call_runtime_with_args(FunctionId::HandleExceptionsInDisposeDisposableStack, args);
                            self.builder().store_accumulator_in_register(disposable_stack_register);
                        },
                        self.catch_prediction(),
                        Ptr::null(),
                    );
                    loop_builder.bind_continue_target();
                } else {
                    let args = self.register_allocator().new_register_list(5);
                    self.builder()
                        .move_register(self.current_disposables_stack(), args.index(0))
                        .move_register(body_continuation_token, args.index(1))
                        .move_register(body_continuation_result, args.index(2))
                        .move_register(message, args.index(3))
                        .load_literal(Smi::from_enum_disposable_stack_resources_type(
                            DisposableStackResourcesType::AllSync,
                        ))
                        .store_accumulator_in_register(args.index(4));
                    self.builder().call_runtime_with_args(FunctionId::DisposeDisposableStack, args);
                }
            },
            self.catch_prediction(),
            Ptr::null(),
        );
    }

    pub unsafe fn build_optional_chain_with_else_func(
        &self,
        expression_func: impl Fn() + Copy,
        else_func: impl Fn() + Copy,
    ) {
        let mut done = BytecodeLabel::new();
        rt::object!(label_scope = OptionalChainNullLabelScope::construct(self.p()));
        expression_func();
        self.builder().jump(done.p());
        label_scope.labels().bind(self.builder());
        else_func();
        self.builder().bind(done.p());
    }

    /// Visit the body of a loop iteration.
    pub unsafe fn visit_iteration_body(&self, stmt: Ptr<IterationStatement>, loop_builder: Ptr<LoopBuilder>) {
        loop_builder.loop_body();
        rt::object!(execution_control = ControlScopeForIteration::construct(self.p(), stmt, loop_builder));
        {
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(execution_control.merge_elider()));
            self.visit(stmt.body().cast());
        }
        execution_control.merge_elider().merge();
        loop_builder.bind_continue_target();
    }

    pub unsafe fn visit_iteration_body_in_hole_check_elision_scope(
        &self,
        stmt: Ptr<IterationStatement>,
        loop_builder: Ptr<LoopBuilder>,
    ) {
        let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
        self.visit_iteration_body(stmt, loop_builder);
    }

    pub unsafe fn visit_do_while_statement(&self, stmt: Ptr<DoWhileStatement>) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                stmt.base.base.base.base.p(),
                self.feedback_spec()
            )
        );
        if stmt.cond().to_boolean_is_false() {
            // Since we know that the condition is false, we don't create a loop.
            // Therefore, we don't create a LoopScope (and thus we don't create a header
            // and a jump_to_header). However, we still need to iterate once through the
            // body.
            self.visit_iteration_body_in_hole_check_elision_scope(stmt.cast(), loop_builder);
        } else if stmt.cond().to_boolean_is_true() {
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
            self.visit_iteration_body_in_hole_check_elision_scope(stmt.cast(), loop_builder);
        } else {
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
            self.visit_iteration_body_in_hole_check_elision_scope(stmt.cast(), loop_builder);
            self.builder().set_expression_as_statement_position(stmt.cond(), true);
            rt::object!(loop_backbranch = BytecodeLabels::construct(self.zone()));
            if !loop_builder.break_labels().empty() {
                // The test may be conditionally executed if there was a break statement
                // inside the loop body, and therefore requires its own elision scope.
                let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
                self.visit_for_test(stmt.cond(), loop_backbranch, loop_builder.break_labels(), TestFallthrough::Then);
            } else {
                self.visit_for_test(stmt.cond(), loop_backbranch, loop_builder.break_labels(), TestFallthrough::Then);
            }
            loop_backbranch.bind(self.builder());
        }
    }

    pub unsafe fn visit_while_statement(&self, stmt: Ptr<WhileStatement>) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                stmt.base.base.base.base.p(),
                self.feedback_spec()
            )
        );
        if stmt.cond().to_boolean_is_false() {
            // If the condition is false there is no need to generate the loop.
            return;
        }
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
        if !stmt.cond().to_boolean_is_true() {
            self.builder().set_expression_as_statement_position(stmt.cond(), true);
            rt::object!(loop_body = BytecodeLabels::construct(self.zone()));
            self.visit_for_test(stmt.cond(), loop_body, loop_builder.break_labels(), TestFallthrough::Then);
            loop_body.bind(self.builder());
        }
        self.visit_iteration_body_in_hole_check_elision_scope(stmt.cast(), loop_builder);
    }

    pub unsafe fn visit_for_statement(&self, stmt: Ptr<ForStatement>) {
        if !stmt.init().is_null() {
            self.visit(stmt.init().cast());
        }
        rt::object!(
            loop_builder = LoopBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                stmt.base.base.base.base.p(),
                self.feedback_spec()
            )
        );
        if !stmt.cond().is_null() && stmt.cond().to_boolean_is_false() {
            // If the condition is known to be false there is no need to generate
            // body, next or condition blocks. Init block should be generated.
            return;
        }
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
        if !stmt.cond().is_null() && !stmt.cond().to_boolean_is_true() {
            self.builder().set_expression_as_statement_position(stmt.cond(), true);
            rt::object!(loop_body = BytecodeLabels::construct(self.zone()));
            self.visit_for_test(stmt.cond(), loop_body, loop_builder.break_labels(), TestFallthrough::Then);
            loop_body.bind(self.builder());
        }
        // C-style for loops' textual order differs from dominator order.
        //
        // for (INIT; TEST; NEXT) BODY
        // REST
        //
        //   has the dominator order of
        //
        // INIT dominates TEST dominates BODY dominates NEXT
        //   and
        // INIT dominates TEST dominates REST
        //
        // INIT and TEST are always evaluated and so do not have their own
        // HoleCheckElisionScope. BODY, like all iteration bodies, can contain control
        // flow like breaks or continues, has its own HoleCheckElisionScope. NEXT is
        // therefore conditionally evaluated and also so has its own
        // HoleCheckElisionScope.
        let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
        self.visit_iteration_body(stmt.cast(), loop_builder);
        if !stmt.next().is_null() {
            self.builder().set_statement_position(stmt.next(), true);
            self.visit(stmt.next().cast());
        }
    }

    pub unsafe fn visit_for_in_statement(&self, stmt: Ptr<ForInStatement>) {
        if stmt.subject().is_null_literal() || stmt.subject().is_undefined_literal() {
            // for_in generates lots of code, skip if it wouldn't produce any effects.
            return;
        }
        let mut subject_undefined_label = BytecodeLabel::new();
        let slot = self.feedback_spec().add_for_in_slot();
        // Prepare the state for executing for_in.
        self.builder().set_expression_as_statement_position(stmt.subject(), true);
        {
            let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(self.p(), stmt.subject_scope()));
            self.visit_for_accumulator_value(stmt.subject());
        }
        self.builder().jump_if_undefined_or_null(subject_undefined_label.p());
        let receiver = self.register_allocator().new_register();
        self.builder().to_object(receiver);
        // Used as kRegTriple and RegPair in ForInPrepare and ForInNext.
        let triple = self.register_allocator().new_register_list(3);
        let cache_length = triple.index(2);
        self.builder().for_in_enumerate(receiver);
        self.builder().for_in_prepare(triple, self.feedback_index(slot));
        // Set up loop counter
        let index = self.register_allocator().new_register();
        self.builder().load_literal(Smi::zero());
        self.builder().store_accumulator_in_register(index);
        // The loop
        {
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    self.builder(),
                    self.block_coverage_builder,
                    stmt.base.base.base.base.base.p(),
                    self.feedback_spec()
                )
            );
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            self.builder().set_expression_as_statement_position(stmt.each(), /* is_breakable= */ false);
            loop_builder.break_if_for_in_done(index, cache_length);
            self.builder().for_in_next(receiver, index, triple.truncate(2), self.feedback_index(slot));
            loop_builder.continue_if_undefined();
            // Assign accumulator value to the 'each' target.
            {
                rt::object!(scope = EffectResultScope::construct(self.p()));
                // Make sure to preserve the accumulator across the prepare_assignment_lhs
                // call.
                self.builder().set_expression_as_statement_position(stmt.each(), true);
                let lhs_data = self.prepare_assignment_lhs(stmt.each(), AccumulatorPreservingMode::Preserve);
                self.builder().set_expression_position(stmt.each());
                self.build_assignment(lhs_data.p(), TokenValue::Assign, LookupHoistingMode::Normal);
            }
            let cache_type = triple.index(0);
            rt::object!(scope = ForInScope::construct(self.p(), stmt, index, cache_type));
            self.visit_iteration_body(stmt.base.base.p(), loop_builder);
            self.builder().for_in_step(index);
        }
        self.builder().bind(subject_undefined_label.p());
    }

    /// Desugar a for-of statement into an application of the iteration protocol.
    ///
    /// for (EACH of SUBJECT) BODY
    ///
    ///   becomes
    ///
    /// iterator = %GetIterator(SUBJECT)
    /// try {
    ///
    ///   loop {
    ///     // Make sure we are considered 'done' if .next(), .done or .value fail.
    ///     done = true
    ///     value = iterator.next()
    ///     if (value.done) break;
    ///     value = value.value
    ///     done = false
    ///
    ///     EACH = value
    ///     BODY
    ///   }
    ///   done = true
    ///
    /// } catch(e) {
    ///   iteration_continuation = RETHROW
    /// } finally {
    ///   %FinalizeIteration(iterator, done, iteration_continuation)
    /// }
    pub unsafe fn visit_for_of_statement(&self, stmt: Ptr<ForOfStatement>) {
        rt::object!(effect_scope = EffectResultScope::construct(self.p()));
        self.builder().set_expression_as_statement_position(stmt.subject(), true);
        {
            let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(self.p(), stmt.subject_scope()));
            self.visit_for_accumulator_value(stmt.subject());
        }
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = self.build_get_iterator_record(stmt.type_());
        let next_result = self.register_allocator().new_register();
        let done = self.register_allocator().new_register();
        self.builder().load_false();
        self.builder().store_accumulator_in_register(done);
        // Try block.
        // Finally block.
        self.build_try_finally(
            {
                let iterator = iterator.p();
                move || {
                    rt::object!(
                        loop_builder = LoopBuilder::construct(
                            self.builder(),
                            self.block_coverage_builder,
                            stmt.base.base.base.base.base.p(),
                            self.feedback_spec()
                        )
                    );
                    rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
                    // This doesn't need a HoleCheckElisionScope because build_try_finally
                    // already makes one for try blocks.

                    self.builder().load_true().store_accumulator_in_register(done);
                    {
                        let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                        // Call the iterator's .next() method. Break from the loop if the
                        // `done` property is truthy, otherwise load the value from the
                        // iterator result and append the argument.
                        self.builder().set_expression_as_statement_position(stmt.each(), /* is_breakable */ false);
                        if V8_FLAGS.for_of_optimization.to_value() && !matches!(iterator.type_(), IteratorType::Async) {
                            let call_slot = self.feedback_spec().add_call_ic_slot();
                            self.feedback_spec().add_load_ic_slot(); // iterated_object_slot
                            self.feedback_spec().add_load_ic_slot(); // value_slot
                            self.feedback_spec().add_load_ic_slot(); // done_slot
                            self.builder()
                                .for_of_next(iterator.object(), iterator.next(), self.feedback_index(call_slot))
                                .store_accumulator_in_register(next_result);
                            // TODO(marja): Consider adding a BreakIfHole helper.
                            self.builder().load_the_hole().compare_reference(next_result);
                            loop_builder.break_if_true(ToBooleanMode::AlreadyBoolean);
                        } else {
                            self.build_iterator_next(iterator, next_result);
                            self.builder().load_named_property(
                                next_result,
                                self.ast_string_constants().done_string(),
                                self.feedback_index(self.feedback_spec().add_load_ic_slot()),
                            );
                            loop_builder.break_if_true(ToBooleanMode::ConvertToBoolean);
                            // value = value.value
                            self.builder().load_named_property(
                                next_result,
                                self.ast_string_constants().value_string(),
                                self.feedback_index(self.feedback_spec().add_load_ic_slot()),
                            );
                            self.builder().store_accumulator_in_register(next_result);
                        }
                        // done = false, before the assignment to each happens, so that done
                        // is false if the assignment throws.

                        // TODO(marja): consider removing "done" completely and passing
                        // next_result directly to build_finalize_iteration.
                        self.builder().load_false().store_accumulator_in_register(done);
                        // Assign to the 'each' target.
                        self.builder().set_expression_as_statement_position(stmt.each(), true);
                        let lhs_data = self.prepare_assignment_lhs(stmt.each(), AccumulatorPreservingMode::None);
                        self.builder().load_accumulator_with_register(next_result);
                        self.build_assignment(lhs_data.p(), TokenValue::Assign, LookupHoistingMode::Normal);
                    }
                    self.visit_iteration_body(stmt.base.base.p(), loop_builder);
                }
            },
            {
                let iterator = iterator.p();
                move |iteration_continuation_token: Register,
                      iteration_continuation_result: Register,
                      message: Register| {
                    // Finish the iteration in the finally block.
                    self.build_finalize_iteration(*iterator, done, iteration_continuation_token);
                }
            },
            self.catch_prediction(),
            Ptr::null(),
        );
    }

    pub unsafe fn visit_try_catch_statement(&self, stmt: Ptr<TryCatchStatement>) {
        // Update catch prediction tracking. The updated catch_prediction value lasts
        // until the end of the try_block in the AST node, and does not apply to the
        // catch_block.
        let outer_catch_prediction = self.catch_prediction();
        self.set_catch_prediction(stmt.get_catch_prediction(outer_catch_prediction));
        // Try body.
        // Catch body.
        self.build_try_catch(
            move || {
                self.visit(stmt.try_block().base.base.base.p());
                self.set_catch_prediction(outer_catch_prediction);
            },
            move |context: Register| {
                if !stmt.scope().is_null() {
                    // Create a catch scope that binds the exception.
                    self.build_new_local_catch_context(stmt.scope());
                    self.builder().store_accumulator_in_register(context);
                }
                // If requested, clear message object as we enter the catch block.
                if stmt.should_clear_exception(outer_catch_prediction) {
                    self.builder().load_the_hole().set_pending_message();
                }
                // Load the catch context into the accumulator.
                self.builder().load_accumulator_with_register(context);
                // Evaluate the catch-block.
                if !stmt.scope().is_null() {
                    self.visit_in_scope(stmt.catch_block().base.base.p(), stmt.scope());
                } else {
                    self.visit_block(stmt.catch_block());
                }
            },
            self.catch_prediction(),
            stmt,
        );
    }

    pub unsafe fn visit_try_finally_statement(&self, stmt: Ptr<TryFinallyStatement>) {
        // Try block.
        // Finally block.
        self.build_try_finally(
            move || {
                self.visit(stmt.try_block().base.base.base.p());
            },
            move |body_continuation_token: Register, body_continuation_result: Register, message: Register| {
                self.visit(stmt.finally_block().base.base.base.p());
            },
            self.catch_prediction(),
            stmt,
        );
    }

    pub unsafe fn visit_debugger_statement(&self, stmt: Ptr<DebuggerStatement>) {
        self.builder().set_statement_position(stmt.cast(), true);
        self.builder().debugger();
    }

    pub unsafe fn visit_function_literal(&self, expr: Ptr<FunctionLiteral>) {
        check_lt!(
            self.info.literal().function_literal_id(),
            expr.function_literal_id(),
            c"info_->literal()->function_literal_id() < expr->function_literal_id()"
        );
        check_eq!(expr.scope().outer_scope(), self.current_scope(), c"expr->scope()->outer_scope() == current_scope()");
        let flags = CreateClosureFlags::encode(self.closure_scope().is_function_scope());
        let entry = self.builder().allocate_deferred_constant_pool_entry();
        self.builder().create_closure(entry, self.get_new_closure_slot(expr), flags as i32);
        self.function_literals.push_back(Ptr::to(&mut make_pair::<
            Ptr<Ptr<FunctionLiteral>>,
            Ptr<usize>,
            _,
            _,
            Ptr<FunctionLiteral>,
            usize,
        >(expr, entry)));
        self.add_to_eager_literals_if_eager(expr);
    }

    pub unsafe fn add_to_eager_literals_if_eager(&self, literal: Ptr<FunctionLiteral>) {
        // Only parallel compile when there's a script (not the case for source
        // position collection).
        if !self.script.base.is_null() && literal.should_parallel_compile() {
            // If we should normally be eagerly compiling this function, we must be here
            // because of post_parallel_compile_tasks_for_eager_toplevel.
            // DCHECK_IMPLIES(literal->should_eager_compile(),
            //     info()->flags().post_parallel_compile_tasks_for_eager_toplevel());
            // There exists a lazy compile dispatcher.
            rt::dcheck!(!self.info().dispatcher().is_null());
            // There exists a cloneable character stream.
            rt::dcheck!(self.info().character_stream().can_be_cloned_for_parallel_access());
            rt::object!(scope = UnparkedScopeIfOnBackground::construct(self.local_isolate));
            // If there doesn't already exist a SharedFunctionInfo for this function,
            // then create one and enqueue it. Otherwise, we're reparsing (e.g. for the
            // debugger, source position collection, call printing, recompile after
            // flushing, etc.) and don't want to over-compile.
            let shared_info = Compiler::get_shared_function_info_local_isolate(
                literal,
                DirectHandle::from_handle(self.script),
                self.local_isolate,
            );
            if !shared_info.is_compiled() {
                self.info().dispatcher().enqueue(
                    self.local_isolate,
                    indirect_handle_with_isolate_local_isolate(shared_info, self.local_isolate),
                    (*self.info().character_stream()).clone(),
                );
            }
        } else if !self.eager_inner_literals.is_null() && literal.should_eager_compile() {
            // DCHECK(!IsInEagerLiterals(literal, *eager_inner_literals));
            rt::dcheck!(!literal.should_parallel_compile());
            self.eager_inner_literals.push_back_copy(literal);
        }
    }

    pub unsafe fn build_class_literal(&self, expr: Ptr<ClassLiteral>, name: Register) {
        let class_boilerplate_entry = self.builder().allocate_deferred_constant_pool_entry();
        self.class_literals.push_back(Ptr::to(&mut make_pair::<
            Ptr<Ptr<ClassLiteral>>,
            Ptr<usize>,
            _,
            _,
            Ptr<ClassLiteral>,
            usize,
        >(expr, class_boilerplate_entry)));
        self.visit_declarations(expr.scope().declarations());
        let class_constructor = self.register_allocator().new_register();
        // Create the class brand symbol and store it on the context during class
        // evaluation. This will be stored in the instance later in the constructor.
        // We do this early so that invalid access to private methods or accessors
        // in computed property keys throw.
        if !expr.scope().brand().is_null() {
            let brand = self.register_allocator().new_register();
            let class_name: Ptr<AstRawString> = if !expr.scope().class_variable().is_null() {
                expr.scope().class_variable().raw_name()
            } else {
                self.ast_string_constants().anonymous_string()
            };
            self.builder()
                .load_literal_ast_raw_string(class_name)
                .store_accumulator_in_register(brand)
                .call_runtime_with_arg(FunctionId::CreatePrivateBrandSymbol, brand);
            self.register_allocator().release_register(brand);
            self.build_variable_assignment(
                expr.scope().brand(),
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        rt::object!(private_accessors = AccessorTable::<ClassLiteralProperty>::construct(self.zone()));
        let mut i: i32 = 0;
        while i < expr.private_members().length() {
            let property = *expr.private_members().at(i);
            rt::dcheck!(property.is_private());
            match property.kind() {
                ClassLiteralPropertyKind::FIELD => {
                    // Initialize the private field variables early.
                    // Create the private name symbols for fields during class
                    // evaluation and store them on the context. These will be
                    // used as keys later during instance or static initialization.
                    let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                    let private_name = self.register_allocator().new_register();
                    self.visit_for_register_value_with_destination(property.key(), private_name);
                    self.builder()
                        .load_literal_ast_raw_string(property.key().as_literal_mut().as_raw_property_name())
                        .store_accumulator_in_register(private_name)
                        .call_runtime_with_arg(FunctionId::CreatePrivateNameSymbol, private_name);
                    rt::dcheck!(!property.private_name_var().is_null());
                    self.build_variable_assignment(
                        property.private_name_var(),
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                }
                ClassLiteralPropertyKind::METHOD => {
                    let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                    self.visit_for_accumulator_value(property.value());
                    self.build_variable_assignment(
                        property.private_name_var(),
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                }
                // Collect private accessors into a table to merge the creation of
                // those closures later.
                ClassLiteralPropertyKind::GETTER => {
                    let key = property.key().as_literal_mut();
                    // DCHECK_NULL(private_accessors.LookupOrInsert(key)->getter);
                    private_accessors.lookup_or_insert(key).m().getter = property;
                }
                ClassLiteralPropertyKind::SETTER => {
                    let key = property.key().as_literal_mut();
                    // DCHECK_NULL(private_accessors.LookupOrInsert(key)->setter);
                    private_accessors.lookup_or_insert(key).m().setter = property;
                }
                ClassLiteralPropertyKind::AUTO_ACCESSOR => {
                    let key = property.key().as_literal_mut();
                    let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                    let accessor_storage_private_name = self.register_allocator().new_register();
                    let accessor_storage_private_name_var =
                        property.auto_accessor_info().accessor_storage_name_proxy().var();
                    // We reuse the already internalized
                    // ".accessor-storage-<accessor_number>" strings that were defined in
                    // the parser instead of the "<name>accessor storage" string from the
                    // spec. The downsides are that is that these are the property names
                    // that will show up in devtools and in error messages.
                    // Additionally, a property can share a name with the corresponding
                    // property of their parent class, i.e. for classes defined as
                    // "class C {accessor x}" and "class D extends C {accessor y}",
                    // if "d = new D()", then d.x and d.y will share the name
                    // ".accessor-storage-0", (but a different private symbol).
                    // TODO(42202709): Get to a resolution on how to handle this naming
                    // issue before shipping the feature.
                    self.builder()
                        .load_literal_ast_raw_string(accessor_storage_private_name_var.raw_name())
                        .store_accumulator_in_register(accessor_storage_private_name)
                        .call_runtime_with_arg(FunctionId::CreatePrivateNameSymbol, accessor_storage_private_name);
                    self.build_variable_assignment(
                        accessor_storage_private_name_var,
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                    let accessor_pair = private_accessors.lookup_or_insert(key);
                    rt::dcheck!(accessor_pair.getter.is_null());
                    accessor_pair.m().getter = property;
                    rt::dcheck!(accessor_pair.setter.is_null());
                    accessor_pair.m().setter = property;
                }
            }
            i += 1;
        }
        // Define private accessors early, using only a single call to the runtime for
        // each pair of corresponding getters and setters, in the order the first
        // component is declared.
        let range = private_accessors.ordered_accessors();
        for accessors in rt::values(range.begin().__i, range.end().__i) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let accessors_reg = self.register_allocator().new_register_list(2);
            let getter = accessors.second.getter;
            let setter = accessors.second.setter;
            let accessor_pair_var: Ptr<Variable> =
                if !getter.is_null() && matches!(getter.kind(), ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                    rt::dcheck!(setter == getter);
                    let auto_accessor_info = getter.auto_accessor_info();
                    self.visit_for_register_value_with_destination(
                        auto_accessor_info.generated_getter().cast(),
                        accessors_reg.index(0),
                    );
                    self.visit_for_register_value_with_destination(
                        auto_accessor_info.generated_setter().cast(),
                        accessors_reg.index(1),
                    );
                    auto_accessor_info.property_private_name_proxy().var()
                } else {
                    self.visit_literal_accessor(getter.cast(), accessors_reg.index(0));
                    self.visit_literal_accessor(setter.cast(), accessors_reg.index(1));
                    if !getter.is_null() { getter.private_name_var() } else { setter.private_name_var() }
                };
            self.builder().call_runtime_with_args(FunctionId::CreatePrivateAccessors, accessors_reg);
            rt::dcheck!(!accessor_pair_var.is_null());
            self.build_variable_assignment(
                accessor_pair_var,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut args = self.register_allocator().new_growable_register_list();
            let class_boilerplate = self.register_allocator().grow_register_list(args.p());
            let class_constructor_in_args = self.register_allocator().grow_register_list(args.p());
            let super_class = self.register_allocator().grow_register_list(args.p());
            rt::dcheck!(ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX as i32 == args.register_count());
            {
                let _heritage = rt::scoped(HeritageParsingScope::new(expr.scope()));
                self.visit_for_accumulator_value_or_the_hole(expr.extends());
            }
            self.builder().store_accumulator_in_register(super_class);
            self.visit_function_literal(expr.constructor());
            self.builder()
                .store_accumulator_in_register(class_constructor)
                .move_register(class_constructor, class_constructor_in_args)
                .load_constant_pool_entry(class_boilerplate_entry)
                .store_accumulator_in_register(class_boilerplate);
            // Create computed names and method values nodes to store into the literal.
            let mut i: i32 = 0;
            while i < expr.public_members().length() {
                'next: {
                    let property = *expr.public_members().at(i);
                    if property.is_computed_name() {
                        let key = self.register_allocator().grow_register_list(args.p());
                        self.builder().set_expression_as_statement_position(property.key(), true);
                        self.build_load_property_key(property.cast(), key);
                        if property.is_static() {
                            // The static prototype property is read only. We handle the non
                            // computed property name case in the parser. Since this is the only
                            // case where we need to check for an own read only property we
                            // special case this so we do not need to do this for every property.

                            let mut done = BytecodeLabel::new();
                            self.builder()
                                .load_literal_ast_raw_string(self.ast_string_constants().prototype_string())
                                .compare_operation(TokenValue::EqStrict, key, FEEDBACK_IS_EMBEDDED)
                                .jump_if_false(ToBooleanMode::AlreadyBoolean, done.p())
                                .call_runtime(FunctionId::ThrowStaticPrototypeError)
                                .bind(done.p());
                        }
                        if matches!(property.kind(), ClassLiteralPropertyKind::FIELD) {
                            rt::dcheck!(!property.is_private());
                            // Initialize field's name variable with the computed name.
                            rt::dcheck!(!property.computed_name_var().is_null());
                            self.builder().load_accumulator_with_register(key);
                            self.build_variable_assignment(
                                property.computed_name_var(),
                                TokenValue::Init,
                                HoleCheckMode::Elided,
                                LookupHoistingMode::Normal,
                            );
                        }
                    }
                    rt::dcheck!(!property.is_private());
                    if matches!(property.kind(), ClassLiteralPropertyKind::FIELD) {
                        // We don't compute field's value here, but instead do it in the
                        // initializer function.
                        break 'next;
                    }
                    if matches!(property.kind(), ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                        {
                            let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                            let name_register = self.register_allocator().new_register();
                            let accessor_storage_private_name_var =
                                property.auto_accessor_info().accessor_storage_name_proxy().var();
                            self.builder()
                                .load_literal_ast_raw_string(accessor_storage_private_name_var.raw_name())
                                .store_accumulator_in_register(name_register)
                                .call_runtime_with_arg(FunctionId::CreatePrivateNameSymbol, name_register);
                            self.build_variable_assignment(
                                accessor_storage_private_name_var,
                                TokenValue::Init,
                                HoleCheckMode::Elided,
                                LookupHoistingMode::Normal,
                            );
                        }
                        let getter = self.register_allocator().grow_register_list(args.p());
                        let setter = self.register_allocator().grow_register_list(args.p());
                        let auto_accessor_info = property.auto_accessor_info();
                        self.visit_for_register_value_with_destination(
                            auto_accessor_info.generated_getter().cast(),
                            getter,
                        );
                        self.visit_for_register_value_with_destination(
                            auto_accessor_info.generated_setter().cast(),
                            setter,
                        );
                        break 'next;
                    }
                    let value = self.register_allocator().grow_register_list(args.p());
                    self.visit_for_register_value_with_destination(property.value(), value);
                }
                i += 1;
            }
            self.builder().call_runtime_with_args(FunctionId::DefineClass, args);
        }
        // Assign to the home object variable. Accumulator already contains the
        // prototype.
        let home_object_variable = expr.home_object();
        if !home_object_variable.is_null() {
            rt::dcheck!(home_object_variable.is_used());
            rt::dcheck!(home_object_variable.is_context_slot());
            self.build_variable_assignment(
                home_object_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        let static_home_object_variable = expr.static_home_object();
        if !static_home_object_variable.is_null() {
            rt::dcheck!(static_home_object_variable.is_used());
            rt::dcheck!(static_home_object_variable.is_context_slot());
            self.builder().load_accumulator_with_register(class_constructor);
            self.build_variable_assignment(
                static_home_object_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        // Assign to class variable.
        let class_variable = expr.scope().class_variable();
        if !class_variable.is_null() && class_variable.is_used() {
            rt::dcheck!(class_variable.is_stack_local() || class_variable.is_context_slot());
            self.builder().load_accumulator_with_register(class_constructor);
            self.build_variable_assignment(
                class_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        if !expr.instance_members_initializer_function().is_null() {
            self.visit_for_accumulator_value(expr.instance_members_initializer_function().cast());
            let slot = self.feedback_spec().add_store_ic_slot(self.language_mode());
            self.builder()
                .store_class_fields_initializer(class_constructor, self.feedback_index(slot))
                .load_accumulator_with_register(class_constructor);
        }
        if !expr.static_initializer().is_null() {
            // TODO(gsathya): This can be optimized away to be a part of the
            // class boilerplate in the future. The name argument can be
            // passed to the define_class runtime function and have it set
            // there.
            // TODO(v8:13451): Alternatively, port set_function_name to an ic so that we
            // can replace the runtime call to a dedicate bytecode here.
            if name.is_valid() {
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let mut args = self.register_allocator().new_register_list(2);
                self.builder()
                    .move_register(class_constructor, args.index(0))
                    .move_register(name, args.index(1))
                    .call_runtime_with_args(FunctionId::SetFunctionName, args);
            }
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut args = self.register_allocator().new_register_list(1);
            let initializer = self.visit_for_register_value(expr.static_initializer().cast());
            self.builder().move_register(class_constructor, args.index(0)).call_property(
                initializer,
                args,
                self.feedback_index(self.feedback_spec().add_call_ic_slot()),
            );
        }
        self.builder().load_accumulator_with_register(class_constructor);
    }

    pub unsafe fn visit_class_literal(&self, expr: Ptr<ClassLiteral>) {
        self.visit_class_literal_with_name(expr, Register::invalid_value());
    }

    pub unsafe fn visit_class_literal_with_name(&self, expr: Ptr<ClassLiteral>, name: Register) {
        let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(self.p(), expr.scope().cast()));
        rt::dcheck!(!expr.scope().is_null());
        if expr.scope().needs_context() {
            // Make sure to associate the source position for the class
            // after the block context is created. Otherwise we have a mismatch
            // between the scope and the context, where we already are in a
            // block context for the class, but not yet in the class scope. Only do
            // this if the current source position is inside the class scope though.
            // For example:
            //  * `var x = class {};` will break on `class` which is inside
            //    the class scope, so we expect the BlockContext to be pushed.
            //
            //  * `new class x {};` will break on `new` which is outside the
            //    class scope, so we expect the BlockContext to not be pushed yet.
            let source_info = self.builder().maybe_pop_source_position(expr.scope().start_position());
            self.build_new_local_block_context(expr.scope().cast());
            rt::object!(
                scope = BytecodeGeneratorContextScope::construct(
                    self.p(),
                    expr.scope().cast(),
                    Register::new(Register::INVALID_INDEX)
                )
            );
            if source_info.to_bool() {
                self.builder().push_source_position(Ptr::to(&mut { *source_info.deref_mut_2() }));
            }
            self.build_class_literal(expr, name);
        } else {
            self.build_class_literal(expr, name);
        }
    }

    pub unsafe fn build_class_property(&self, property: Ptr<ClassLiteralProperty>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let mut key = Register::new(Register::INVALID_INDEX);
        // Private methods are not initialized in build_class_property.
        rt::dcheck!(
            !property.is_private()
                || (matches!(property.kind(), ClassLiteralPropertyKind::FIELD) || property.is_auto_accessor())
        );
        self.builder().set_expression_position(property.key());
        let is_literal_store = property.key().is_property_name()
            && !property.is_computed_name()
            && !property.is_private()
            && !property.is_auto_accessor();
        if !is_literal_store {
            key = self.register_allocator().new_register();
            if property.is_auto_accessor() {
                let var = property.auto_accessor_info().accessor_storage_name_proxy().var();
                rt::dcheck!(!var.is_null());
                self.build_variable_load(var, HoleCheckMode::Elided, TypeofMode::NotInside);
                self.builder().store_accumulator_in_register(key);
            } else if property.is_computed_name() {
                rt::dcheck!(matches!(property.kind(), ClassLiteralPropertyKind::FIELD));
                rt::dcheck!(!property.is_private());
                let var = property.computed_name_var();
                rt::dcheck!(!var.is_null());
                // The computed name is already evaluated and stored in a variable at
                // class definition time.
                self.build_variable_load(var, HoleCheckMode::Elided, TypeofMode::NotInside);
                self.builder().store_accumulator_in_register(key);
            } else if property.is_private() {
                let private_name_var = property.private_name_var();
                rt::dcheck!(!private_name_var.is_null());
                self.build_variable_load(private_name_var, HoleCheckMode::Elided, TypeofMode::NotInside);
                self.builder().store_accumulator_in_register(key);
            } else {
                self.visit_for_register_value_with_destination(property.key(), key);
            }
        }
        self.builder().set_expression_as_statement_position(property.value(), true);
        if is_literal_store {
            self.visit_for_accumulator_value(property.value());
            let slot = self.feedback_spec().add_define_named_own_ic_slot();
            self.builder().define_named_own_property(
                self.builder().receiver(),
                property.key().as_literal_mut().as_raw_property_name(),
                self.feedback_index(slot),
            );
        } else {
            let flags = DefineKeyedOwnPropertyFlags::from_flag_define_keyed_own_property_flag(
                DefineKeyedOwnPropertyFlag::NoFlags,
            );
            if property.needs_set_function_name() {
                // Static class fields require the name property to be set on
                // the class, meaning we can't wait until the
                // define_keyed_own_property call later to set the name.
                if property.value().is_class_literal()
                    && !property.value().as_class_literal_mut().static_initializer().is_null()
                {
                    self.visit_class_literal_with_name(property.value().as_class_literal_mut(), key);
                } else {
                    self.visit_for_accumulator_value(property.value());
                    flags.bitor_assign(DefineKeyedOwnPropertyFlag::SetFunctionName);
                }
            } else {
                self.visit_for_accumulator_value(property.value());
            }
            let slot = self.feedback_spec().add_define_keyed_own_ic_slot();
            self.builder().define_keyed_own_property(self.builder().receiver(), key, flags, self.feedback_index(slot));
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(&self, stmt: Ptr<InitializeClassMembersStatement>) {
        let mut i: i32 = 0;
        while i < stmt.fields().length() {
            self.build_class_property(*stmt.fields().at(i));
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        &self,
        stmt: Ptr<InitializeClassStaticElementsStatement>,
    ) {
        let mut i: i32 = 0;
        while i < stmt.elements().length() {
            let element = *stmt.elements().at(i);
            match element.kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    self.build_class_property(element.property());
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    self.visit_block(element.static_block());
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(&self, stmt: Ptr<AutoAccessorGetterBody>) {
        self.build_variable_load(stmt.name_proxy().var(), HoleCheckMode::Elided, TypeofMode::NotInside);
        self.builder().load_keyed_property(
            self.builder().receiver(),
            self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()),
        );
        self.build_return(stmt.position());
    }

    pub unsafe fn visit_auto_accessor_setter_body(&self, stmt: Ptr<AutoAccessorSetterBody>) {
        let key = self.register_allocator().new_register();
        let value = self.builder().parameter(0);
        let slot = self.feedback_spec().add_keyed_store_ic_slot(self.language_mode());
        self.build_variable_load(stmt.name_proxy().var(), HoleCheckMode::Elided, TypeofMode::NotInside);
        self.builder().store_accumulator_in_register(key).load_accumulator_with_register(value).set_keyed_property(
            self.builder().receiver(),
            key,
            self.feedback_index(slot),
            self.language_mode(),
        );
    }

    pub unsafe fn build_invalid_property_access(&self, tmpl: MessageTemplate, property: Ptr<Property>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let name = property.key().as_variable_proxy_mut().raw_name();
        let args = self.register_allocator().new_register_list(2);
        self.builder()
            .load_literal(Smi::from_enum_message_template(tmpl))
            .store_accumulator_in_register(args.index(0))
            .load_literal_ast_raw_string(name)
            .store_accumulator_in_register(args.index(1))
            .call_runtime_with_args(FunctionId::NewTypeError, args)
            .throw();
    }

    pub unsafe fn build_private_brand_initialization(&self, receiver: Register, brand: Ptr<Variable>) {
        self.build_variable_load(brand, HoleCheckMode::Elided, TypeofMode::NotInside);
        let depth = self.execution_context().context_chain_depth(brand.scope());
        let class_context = self.execution_context().previous(depth);
        if !class_context.is_null() {
            let brand_reg = self.register_allocator().new_register();
            let slot = self.feedback_spec().add_define_keyed_own_ic_slot();
            self.builder()
                .store_accumulator_in_register(brand_reg)
                .load_accumulator_with_register(class_context.reg())
                .define_keyed_own_property(
                    receiver,
                    brand_reg,
                    DefineKeyedOwnPropertyFlags::from_flag_define_keyed_own_property_flag(
                        DefineKeyedOwnPropertyFlag::NoFlags,
                    ),
                    self.feedback_index(slot),
                );
        } else {
            // We are in the slow case where super() is called from a nested
            // arrow function or an eval(), so the class scope context isn't
            // tracked in a context register in the stack, and we have to
            // walk the context chain from the runtime to find it.
            rt::dcheck!(Scope::outer_scope(&*self.info().literal().scope()) != brand.scope());
            let brand_args = self.register_allocator().new_register_list(4);
            self.builder()
                .store_accumulator_in_register(brand_args.index(1))
                .move_register(receiver, brand_args.index(0))
                .move_register(self.execution_context().reg(), brand_args.index(2))
                .load_literal(Smi::from_int(depth))
                .store_accumulator_in_register(brand_args.index(3))
                .call_runtime_with_args(FunctionId::AddPrivateBrand, brand_args);
        }
    }

    pub unsafe fn build_instance_member_initialization(&self, constructor: Register, instance: Register) {
        let args = self.register_allocator().new_register_list(1);
        let initializer = self.register_allocator().new_register();
        let slot = self.feedback_spec().add_load_ic_slot();
        let mut done = BytecodeLabel::new();
        // TODO(gsathya): This jump can be elided for the base
        // constructor and derived constructor. This is only required
        // when called from an arrow function.
        self.builder()
            .load_class_fields_initializer(constructor, self.feedback_index(slot))
            .jump_if_undefined(done.p())
            .store_accumulator_in_register(initializer)
            .move_register(instance, args.index(0))
            .call_property(initializer, args, self.feedback_index(self.feedback_spec().add_call_ic_slot()))
            .bind(done.p());
    }

    pub unsafe fn visit_native_function_literal(&self, expr: Ptr<NativeFunctionLiteral>) {
        let entry = self.builder().allocate_deferred_constant_pool_entry();
        // Native functions don't use argument adaption and so have the special
        // kDontAdaptArgumentsSentinel as their parameter count.
        let index = self.feedback_spec().add_create_closure_parameter_count(kDontAdaptArgumentsSentinel);
        let flags = CreateClosureFlags::encode(false);
        self.builder().create_closure(entry, index, flags as i32);
        self.native_function_literals.push_back(Ptr::to(&mut make_pair::<
            Ptr<Ptr<NativeFunctionLiteral>>,
            Ptr<usize>,
            _,
            _,
            Ptr<NativeFunctionLiteral>,
            usize,
        >(expr, entry)));
    }

    pub unsafe fn visit_conditional_chain(&self, expr: Ptr<ConditionalChain>) {
        rt::object!(
            conditional_builder = ConditionalChainControlFlowBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                expr.base.base.p(),
                expr.conditional_chain_length()
            )
        );
        let mut merge_elider = HoleCheckElisionMergeScope::new(self.p());
        {
            let mut should_visit_else_expression = true;
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            let mut i: usize = 0;
            while i < expr.conditional_chain_length() {
                if expr.condition_at(i).to_boolean_is_true() {
                    // Generate then block unconditionally as always true.
                    should_visit_else_expression = false;
                    let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                    conditional_builder.then_at(i);
                    self.visit_for_accumulator_value(expr.then_expression_at(i));
                    break;
                } else if expr.condition_at(i).to_boolean_is_false() {
                    // Generate else block unconditionally by skipping the then block.
                    let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                    conditional_builder.else_at(i);
                } else {
                    self.visit_for_test(
                        expr.condition_at(i),
                        conditional_builder.then_labels_at(i),
                        conditional_builder.else_labels_at(i),
                        TestFallthrough::Then,
                    );
                    {
                        let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                        conditional_builder.then_at(i);
                        self.visit_for_accumulator_value(expr.then_expression_at(i));
                    }
                    conditional_builder.jump_to_end();
                    let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                    conditional_builder.else_at(i);
                }
                i += 1;
            }
            if should_visit_else_expression {
                self.visit_for_accumulator_value(expr.else_expression());
            }
        }
        merge_elider.merge();
    }

    pub unsafe fn visit_conditional(&self, expr: Ptr<Conditional>) {
        rt::object!(
            conditional_builder = ConditionalControlFlowBuilder::construct(
                self.builder(),
                self.block_coverage_builder,
                expr.base.base.p()
            )
        );
        if expr.condition().to_boolean_is_true() {
            // Generate then block unconditionally as always true.
            conditional_builder.then();
            self.visit_for_accumulator_value(expr.then_expression());
        } else if expr.condition().to_boolean_is_false() {
            // Generate else block unconditionally if it exists.
            conditional_builder.else_();
            self.visit_for_accumulator_value(expr.else_expression());
        } else {
            self.visit_for_test(
                expr.condition(),
                conditional_builder.then_labels(),
                conditional_builder.else_labels(),
                TestFallthrough::Then,
            );
            let mut merge_elider = HoleCheckElisionMergeScope::new(self.p());
            conditional_builder.then();
            {
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                self.visit_for_accumulator_value(expr.then_expression());
            }
            conditional_builder.jump_to_end();
            conditional_builder.else_();
            {
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(merge_elider.p()));
                self.visit_for_accumulator_value(expr.else_expression());
            }
            merge_elider.merge();
        }
    }

    pub unsafe fn visit_literal(&self, expr: Ptr<Literal>) {
        if self.execution_result().is_effect() {
            return;
        }
        match expr.type_() {
            LiteralType::Smi => {
                self.builder().load_literal(expr.as_smi_literal());
            }
            LiteralType::HeapNumber => {
                self.builder().load_literal_f64(expr.as_number());
            }
            LiteralType::Undefined => {
                self.builder().load_undefined();
            }
            LiteralType::Boolean => {
                self.builder().load_boolean(expr.to_boolean_is_true());
                self.execution_result().set_result_is_boolean();
            }
            LiteralType::Null => {
                self.builder().load_null();
            }
            LiteralType::TheHole => {
                self.builder().load_the_hole();
            }
            LiteralType::String => {
                self.builder().load_literal_ast_raw_string(expr.as_raw_string());
                self.execution_result().set_result_is_internalized_string();
            }
            LiteralType::ConsString => {
                self.builder().load_literal_ast_cons_string(expr.as_cons_string());
            }
            LiteralType::BigInt => {
                self.builder().load_literal_ast_bigint(expr.as_bigint());
            }
        }
    }

    pub unsafe fn visit_regexp_literal(&self, expr: Ptr<RegExpLiteral>) {
        // Materialize a regular expression literal.
        self.builder().create_regexp_literal(
            expr.raw_pattern(),
            self.feedback_index(self.feedback_spec().add_literal_slot()),
            expr.flags(),
        );
    }

    pub unsafe fn build_create_object_literal(&self, literal: Register, flags: u8, entry: usize) {
        // TODO(cbruni): Directly generate runtime call for literals we cannot
        // optimize once the CreateShallowObjectLiteral stub is in sync with the TF
        // optimizations.
        let literal_index = self.feedback_index(self.feedback_spec().add_literal_slot());
        self.builder().create_object_literal(entry, literal_index, flags as i32).store_accumulator_in_register(literal);
    }

    pub unsafe fn visit_object_literal(&self, expr: Ptr<ObjectLiteral>) {
        expr.builder_mut().init_depth_and_flags();
        // Fast path for the empty object literal which doesn't need an
        // AllocationSite.
        if expr.builder_mut().is_empty_object_literal() {
            rt::dcheck!(expr.builder_mut().is_fast_cloning_supported());
            self.builder().create_empty_object_literal();
            return;
        }
        let home_object = expr.home_object();
        // DCHECK(home_object->is_used());
        // DCHECK(home_object->is_context_slot());
        if !home_object.is_null() {}
        rt::object!(
            object_literal_context_scope = MultipleEntryBlockContextScope::construct(
                self.p(),
                if !home_object.is_null() { home_object.scope() } else { Ptr::null() }
            )
        );
        // Deep-copy the literal boilerplate.
        let flags = CreateObjectLiteralFlags::encode(
            expr.builder_mut().compute_flags(),
            expr.builder_mut().is_fast_cloning_supported(),
        );
        let literal = self.register_allocator().new_register();
        // Create literal object.
        let mut property_index: i32 = 0;
        let clone_object_spread = matches!((*expr.properties().first()).kind(), ObjectLiteralPropertyKind::SPREAD);
        if clone_object_spread {
            // Avoid the slow path for spreads in the following common cases:
            //   1) `let obj = { ...source }`
            //   2) `let obj = { ...source, override: 1 }`
            //   3) `let obj = { ...source, ...overrides }`
            let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let property = (*expr.properties().first()).value();
            let from_value = self.visit_for_register_value(property);
            let clone_index = self.feedback_index(self.feedback_spec().add_clone_object_slot());
            self.builder().clone_object(from_value, flags as i32, clone_index);
            self.builder().store_accumulator_in_register(literal);
            property_index = property_index.wrapping_add(1);
        } else {
            // If constant properties is an empty fixed array, use a cached empty fixed
            // array to ensure it's only added to the constant pool once.
            let entry: usize;
            if expr.builder_mut().properties_count() == 0 {
                entry = self.builder().empty_object_boilerplate_description_constant_pool_entry();
            } else {
                entry = self.builder().allocate_deferred_constant_pool_entry();
                self.object_literals.push_back(Ptr::to(&mut make_pair::<
                    Ptr<ObjectLiteralBoilerplateBuilder>,
                    Ptr<usize>,
                    _,
                    _,
                    Ptr<ObjectLiteralBoilerplateBuilder>,
                    usize,
                >(expr.builder_mut(), entry)));
            }
            self.build_create_object_literal(literal, flags, entry);
        }
        // Store computed values into the literal.
        rt::object!(accessor_table = AccessorTable::<ObjectLiteralProperty>::construct(self.zone()));
        'outer: while property_index < expr.properties().length() {
            'next: {
                let property = *expr.properties().at(property_index);
                if property.is_computed_name() {
                    break 'outer;
                }
                if !clone_object_spread && property.is_compile_time_value() {
                    break 'next;
                }
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let key = property.key().as_literal_mut();
                let on = property.kind();
                match on {
                    ObjectLiteralPropertyKind::SPREAD => {
                        unreachable!();
                    }
                    ObjectLiteralPropertyKind::CONSTANT
                    | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL
                    | ObjectLiteralPropertyKind::COMPUTED => {
                        // DCHECK(clone_object_spread || !property->value()->is_compile_time_value());
                        matches!(
                            on,
                            ObjectLiteralPropertyKind::CONSTANT | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL
                        );
                        // It is safe to use [[Put]] here because the boilerplate already
                        // contains computed properties with an uninitialized value.
                        let mut key_reg = Register::new(Register::INVALID_INDEX);
                        // DCHECK(key->is_property_name());
                        if !key.is_string_literal() {
                            key_reg = self.register_allocator().new_register();
                            self.builder().set_expression_position(property.key());
                            self.visit_for_register_value_with_destination(property.key(), key_reg);
                        }
                        object_literal_context_scope.set_entered_if(property.value().is_concise_method_definition());
                        self.builder().set_expression_position(property.value());
                        if property.emit_store() {
                            self.visit_for_accumulator_value(property.value());
                            if key.is_string_literal() {
                                let slot = self.feedback_spec().add_define_named_own_ic_slot();
                                // define_named_own_property_in_literal (AccessMode::StoreInLiteral /
                                // StoreICMode::DefineNamedOwnInLiteral) may initialize or
                                // overwrite a PropertyConstness::kConst field on the freshly
                                // created, unescaped literal object without invalidating constness:
                                // - For boilerplate literals (!clone_object_spread), compile-time
                                //   values were skipped above and duplicate keys were deduplicated
                                //   by calculate_emit_store, so the boilerplate slot is guaranteed to
                                //   hold uninitialized_value / UninitializedHeapNumber.
                                // - For object spread literals (clone_object_spread), the literal
                                //   was created by clone_object (not an inlined boilerplate), and
                                //   since we are before any computed property names and only emit a
                                //   store for the last duplicate key, no prior value of this
                                //   property on the fresh literal can have been observed or cached.
                                rt::dcheck!(!property.base.is_computed_name());
                                rt::dcheck!(clone_object_spread || !property.is_compile_time_value());
                                rt::dcheck!(
                                    !property.is_first_instance_of_key()
                                        || property.last_instance_index() == property_index
                                );
                                self.builder().define_named_own_property_in_literal(
                                    literal,
                                    key.as_raw_property_name(),
                                    self.feedback_index(slot),
                                );
                            } else {
                                let slot = self.feedback_spec().add_define_keyed_own_ic_slot();
                                self.builder().define_keyed_own_property(
                                    literal,
                                    key_reg,
                                    DefineKeyedOwnPropertyFlags::from_flag_define_keyed_own_property_flag(
                                        DefineKeyedOwnPropertyFlag::NoFlags,
                                    ),
                                    self.feedback_index(slot),
                                );
                            }
                        } else {
                            self.visit_for_effect(property.value());
                        }
                    }
                    ObjectLiteralPropertyKind::PROTOTYPE => 'switch: {
                        // __proto__:null is handled by CreateObjectLiteral.
                        if property.is_null_prototype() {
                            break 'switch;
                        }
                        rt::dcheck!(property.emit_store());
                        rt::dcheck!(!LiteralProperty::needs_set_function_name(&*property));
                        let args = self.register_allocator().new_register_list(2);
                        self.builder().move_register(literal, args.index(0));
                        object_literal_context_scope.set_entered_if(false);
                        self.builder().set_expression_position(property.value());
                        self.visit_for_register_value_with_destination(property.value(), args.index(1));
                        self.builder().call_runtime_with_args(FunctionId::InternalSetPrototype, args);
                    }
                    ObjectLiteralPropertyKind::GETTER => {
                        if property.emit_store() {
                            accessor_table.lookup_or_insert(key).m().getter = property;
                        }
                    }
                    ObjectLiteralPropertyKind::SETTER => {
                        if property.emit_store() {
                            accessor_table.lookup_or_insert(key).m().setter = property;
                        }
                    }
                }
            }
            property_index += 1;
        }
        // Define accessors, using only a single call to the runtime for each pair
        // of corresponding getters and setters.
        object_literal_context_scope.set_entered_if(true);
        let range = accessor_table.ordered_accessors();
        for accessors in rt::values(range.begin().__i, range.end().__i) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let args = self.register_allocator().new_register_list(5);
            self.builder().move_register(literal, args.index(0));
            self.visit_for_register_value_with_destination(accessors.first.cast(), args.index(1));
            self.visit_literal_accessor(accessors.second.getter.cast(), args.index(2));
            self.visit_literal_accessor(accessors.second.setter.cast(), args.index(3));
            self.builder()
                .load_literal(Smi::from_int(NONE as i32))
                .store_accumulator_in_register(args.index(4))
                .call_runtime_with_args(FunctionId::DefineAccessorPropertyUnchecked, args);
        }
        // Object literals have two parts. The "static" part on the left contains no
        // computed property names, and so we can compute its map ahead of time; see
        // Runtime_CreateObjectLiteralBoilerplate. The second "dynamic" part starts
        // with the first computed property name and continues with all properties to
        // its right. All the code from above initializes the static component of the
        // object literal, and arranges for the map of the result to reflect the
        // static order in which the keys appear. For the dynamic properties, we
        // compile them into a series of "SetOwnProperty" runtime calls. This will
        // preserve insertion order.
        while property_index < expr.properties().length() {
            'next: {
                let property = *expr.properties().at(property_index);
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let should_be_in_object_literal_scope = property.value().is_concise_method_definition()
                    || property.value().is_accessor_function_definition();
                if property.is_prototype() {
                    // __proto__:null is handled by CreateObjectLiteral.
                    if property.is_null_prototype() {
                        break 'next;
                    }
                    rt::dcheck!(property.emit_store());
                    rt::dcheck!(!LiteralProperty::needs_set_function_name(&*property));
                    let args = self.register_allocator().new_register_list(2);
                    self.builder().move_register(literal, args.index(0));
                    rt::dcheck!(!should_be_in_object_literal_scope);
                    object_literal_context_scope.set_entered_if(false);
                    self.builder().set_expression_position(property.value());
                    self.visit_for_register_value_with_destination(property.value(), args.index(1));
                    self.builder().call_runtime_with_args(FunctionId::InternalSetPrototype, args);
                    break 'next;
                }
                match property.kind() {
                    ObjectLiteralPropertyKind::CONSTANT
                    | ObjectLiteralPropertyKind::COMPUTED
                    | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if property.is_computed_name() {
                            object_literal_context_scope.set_entered_if(false);
                        }
                        let key = self.register_allocator().new_register();
                        self.build_load_property_key(property.cast(), key);
                        object_literal_context_scope.set_entered_if(should_be_in_object_literal_scope);
                        self.builder().set_expression_position(property.value());
                        let data_property_flags =
                            DefineKeyedOwnPropertyInLiteralFlags::from_flag_define_keyed_own_property_in_literal_flag(
                                DefineKeyedOwnPropertyInLiteralFlag::NoFlags,
                            );
                        if property.needs_set_function_name() {
                            // Static class fields require the name property to be set on
                            // the class, meaning we can't wait until the
                            // define_keyed_own_property_in_literal call later to set the name.
                            if property.value().is_class_literal()
                                && !property.value().as_class_literal_mut().static_initializer().is_null()
                            {
                                self.visit_class_literal_with_name(property.value().as_class_literal_mut(), key);
                            } else {
                                data_property_flags.bitor_assign(DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName);
                                self.visit_for_accumulator_value(property.value());
                            }
                        } else {
                            self.visit_for_accumulator_value(property.value());
                        }
                        let slot = self.feedback_spec().add_define_keyed_own_property_in_literal_ic_slot();
                        self.builder().define_keyed_own_property_in_literal(
                            literal,
                            key,
                            data_property_flags,
                            self.feedback_index(slot),
                        );
                    }
                    ObjectLiteralPropertyKind::GETTER | ObjectLiteralPropertyKind::SETTER => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if property.is_computed_name() {
                            object_literal_context_scope.set_entered_if(false);
                        }
                        let args = self.register_allocator().new_register_list(4);
                        self.builder().move_register(literal, args.index(0));
                        self.build_load_property_key(property.cast(), args.index(1));
                        rt::dcheck!(should_be_in_object_literal_scope);
                        object_literal_context_scope.set_entered_if(true);
                        self.builder().set_expression_position(property.value());
                        self.visit_for_register_value_with_destination(property.value(), args.index(2));
                        self.builder()
                            .load_literal(Smi::from_int(NONE as i32))
                            .store_accumulator_in_register(args.index(3));
                        let function_id: FunctionId = if matches!(property.kind(), ObjectLiteralPropertyKind::GETTER) {
                            FunctionId::DefineGetterPropertyUnchecked
                        } else {
                            FunctionId::DefineSetterPropertyUnchecked
                        };
                        self.builder().call_runtime_with_args(function_id, args);
                    }
                    ObjectLiteralPropertyKind::SPREAD => {
                        // TODO(olivf, chrome:1204540) This can be slower than the Babel
                        // translation. Should we compile this to a copying loop in bytecode?
                        let args = self.register_allocator().new_register_list(2);
                        self.builder().move_register(literal, args.index(0));
                        self.builder().set_expression_position(property.value());
                        object_literal_context_scope.set_entered_if(false);
                        self.visit_for_register_value_with_destination(property.value(), args.index(1));
                        self.builder().call_runtime_with_args(FunctionId::InlineCopyDataProperties, args);
                    }
                    ObjectLiteralPropertyKind::PROTOTYPE => {
                        // Handled specially above.
                        unreachable!();
                    }
                }
            }
            property_index += 1;
        }
        if !home_object.is_null() {
            object_literal_context_scope.set_entered_if(true);
            self.builder().load_accumulator_with_register(literal);
            self.build_variable_assignment(
                home_object,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        // Make sure to exit the scope before materialising the value into the
        // accumulator, to prevent the context scope from clobbering it.
        object_literal_context_scope.set_entered_if(false);
        self.builder().load_accumulator_with_register(literal);
    }

    /// Fill an array with values from an iterator, starting at a given index. It is
    /// guaranteed that the loop will only terminate if the iterator is exhausted, or
    /// if one of iterator.next(), value.done, or value.value fail.
    ///
    /// In pseudocode:
    ///
    /// loop {
    ///   value = iterator.next()
    ///   if (value.done) break;
    ///   value = value.value
    ///   array[index++] = value
    /// }
    pub unsafe fn build_fill_array_with_iterator(
        &self,
        iterator: BytecodeGeneratorIteratorRecord,
        array: Register,
        index: Register,
        value: Register,
        next_value_slot: FeedbackSlot,
        next_done_slot: FeedbackSlot,
        element_slot: FeedbackSlot,
    ) {
        rt::dcheck!(array.is_valid());
        rt::dcheck!(index.is_valid());
        rt::dcheck!(value.is_valid());
        rt::object!(
            loop_builder = LoopBuilder::construct(self.builder(), Ptr::null(), Ptr::null(), self.feedback_spec())
        );
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
        // Call the iterator's .next() method. Break from the loop if the `done`
        // property is truthy, otherwise load the value from the iterator result and
        // append the argument.
        self.build_iterator_next(iterator.p(), value);
        self.builder().load_named_property(
            value,
            self.ast_string_constants().done_string(),
            self.feedback_index(self.feedback_spec().add_load_ic_slot()),
        );
        loop_builder.break_if_true(ToBooleanMode::ConvertToBoolean);
        loop_builder.loop_body();
        // value = value.value
        // array[index] = value
        // index++
        self.builder()
            .load_named_property(
                value,
                self.ast_string_constants().value_string(),
                self.feedback_index(next_value_slot),
            )
            .store_in_array_literal(array, index, self.feedback_index(element_slot))
            .load_accumulator_with_register(index)
            .unary_operation(TokenValue::Inc, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(index);
        loop_builder.bind_continue_target();
    }

    /// Create Array literals. |expr| can be nullptr, but if provided,
    /// a boilerplate will be used to create an initial array for elements
    /// before the first spread.
    pub unsafe fn build_create_array_literal(&self, elements: Ptr<ZoneList<Ptr<Expression>>>, expr: Ptr<ArrayLiteral>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        // Make this the first register allocated so that it has a chance of aliasing
        // the next register allocated after returning from this function.
        let array = self.register_allocator().new_register();
        let index = self.register_allocator().new_register();
        let element_slot = SharedFeedbackSlot::new(self.feedback_spec(), FeedbackSlotKind::StoreInArrayLiteral);
        let mut current = elements.begin();
        let end = elements.end();
        let is_empty = elements.is_empty();
        if !is_empty && (*current).is_spread() {
            // If we have a leading spread, use create_array_from_iterable to create
            // an array from it and then add the remaining components to that array.
            self.visit_for_accumulator_value(*current);
            self.builder().set_expression_position((*current).as_spread().expression());
            self.builder().create_array_from_iterable().store_accumulator_in_register(array);
            current = current.add(1);
            if current != end {
                // If there are remaining elements, prepare the index register that is
                // used for adding those elements. The next index is the length of the
                // newly created array.
                let length = self.ast_string_constants().length_string();
                let length_load_slot = self.feedback_index(self.feedback_spec().add_load_ic_slot());
                self.builder()
                    .load_named_property(array, length, length_load_slot)
                    .store_accumulator_in_register(index);
            }
        } else {
            // There are some elements before the first (if any) spread, and we can
            // use a boilerplate when creating the initial array from those elements.

            // First, allocate a constant pool entry for the boilerplate that will
            // be created during finalization, and will contain all the constant
            // elements before the first spread. This also handle the empty array case
            // and one-shot optimization.

            let array_literal_builder: Ptr<ArrayLiteralBoilerplateBuilder>;
            if !expr.is_null() {
                array_literal_builder = expr.builder_mut();
            } else {
                // DCHECK(!elements->is_empty());
                // get first_spread_index
                let mut first_spread_index: i32 = -1;
                let mut iter = elements.begin();
                while iter != elements.end() {
                    if (*iter).is_spread() {
                        first_spread_index = rt::ptr_diff(iter, elements.begin()) as i32;
                        break;
                    }
                    iter = iter.add(1);
                }
                array_literal_builder =
                    self.zone().make(ArrayLiteralBoilerplateBuilder::new(elements, first_spread_index));
                array_literal_builder.init_depth_and_flags();
            }
            rt::dcheck!(!array_literal_builder.is_null());
            let flags = CreateArrayLiteralFlags::encode(
                array_literal_builder.is_fast_cloning_supported(),
                array_literal_builder.compute_flags(),
            );
            if is_empty {
                // Empty array literal fast-path.
                let literal_index = self.feedback_index(self.feedback_spec().add_literal_slot());
                rt::dcheck!(array_literal_builder.is_fast_cloning_supported());
                self.builder().create_empty_array_literal(literal_index);
            } else {
                // Create array literal from boilerplate.
                let entry = self.builder().allocate_deferred_constant_pool_entry();
                self.array_literals.push_back(Ptr::to(&mut make_pair::<
                    Ptr<Ptr<ArrayLiteralBoilerplateBuilder>>,
                    Ptr<usize>,
                    _,
                    _,
                    Ptr<ArrayLiteralBoilerplateBuilder>,
                    usize,
                >(array_literal_builder, entry)));
                let literal_index = self.feedback_index(self.feedback_spec().add_literal_slot());
                self.builder().create_array_literal(entry, literal_index, flags as i32);
            }
            self.builder().store_accumulator_in_register(array);
            let first_spread_or_end: Ptr<Ptr<Expression>> = if array_literal_builder.first_spread_index() >= 0 {
                current.offset(array_literal_builder.first_spread_index() as isize)
            } else {
                end
            };
            // Insert the missing non-constant elements, up until the first spread
            // index, into the initial array (the remaining elements will be inserted
            // below).
            // DCHECK_EQ(current, elements->begin());
            let mut array_index: i32 = 0;
            while current != first_spread_or_end {
                'next: {
                    let subexpr = *current;
                    rt::dcheck!(!subexpr.base.is_spread());
                    // Skip the constants.
                    if subexpr.is_compile_time_value() {
                        break 'next;
                    }
                    self.builder().load_literal(Smi::from_int(array_index)).store_accumulator_in_register(index);
                    self.visit_for_accumulator_value(subexpr);
                    self.builder().store_in_array_literal(array, index, self.feedback_index(element_slot.get()));
                }
                current = current.add(1);
                array_index = array_index.wrapping_add(1);
            }
            if current != end {
                // If there are remaining elements, prepare the index register
                // to store the next element, which comes from the first spread.
                self.builder().load_literal(Smi::from_int(array_index)).store_accumulator_in_register(index);
            }
        }
        // Now build insertions for the remaining elements from current to end.
        let length_slot =
            SharedFeedbackSlot::new(self.feedback_spec(), self.feedback_spec().get_store_ic_slot(LanguageMode::Strict));
        while current != end {
            let subexpr = *current;
            if subexpr.is_spread() {
                let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                self.builder().set_expression_position(subexpr.as_spread().expression());
                self.visit_for_accumulator_value(subexpr.as_spread().expression());
                self.builder().set_expression_position(subexpr.as_spread().expression());
                let iterator = self.build_get_iterator_record(IteratorType::Normal);
                let value = self.register_allocator().new_register();
                let next_value_load_slot = self.feedback_spec().add_load_ic_slot();
                let next_done_load_slot = self.feedback_spec().add_load_ic_slot();
                let real_element_slot = element_slot.get();
                self.build_fill_array_with_iterator(
                    iterator,
                    array,
                    index,
                    value,
                    next_value_load_slot,
                    next_done_load_slot,
                    real_element_slot,
                );
            } else if !subexpr.is_the_hole_literal() {
                // literal[index++] = subexpr
                self.visit_for_accumulator_value(subexpr);
                self.builder()
                    .store_in_array_literal(array, index, self.feedback_index(element_slot.get()))
                    .load_accumulator_with_register(index);
                // Only increase the index if we are not the last element.
                if current.add(1) != end {
                    self.builder()
                        .unary_operation(TokenValue::Inc, FEEDBACK_IS_EMBEDDED)
                        .store_accumulator_in_register(index);
                }
            } else {
                // literal.length = ++index
                // length_slot is only used when there are holes.
                let length = self.ast_string_constants().length_string();
                self.builder()
                    .load_accumulator_with_register(index)
                    .unary_operation(TokenValue::Inc, FEEDBACK_IS_EMBEDDED)
                    .store_accumulator_in_register(index)
                    .set_named_property_ast_raw_string(
                        array,
                        length,
                        self.feedback_index(length_slot.get()),
                        LanguageMode::Strict,
                    );
            }
            current = current.add(1);
        }
        self.builder().load_accumulator_with_register(array);
    }

    pub unsafe fn visit_array_literal(&self, expr: Ptr<ArrayLiteral>) {
        expr.builder_mut().init_depth_and_flags();
        self.build_create_array_literal(expr.values(), expr);
    }

    pub unsafe fn visit_variable_proxy(&self, proxy: Ptr<VariableProxy>) {
        self.builder().set_expression_position(proxy.cast());
        self.build_variable_load(proxy.var(), proxy.hole_check_mode(), TypeofMode::NotInside);
    }

    pub unsafe fn is_variable_in_register(&self, var: Ptr<Variable>, reg: Register) -> bool {
        let optimizer = self.builder().get_register_optimizer();
        if !optimizer.is_null() {
            return optimizer.is_variable_in_register(var, reg);
        }
        false
    }

    pub unsafe fn set_variable_in_register(&self, var: Ptr<Variable>, reg: Register) {
        let optimizer = self.builder().get_register_optimizer();
        if !optimizer.is_null() {
            optimizer.set_variable_in_register(var, reg);
        }
    }

    pub unsafe fn get_potential_variable_in_accumulator(&self) -> Ptr<Variable> {
        let optimizer = self.builder().get_register_optimizer();
        if !optimizer.is_null() {
            return optimizer.get_potential_variable_in_accumulator();
        }
        Ptr::null()
    }

    pub unsafe fn build_variable_load(
        &self,
        variable: Ptr<Variable>,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        match variable.location() {
            VariableLocation::LOCAL => {
                let source = self.builder().local(variable.index());
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                self.builder().load_accumulator_with_register(source);
                if self.variable_needs_hole_check_in_current_block(variable, hole_check_mode) {
                    self.build_throw_if_tdz_hole(variable);
                }
            }
            VariableLocation::PARAMETER => {
                let source: Register = if variable.is_receiver() {
                    self.builder().receiver()
                } else {
                    self.builder().parameter(variable.index())
                };
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                self.builder().load_accumulator_with_register(source);
                if self.variable_needs_hole_check_in_current_block(variable, hole_check_mode) {
                    self.build_throw_if_tdz_hole(variable);
                }
            }
            VariableLocation::UNALLOCATED => {
                // The global identifier "undefined" is immutable. Everything
                // else could be reassigned. For performance, we do a pointer comparison
                // rather than checking if the raw_name is really "undefined".
                if variable.raw_name() == self.ast_string_constants().undefined_string() {
                    self.builder().load_undefined();
                } else {
                    let slot = self.get_cached_load_global_ic_slot(typeof_mode, variable);
                    self.builder().load_global(variable.raw_name(), self.feedback_index(slot), typeof_mode);
                }
            }
            VariableLocation::CONTEXT => {
                let mut depth = self.execution_context().context_chain_depth(variable.scope());
                let context = self.execution_context().previous(depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = context.reg();
                    depth = 0;
                } else {
                    context_reg = self.execution_context().reg();
                }
                let is_immutable = matches!(variable.maybe_assigned(), MaybeAssignedFlag::NotAssigned);
                let acc = Register::virtual_accumulator();
                if is_immutable && self.is_variable_in_register(variable, acc) {
                    return;
                }
                self.builder().load_context_slot(context_reg, variable, depth);
                if self.variable_needs_hole_check_in_current_block(variable, hole_check_mode) {
                    self.build_throw_if_tdz_hole(variable);
                }
                if is_immutable {
                    self.set_variable_in_register(variable, acc);
                }
            }
            VariableLocation::LOOKUP => {
                match variable.mode() {
                    VariableMode::DynamicLocal => {
                        let local_variable = variable.local_if_not_shadowed();
                        let mut depth = self.execution_context().context_chain_depth(local_variable.scope());
                        let context_mode: ContextMode = if local_variable.scope().has_context_cells() {
                            ContextMode::HasContextCells
                        } else {
                            ContextMode::NoContextCells
                        };
                        self.builder().load_lookup_context_slot(
                            variable.raw_name(),
                            typeof_mode,
                            context_mode,
                            local_variable.index(),
                            depth,
                        );
                        if self.variable_needs_hole_check_in_current_block(local_variable, hole_check_mode) {
                            self.build_throw_if_tdz_hole(local_variable);
                        }
                    }
                    VariableMode::DynamicGlobal => {
                        let mut depth = self.current_scope().context_chain_length_until_outermost_sloppy_eval();
                        // TODO(1008414): Add back caching here when bug is fixed properly.
                        let slot = self.feedback_spec().add_load_global_ic_slot(typeof_mode);
                        self.builder().load_lookup_global_slot(
                            variable.raw_name(),
                            typeof_mode,
                            self.feedback_index(slot),
                            depth,
                        );
                    }
                    _ => {
                        // Normally, private names should not be looked up dynamically,
                        // but we make an exception in debug-evaluate, in that case the
                        // lookup will be done in %has_private_member(), %set_private_member(),
                        // and %get_private_member() calls, not here.
                        rt::dcheck!(!variable.raw_name().is_private_name());
                        self.builder().load_lookup_slot(variable.raw_name(), typeof_mode);
                    }
                }
            }
            VariableLocation::MODULE => {
                let mut depth = self.execution_context().context_chain_depth(variable.scope());
                self.builder().load_module_variable(variable.index(), depth);
                if self.variable_needs_hole_check_in_current_block(variable, hole_check_mode) {
                    self.build_throw_if_tdz_hole(variable);
                }
            }
            VariableLocation::REPL_GLOBAL => {
                rt::dcheck!(variable.is_repl_global());
                let slot = self.get_cached_load_global_ic_slot(typeof_mode, variable);
                self.builder().load_global(variable.raw_name(), self.feedback_index(slot), typeof_mode);
            }
        }
    }

    pub unsafe fn build_variable_load_for_accumulator_value(
        &self,
        variable: Ptr<Variable>,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        rt::object!(accumulator_result = ValueResultScope::construct(self.p()));
        self.build_variable_load(variable, hole_check_mode, typeof_mode);
    }

    pub unsafe fn build_return(&self, source_position: i32) {
        if V8_FLAGS.trace.to_value() {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let result = self.register_allocator().new_register();
            // Runtime returns {result} value, preserving accumulator.
            self.builder().store_accumulator_in_register(result).call_runtime_with_arg(FunctionId::TraceExit, result);
        }
        self.builder().set_statement_position_i32(source_position, true);
        self.builder().return_();
    }

    pub unsafe fn build_async_return(&self, source_position: i32) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        if is_async_generator_function(self.info().literal().kind()) {
            let args = self.register_allocator().new_register_list(3);
            // generator
            // value
            // done
            self.builder()
                .move_register(self.generator_object(), args.index(0))
                .store_accumulator_in_register(args.index(1))
                .load_true()
                .store_accumulator_in_register(args.index(2))
                .call_runtime_with_args(FunctionId::InlineAsyncGeneratorResolve, args);
        } else {
            rt::dcheck!(
                is_async_function(self.info().literal().kind())
                    || is_module_with_top_level_await(self.info().literal().kind())
            );
            let args = self.register_allocator().new_register_list(2);
            // generator
            // value
            self.builder()
                .move_register(self.generator_object(), args.index(0))
                .store_accumulator_in_register(args.index(1))
                .call_runtime_with_args(FunctionId::InlineAsyncFunctionResolve, args);
        }
        self.build_return(source_position);
    }

    pub unsafe fn build_re_throw(&self) { self.builder().re_throw(); }

    pub unsafe fn remember_hole_check_in_current_block(&self, variable: Ptr<Variable>) {
        if !V8_FLAGS.ignition_elide_redundant_tdz_checks.to_value() {
            return;
        }
        // The first N-1 variables that need hole checks may be cached in a bitmap to
        // elide subsequent hole checks in the same basic block, where N is
        // Variable::HOLE_CHECK_BITMAP_BITS.
        //
        // This numbering is done during bytecode generation instead of scope analysis
        // for 2 reasons:
        //
        // 1. There may be multiple eagerly compiled inner functions during a single
        // run of scope analysis, so a global numbering will result in fewer variables
        // with cacheable hole checks.
        //
        // 2. Compiler::CollectSourcePositions reparses functions and checks that the
        // recompiled bytecode is identical. Therefore the numbering must be kept
        // identical regardless of whether a function is eagerly compiled as part of
        // an outer compilation or recompiled during source position collection. The
        // simplest way to guarantee identical numbering is to scope it to the
        // compilation instead of scope analysis.
        variable.remember_hole_check_in_bitmap(self.hole_check_bitmap.p(), self.vars_in_hole_check_bitmap.p());
    }

    pub unsafe fn build_throw_if_tdz_hole(&self, variable: Ptr<Variable>) {
        if variable.is_this() {
            rt::dcheck!(matches!(variable.mode(), VariableMode::Const));
            self.builder().throw_super_not_called_if_tdz_hole();
        } else {
            self.builder().throw_reference_error_if_tdz_hole(variable.raw_name());
        }
        self.remember_hole_check_in_current_block(variable);
    }

    pub unsafe fn variable_needs_hole_check_in_current_block(
        &self,
        variable: Ptr<Variable>,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        matches!(hole_check_mode, HoleCheckMode::Required)
            && !variable.has_remembered_hole_check(self.hole_check_bitmap)
    }

    pub unsafe fn variable_needs_hole_check_in_current_block_for_assignment(
        &self,
        variable: Ptr<Variable>,
        op: TokenValue,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        self.variable_needs_hole_check_in_current_block(variable, hole_check_mode)
            || (variable.is_this() && matches!(variable.mode(), VariableMode::Const) && matches!(op, TokenValue::Init))
    }

    pub unsafe fn build_hole_check_for_variable_assignment(&self, variable: Ptr<Variable>, op: TokenValue) {
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(variable.mode()));
        rt::dcheck!(self.variable_needs_hole_check_in_current_block_for_assignment(
            variable,
            op,
            HoleCheckMode::Required
        ));
        if variable.is_this() {
            rt::dcheck!(matches!(variable.mode(), VariableMode::Const) && matches!(op, TokenValue::Init));
            // Perform an initialization check for 'this'. 'this' variable is the
            // only variable able to trigger bind operations outside the TDZ
            // via 'super' calls.
            //
            // Do not remember the hole check because this bytecode throws if 'this' is
            // *not* the hole, i.e. the opposite of the TDZ hole check.
            self.builder().throw_super_already_called_if_not_tdz_hole();
        } else {
            // Perform an initialization check for let/const declared variables.
            // E.g. let x = (x = 20); is not allowed.
            rt::dcheck!(is_lexical_variable_mode(variable.mode()));
            self.build_throw_if_tdz_hole(variable);
        }
    }

    pub unsafe fn add_disposable_value(&self, mode: VariableMode) {
        if matches!(mode, VariableMode::Using) {
            let args = self.register_allocator().new_register_list(2);
            self.builder()
                .move_register(self.current_disposables_stack(), args.index(0))
                .store_accumulator_in_register(args.index(1))
                .call_runtime_with_args(FunctionId::AddDisposableValue, args);
        } else if matches!(mode, VariableMode::AwaitUsing) {
            let args = self.register_allocator().new_register_list(2);
            self.builder()
                .move_register(self.current_disposables_stack(), args.index(0))
                .store_accumulator_in_register(args.index(1))
                .call_runtime_with_args(FunctionId::AddAsyncDisposableValue, args);
        }
    }

    pub unsafe fn build_variable_assignment(
        &self,
        variable: Ptr<Variable>,
        op: TokenValue,
        hole_check_mode: HoleCheckMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let mode = variable.mode();
        let _assignment_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        match variable.location() {
            VariableLocation::PARAMETER | VariableLocation::LOCAL => {
                let destination: Register = if matches!(variable.location(), VariableLocation::PARAMETER) {
                    if variable.is_receiver() {
                        self.builder().receiver()
                    } else {
                        self.builder().parameter(variable.index())
                    }
                } else {
                    self.builder().local(variable.index())
                };
                if self.variable_needs_hole_check_in_current_block_for_assignment(variable, op, hole_check_mode) {
                    // Load destination to check for hole.
                    let value_temp = self.register_allocator().new_register();
                    self.builder()
                        .store_accumulator_in_register(value_temp)
                        .load_accumulator_with_register(destination);
                    self.build_hole_check_for_variable_assignment(variable, op);
                    self.builder().load_accumulator_with_register(value_temp);
                }
                if !matches!(mode, VariableMode::Const | VariableMode::Using | VariableMode::AwaitUsing)
                    || matches!(op, TokenValue::Init)
                {
                    if matches!(op, TokenValue::Init) {
                        if variable.has_hole_check_use_in_same_closure_scope() {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            self.remember_hole_check_in_current_block(variable);
                        }
                        self.add_disposable_value(mode);
                    }
                    self.builder().store_accumulator_in_register(destination);
                } else if variable.throw_on_const_assignment(self.language_mode())
                    && matches!(mode, VariableMode::Const)
                {
                    self.builder().call_runtime(FunctionId::ThrowConstAssignError);
                } else if variable.throw_on_const_assignment(self.language_mode())
                    && matches!(mode, VariableMode::Using)
                {
                    self.builder().call_runtime(FunctionId::ThrowUsingAssignError);
                } else if variable.throw_on_const_assignment(self.language_mode())
                    && matches!(mode, VariableMode::AwaitUsing)
                {
                    self.builder().call_runtime(FunctionId::ThrowAwaitUsingAssignError);
                }
            }
            VariableLocation::UNALLOCATED => {
                self.build_store_global(variable);
            }
            VariableLocation::CONTEXT => {
                let mut depth = self.execution_context().context_chain_depth(variable.scope());
                let context = self.execution_context().previous(depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = context.reg();
                    depth = 0;
                } else {
                    context_reg = self.execution_context().reg();
                }
                if self.variable_needs_hole_check_in_current_block_for_assignment(variable, op, hole_check_mode) {
                    // Load destination to check for hole.
                    let value_temp = self.register_allocator().new_register();
                    self.builder().store_accumulator_in_register(value_temp).load_context_slot(
                        context_reg,
                        variable,
                        depth,
                    );
                    self.build_hole_check_for_variable_assignment(variable, op);
                    self.builder().load_accumulator_with_register(value_temp);
                }
                if !matches!(mode, VariableMode::Const | VariableMode::Using | VariableMode::AwaitUsing)
                    || matches!(op, TokenValue::Init)
                {
                    if matches!(op, TokenValue::Init) {
                        if variable.has_hole_check_use_in_same_closure_scope() {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            self.remember_hole_check_in_current_block(variable);
                        }
                        self.add_disposable_value(mode);
                    }
                    self.builder().store_context_slot(context_reg, variable, depth);
                } else if variable.throw_on_const_assignment(self.language_mode()) {
                    if matches!(mode, VariableMode::Using) {
                        self.builder().call_runtime(FunctionId::ThrowUsingAssignError);
                    } else if matches!(mode, VariableMode::AwaitUsing) {
                        self.builder().call_runtime(FunctionId::ThrowAwaitUsingAssignError);
                    } else {
                        self.builder().call_runtime(FunctionId::ThrowConstAssignError);
                    }
                }
            }
            VariableLocation::LOOKUP => {
                self.builder().store_lookup_slot(variable.raw_name(), self.language_mode(), lookup_hoisting_mode);
            }
            VariableLocation::MODULE => 'switch: {
                rt::dcheck!(is_declared_variable_mode(mode));
                if is_immutable_lexical_variable_mode(mode) && !matches!(op, TokenValue::Init) {
                    if matches!(mode, VariableMode::Using) {
                        self.builder().call_runtime(FunctionId::ThrowUsingAssignError);
                    } else if matches!(mode, VariableMode::AwaitUsing) {
                        self.builder().call_runtime(FunctionId::ThrowAwaitUsingAssignError);
                    } else {
                        self.builder().call_runtime(FunctionId::ThrowConstAssignError);
                    }
                    break 'switch;
                }
                // If we don't throw above, we know that we're dealing with an
                // export because imports are const and we do not generate initializing
                // assignments for them.
                rt::dcheck!(variable.is_export());
                let mut depth = self.execution_context().context_chain_depth(variable.scope());
                if self.variable_needs_hole_check_in_current_block_for_assignment(variable, op, hole_check_mode) {
                    let value_temp = self.register_allocator().new_register();
                    self.builder()
                        .store_accumulator_in_register(value_temp)
                        .load_module_variable(variable.index(), depth);
                    self.build_hole_check_for_variable_assignment(variable, op);
                    self.builder().load_accumulator_with_register(value_temp);
                }
                if matches!(op, TokenValue::Init) {
                    if variable.has_hole_check_use_in_same_closure_scope() {
                        // After initializing a variable it won't be the hole anymore, so
                        // elide subsequent checks.
                        self.remember_hole_check_in_current_block(variable);
                    }
                    self.add_disposable_value(mode);
                }
                self.builder().store_module_variable(variable.index(), depth);
            }
            VariableLocation::REPL_GLOBAL => {
                // A let or const declaration like 'let x = 7' is effectively translated
                // to:
                //   <top of the script>:
                //     ScriptContext.x = TheHole;
                //   ...
                //   <where the actual 'let' is>:
                //     ScriptContextTable.x = 7; // no hole check
                //
                // The ScriptContext slot for 'x' that we store to here is not
                // necessarily the ScriptContext of this script, but rather the
                // first ScriptContext that has a slot for name 'x'.
                rt::dcheck!(variable.is_repl_global());
                if matches!(op, TokenValue::Init) {
                    let store_args = self.register_allocator().new_register_list(2);
                    self.builder()
                        .store_accumulator_in_register(store_args.index(1))
                        .load_literal_ast_raw_string(variable.raw_name())
                        .store_accumulator_in_register(store_args.index(0));
                    self.builder()
                        .call_runtime_with_args(FunctionId::StoreGlobalNoHoleCheckForReplLetOrConst, store_args);
                } else if matches!(mode, VariableMode::Const) {
                    self.builder().call_runtime(FunctionId::ThrowConstAssignError);
                } else if matches!(mode, VariableMode::Using) {
                    self.builder().call_runtime(FunctionId::ThrowUsingAssignError);
                } else if matches!(mode, VariableMode::AwaitUsing) {
                    self.builder().call_runtime(FunctionId::ThrowAwaitUsingAssignError);
                } else {
                    self.build_store_global(variable);
                }
            }
        }
    }

    pub unsafe fn build_load_named_property(
        &self,
        object_expr: Ptr<Expression>,
        object: Register,
        name: Ptr<AstRawString>,
    ) {
        let slot = self.get_cached_load_ic_slot(object_expr, name);
        self.builder().load_named_property(object, name, self.feedback_index(slot));
    }

    pub unsafe fn build_set_named_property(
        &self,
        object_expr: Ptr<Expression>,
        object: Register,
        name: Ptr<AstRawString>,
    ) {
        let mut value = Register::new(Register::INVALID_INDEX);
        if !self.execution_result().is_effect() {
            value = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(value);
        }
        let slot = self.get_cached_store_ic_slot(object_expr, name);
        self.builder().set_named_property_ast_raw_string(object, name, self.feedback_index(slot), self.language_mode());
        if !self.execution_result().is_effect() {
            self.builder().load_accumulator_with_register(value);
        }
    }

    pub unsafe fn build_store_global(&self, variable: Ptr<Variable>) {
        let mut value = Register::new(Register::INVALID_INDEX);
        if !self.execution_result().is_effect() {
            value = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(value);
        }
        let slot = self.get_cached_store_global_ic_slot(self.language_mode(), variable);
        self.builder().store_global(variable.raw_name(), self.feedback_index(slot));
        if !self.execution_result().is_effect() {
            self.builder().load_accumulator_with_register(value);
        }
    }

    pub unsafe fn build_load_keyed_property(&self, object: Register, slot: FeedbackSlot) {
        if V8_FLAGS.enable_enumerated_keyed_access_bytecode.to_value() && !self.current_for_in_scope().is_null() {
            let key = self.get_potential_variable_in_accumulator();
            if !key.is_null() {
                let scope = self.current_for_in_scope().get_for_in_scope(key);
                if !scope.is_null() {
                    let enum_index = scope.enum_index();
                    let cache_type = scope.cache_type();
                    self.builder().load_enumerated_keyed_property(
                        object,
                        enum_index,
                        cache_type,
                        self.feedback_index(slot),
                    );
                    return;
                }
            }
        }
        self.builder().load_keyed_property(object, self.feedback_index(slot));
    }
}

impl AssignmentLhsData {
    pub unsafe fn non_property(expr: Ptr<Expression>) -> Self {
        Self::new(
            AssignType::NON_PROPERTY,
            expr,
            RegisterList::new(),
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            Ptr::null(),
            Ptr::null(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn named_property(object_expr: Ptr<Expression>, object: Register, name: Ptr<AstRawString>) -> Self {
        Self::new(
            AssignType::NAMED_PROPERTY,
            Ptr::null(),
            RegisterList::new(),
            object,
            Register::new(Register::INVALID_INDEX),
            object_expr,
            name,
            false,
            0,
            0,
        )
    }

    pub unsafe fn keyed_property(object: Register, key: Register) -> Self {
        Self::new(
            AssignType::KEYED_PROPERTY,
            Ptr::null(),
            RegisterList::new(),
            object,
            key,
            Ptr::null(),
            Ptr::null(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn named_super_property(super_property_args: RegisterList) -> Self {
        Self::new(
            AssignType::NAMED_SUPER_PROPERTY,
            Ptr::null(),
            super_property_args,
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            Ptr::null(),
            Ptr::null(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn private_method_or_accessor(
        type_: AssignType,
        property: Ptr<Property>,
        object: Register,
        key: Register,
    ) -> Self {
        Self::new(type_, property.cast(), RegisterList::new(), object, key, Ptr::null(), Ptr::null(), false, 0, 0)
    }

    pub unsafe fn private_debug_evaluate(type_: AssignType, property: Ptr<Property>, object: Register) -> Self {
        Self::new(
            type_,
            property.cast(),
            RegisterList::new(),
            object,
            Register::new(Register::INVALID_INDEX),
            Ptr::null(),
            Ptr::null(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn keyed_super_property(super_property_args: RegisterList) -> Self {
        Self::new(
            AssignType::KEYED_SUPER_PROPERTY,
            Ptr::null(),
            super_property_args,
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            Ptr::null(),
            Ptr::null(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn private_field(object: Register, slot_index: i32, depth: i32) -> Self {
        // Changed from AstRawString*
        Self::new(
            AssignType::KEYED_PROPERTY,
            Ptr::null(),
            RegisterList::new(),
            object,
            Register::new(Register::INVALID_INDEX),
            Ptr::null(),
            Ptr::null(),
            true,
            slot_index,
            depth,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn prepare_assignment_lhs(
        &self,
        lhs: Ptr<Expression>,
        accumulator_preserving_mode: AccumulatorPreservingMode,
    ) -> AssignmentLhsData {
        // Left-hand side can only be a property, a global or a variable slot.
        let property = lhs.as_property();
        let assign_type = Property::get_assign_type(property);
        // Evaluate LHS expression.
        match assign_type {
            AssignType::NON_PROPERTY => AssignmentLhsData::non_property(lhs),
            AssignType::NAMED_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let object = self.visit_for_register_value(property.obj());
                let name = property.key().as_literal_mut().as_raw_property_name();
                AssignmentLhsData::named_property(property.obj(), object, name)
            }
            AssignType::KEYED_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let object = self.visit_for_register_value(property.obj());
                if V8_FLAGS.private_field_bytecodes.to_value() && property.is_private_reference() {
                    let var = property.key().as_variable_proxy_mut().var();
                    let depth = self.execution_context().context_chain_depth(var.scope());
                    return AssignmentLhsData::private_field(object, var.index(), depth);
                }
                let key = self.visit_for_register_value(property.key());
                AssignmentLhsData::keyed_property(object, key)
            }
            AssignType::PRIVATE_METHOD
            | AssignType::PRIVATE_GETTER_ONLY
            | AssignType::PRIVATE_SETTER_ONLY
            | AssignType::PRIVATE_GETTER_AND_SETTER => {
                rt::dcheck!(!property.is_super_access());
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let object = self.visit_for_register_value(property.obj());
                let key = self.visit_for_register_value(property.key());
                AssignmentLhsData::private_method_or_accessor(assign_type, property, object, key)
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let object = self.visit_for_register_value(property.obj());
                // Do not visit the key here, instead we will look them up at run time.
                AssignmentLhsData::private_debug_evaluate(assign_type, property, object)
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let super_property_args = self.register_allocator().new_register_list(4);
                self.build_this_variable_load();
                self.builder().store_accumulator_in_register(super_property_args.index(0));
                self.build_variable_load(
                    property.obj().as_super_property_reference().home_object().var(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                self.builder().store_accumulator_in_register(super_property_args.index(1));
                self.builder()
                    .load_literal_ast_raw_string(property.key().as_literal_mut().as_raw_property_name())
                    .store_accumulator_in_register(super_property_args.index(2));
                AssignmentLhsData::named_super_property(super_property_args)
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(self.p(), accumulator_preserving_mode));
                let super_property_args = self.register_allocator().new_register_list(4);
                self.build_this_variable_load();
                self.builder().store_accumulator_in_register(super_property_args.index(0));
                self.build_variable_load(
                    property.obj().as_super_property_reference().home_object().var(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                self.builder().store_accumulator_in_register(super_property_args.index(1));
                self.visit_for_register_value_with_destination(property.key(), super_property_args.index(2));
                AssignmentLhsData::keyed_super_property(super_property_args)
            }
        }
    }

    /// Build the iteration finalizer called in the finally block of an iteration
    /// protocol execution. This closes the iterator if needed, and suppresses any
    /// exception it throws if necessary, including the exception when the return
    /// method is not callable.
    ///
    /// In pseudo-code, this builds:
    ///
    /// if (!done) {
    ///   try {
    ///     let method = iterator.return
    ///     if (method !== null && method !== undefined) {
    ///       let return_val = method.call(iterator)
    ///       if (!%is_object(return_val)) throw type_error
    ///     }
    ///   } catch (e) {
    ///     if (iteration_continuation != RETHROW)
    ///       rethrow e
    ///   }
    /// }
    ///
    /// For async iterators, iterator.close() becomes await iterator.close().
    pub unsafe fn build_finalize_iteration(
        &self,
        iterator: BytecodeGeneratorIteratorRecord,
        done: Register,
        iteration_continuation_token: Register,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        rt::object!(iterator_is_done = BytecodeLabels::construct(self.zone()));
        // if (!done) {
        self.builder()
            .load_accumulator_with_register(done)
            .jump_if_true(ToBooleanMode::ConvertToBoolean, iterator_is_done.make());
        {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            // try {
            //   let method = iterator.return
            //   if (method !== null && method !== undefined) {
            //     let return_val = method.call(iterator)
            //     if (!%is_object(return_val)) throw type_error
            //   }
            // }
            // catch (e) {
            //   if (iteration_continuation != RETHROW)
            //     rethrow e
            // }
            self.build_try_catch(
                move || {
                    let method = self.register_allocator().new_register();
                    self.builder()
                        .load_named_property(
                            iterator.object(),
                            self.ast_string_constants().return_string(),
                            self.feedback_index(self.feedback_spec().add_load_ic_slot()),
                        )
                        .jump_if_undefined_or_null(iterator_is_done.make())
                        .store_accumulator_in_register(method);
                    let args = RegisterList::with_register(iterator.object());
                    self.builder().call_property(
                        method,
                        args,
                        self.feedback_index(self.feedback_spec().add_call_ic_slot()),
                    );
                    if matches!(iterator.type_(), IteratorType::Async) {
                        self.build_await(NO_SOURCE_POSITION);
                    }
                    self.builder().jump_if_js_receiver(iterator_is_done.make());
                    // Throw this exception inside the try block so that it is
                    // suppressed by the iteration continuation if necessary.
                    let _register_scope_2 = rt::scoped(RegisterAllocationScope::new(self.p()));
                    let return_result = self.register_allocator().new_register();
                    self.builder()
                        .store_accumulator_in_register(return_result)
                        .call_runtime_with_arg(FunctionId::ThrowIteratorResultNotAnObject, return_result);
                },
                move |context: Register| {
                    // Reuse context register to store the exception.
                    let close_exception = context;
                    self.builder().store_accumulator_in_register(close_exception);
                    let mut suppress_close_exception = BytecodeLabel::new();
                    self.builder()
                        .load_literal(Smi::from_int(TryFinallyContinuationToken::RethrowToken as i32))
                        .compare_reference(iteration_continuation_token)
                        .jump_if_true(ToBooleanMode::AlreadyBoolean, suppress_close_exception.p())
                        .load_accumulator_with_register(close_exception)
                        .re_throw()
                        .bind(suppress_close_exception.p());
                },
                self.catch_prediction(),
                Ptr::null(),
            );
        }
        iterator_is_done.bind(self.builder());
    }

    /// Get the default value of a destructuring target. Will mutate the
    /// destructuring target expression if there is a default value.
    ///
    /// For
    ///   a = b
    /// in
    ///   let {a = b} = c
    /// returns b and mutates the input into a.
    pub unsafe fn get_destructuring_default_value(&self, target: Ptr<Ptr<Expression>>) -> Ptr<Expression> {
        let mut default_value: Ptr<Expression> = Ptr::null();
        if (*target).is_assignment() {
            let default_init = (*target).as_assignment();
            rt::dcheck!(matches!(default_init.op(), TokenValue::Assign));
            default_value = default_init.value();
            *target.m() = default_init.target();
            rt::dcheck!((*target).is_valid_reference_expression() || (*target).is_pattern());
        }
        default_value
    }

    /// Convert a destructuring assignment to an array literal into a sequence of
    /// iterator accesses into the value being assigned (in the accumulator).
    ///
    /// [a().x, ...b] = accumulator
    ///
    ///   becomes
    ///
    /// iterator = %GetIterator(accumulator)
    /// try {
    ///
    ///   // Individual assignments read off the value from iterator.next() This gets
    ///   // repeated per destructuring element.
    ///   if (!done) {
    ///     // Make sure we are considered 'done' if .next(), .done or .value fail.
    ///     done = true
    ///     var next_result = iterator.next()
    ///     var tmp_done = next_result.done
    ///     if (!tmp_done) {
    ///       value = next_result.value
    ///       done = false
    ///     }
    ///   }
    ///   if (done)
    ///     value = undefined
    ///   a().x = value
    ///
    ///   // A spread receives the remaining items in the iterator.
    ///   var array = []
    ///   var index = 0
    ///   %FillArrayWithIterator(iterator, array, index, done)
    ///   done = true
    ///   b = array
    ///
    /// } catch(e) {
    ///   iteration_continuation = RETHROW
    /// } finally {
    ///   %FinalizeIteration(iterator, done, iteration_continuation)
    /// }
    pub unsafe fn build_destructuring_array_assignment(
        &self,
        pattern: Ptr<ArrayLiteral>,
        op: TokenValue,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // A pattern can use the fast destructuring bytecode if the feature flag is
        // enabled and all targets are simple variable assignments without defaults,
        // holes, spreads, or property assignments that could trigger observable side
        // effects.
        let mut can_use_destructure_bytecode = V8_FLAGS.array_destructure_bytecode.to_value();
        if can_use_destructure_bytecode {
            let range = pattern.values();
            for target in rt::values(range.begin(), range.end()) {
                if !target.is_variable_proxy() {
                    can_use_destructure_bytecode = false;
                    break;
                }
            }
        }
        if can_use_destructure_bytecode {
            let _allocation_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut rhs = Register::new(Register::INVALID_INDEX);
            if !self.execution_result().is_effect() {
                rhs = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(rhs);
            }
            let count = pattern.values().length();
            // TODO(leszeks): If all the targets are registers that all happen to be
            // sequential (likely with sequential local variables like in `let [x,y] =
            // a`), write into those directly instead of allocating a temporary
            // RegisterList.
            let outputs = self.register_allocator().new_register_list(count);
            if count > 0 {
                let first_target = *pattern.values().at(0);
                self.builder().set_expression_position(first_target);
            }
            self.builder().array_destructure(outputs, count);
            for i in 0..count {
                let mut target = *pattern.values().at(i);
                self.builder().set_expression_position(target);
                let lhs_data = self.prepare_assignment_lhs(target, AccumulatorPreservingMode::None);
                self.builder().load_accumulator_with_register(outputs.index(i as usize));
                self.build_assignment(lhs_data.p(), op, lookup_hoisting_mode);
            }
            if !self.execution_result().is_effect() {
                self.builder().load_accumulator_with_register(rhs);
            }
            return;
        }
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let value = self.register_allocator().new_register();
        self.builder().store_accumulator_in_register(value);
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = self.build_get_iterator_record(IteratorType::Normal);
        let done = self.register_allocator().new_register();
        self.builder().load_false();
        self.builder().store_accumulator_in_register(done);
        // Try block.
        // Finally block.
        self.build_try_finally(
            {
                let iterator = iterator.p();
                move || {
                    let next_result = self.register_allocator().new_register();
                    let next_value_load_slot = self.feedback_spec().add_load_ic_slot();
                    let next_done_load_slot = self.feedback_spec().add_load_ic_slot();
                    let mut spread: Ptr<Spread> = Ptr::null();
                    let range = pattern.values();
                    for mut target in rt::values(range.begin(), range.end()) {
                        if target.is_spread() {
                            spread = target.as_spread();
                            break;
                        }
                        let default_value = self.get_destructuring_default_value(target.p());
                        self.builder().set_expression_position(target);
                        let lhs_data = self.prepare_assignment_lhs(target, AccumulatorPreservingMode::None);
                        // if (!done) {
                        //   // Make sure we are considered done if .next(), .done or .value
                        //   // fail.
                        //   done = true
                        //   var next_result = iterator.next()
                        //   var tmp_done = next_result.done
                        //   if (!tmp_done) {
                        //     value = next_result.value
                        //     done = false
                        //   }
                        // }
                        // if (done)
                        //   value = undefined
                        rt::object!(is_done = BytecodeLabels::construct(self.zone()));
                        self.builder().load_accumulator_with_register(done);
                        self.builder().jump_if_true(ToBooleanMode::ConvertToBoolean, is_done.make());
                        self.builder().load_true().store_accumulator_in_register(done);
                        self.build_iterator_next(iterator, next_result);
                        self.builder()
                            .load_named_property(
                                next_result,
                                self.ast_string_constants().done_string(),
                                self.feedback_index(next_done_load_slot),
                            )
                            .jump_if_true(ToBooleanMode::ConvertToBoolean, is_done.make());
                        // Only do the assignment if this is not a hole (i.e. 'elided').
                        if !target.is_the_hole_literal() {
                            self.builder()
                                .load_named_property(
                                    next_result,
                                    self.ast_string_constants().value_string(),
                                    self.feedback_index(next_value_load_slot),
                                )
                                .store_accumulator_in_register(next_result)
                                .load_false()
                                .store_accumulator_in_register(done)
                                .load_accumulator_with_register(next_result);
                            // [<pattern> = <init>] = <value>
                            //   becomes (roughly)
                            // temp = <value>.next();
                            // <pattern> = temp === undefined ? <init> : temp;
                            let mut do_assignment = BytecodeLabel::new();
                            if !default_value.is_null() {
                                self.builder().jump_if_not_undefined(do_assignment.p());
                                // Since done == true => temp == undefined, jump directly to using
                                // the default value for that case.
                                is_done.bind(self.builder());
                                self.visit_in_hole_check_elision_scope_for_accumulator_value(default_value);
                            } else {
                                self.builder().jump(do_assignment.p());
                                is_done.bind(self.builder());
                                self.builder().load_undefined();
                            }
                            self.builder().bind(do_assignment.p());
                            self.build_assignment(lhs_data.p(), op, lookup_hoisting_mode);
                        } else {
                            self.builder().load_false().store_accumulator_in_register(done);
                            rt::dcheck!(matches!(lhs_data.assign_type(), AssignType::NON_PROPERTY));
                            is_done.bind(self.builder());
                        }
                    }
                    if !spread.is_null() {
                        let _scope_2 = rt::scoped(RegisterAllocationScope::new(self.p()));
                        let mut is_done = BytecodeLabel::new();
                        // A spread is turned into a loop over the remainer of the iterator.
                        let mut target = spread.expression();
                        self.builder().set_expression_position(spread.cast());
                        let lhs_data = self.prepare_assignment_lhs(target, AccumulatorPreservingMode::None);
                        // var array = [];
                        let array = self.register_allocator().new_register();
                        self.builder()
                            .create_empty_array_literal(self.feedback_index(self.feedback_spec().add_literal_slot()));
                        self.builder().store_accumulator_in_register(array);
                        // If done, jump to assigning empty array
                        self.builder().load_accumulator_with_register(done);
                        self.builder().jump_if_true(ToBooleanMode::ConvertToBoolean, is_done.p());
                        // var index = 0;
                        let index = self.register_allocator().new_register();
                        self.builder().load_literal(Smi::zero());
                        self.builder().store_accumulator_in_register(index);
                        // Set done to true, since it's guaranteed to be true by the time the
                        // array fill completes.
                        self.builder().load_true().store_accumulator_in_register(done);
                        // Fill the array with the iterator.
                        let element_slot = self.feedback_spec().add_store_in_array_literal_ic_slot();
                        self.build_fill_array_with_iterator(
                            *iterator,
                            array,
                            index,
                            next_result,
                            next_value_load_slot,
                            next_done_load_slot,
                            element_slot,
                        );
                        self.builder().bind(is_done.p());
                        // Assign the array to the LHS.
                        self.builder().load_accumulator_with_register(array);
                        self.build_assignment(lhs_data.p(), op, lookup_hoisting_mode);
                    }
                }
            },
            {
                let iterator = iterator.p();
                move |iteration_continuation_token: Register,
                      iteration_continuation_result: Register,
                      message: Register| {
                    // Finish the iteration in the finally block.
                    self.build_finalize_iteration(*iterator, done, iteration_continuation_token);
                }
            },
            CatchPrediction::UNCAUGHT,
            Ptr::null(),
        );
        if !self.execution_result().is_effect() {
            self.builder().load_accumulator_with_register(value);
        }
    }

    /// Convert a destructuring assignment to an object literal into a sequence of
    /// property accesses into the value being assigned (in the accumulator).
    ///
    /// { y, [x++]: a(), ...b.c } = value
    ///
    ///   becomes
    ///
    /// var rest_runtime_callargs = new Array(3);
    /// rest_runtime_callargs[0] = value;
    ///
    /// rest_runtime_callargs[1] = "y";
    /// y = value.y;
    ///
    /// var temp1 = %ToName(x++);
    /// rest_runtime_callargs[2] = temp1;
    /// a() = value[temp1];
    ///
    /// b.c =
    /// %copy_data_properties_with_excluded_properties_on_stack.call(rest_runtime_callargs);
    pub unsafe fn build_destructuring_object_assignment(
        &self,
        pattern: Ptr<ObjectLiteral>,
        op: TokenValue,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        // Store the assignment value in a register.
        let mut rest_runtime_callargs = RegisterList::new();
        let value: Register = if pattern.builder_mut().has_rest_property() {
            rest_runtime_callargs = self.register_allocator().new_register_list(pattern.properties().length());
            rest_runtime_callargs.index(0)
        } else {
            self.register_allocator().new_register()
        };
        self.builder().store_accumulator_in_register(value);
        // if (value === null || value === undefined)
        //   throw new type_error(NonCoercible);
        //
        // Since the first property access on null/undefined will also trigger a
        // type_error, we can elide this check. The exception is when there are no
        // properties and no rest property (this is an empty literal), or when there
        // is only a rest property (as it uses clone_object, which does not throw on
        // null/undefined), or when the first property is a computed name and
        // accessing it can have side effects.
        //
        // TODO(leszeks): Also eliminate this check if the value is known to be
        // non-null (e.g. an object literal).
        let is_empty_pattern = pattern.properties().is_empty();
        let is_only_rest_property = pattern.properties().length() == 1
            && matches!((*pattern.properties().at(0)).kind(), ObjectLiteralPropertyKind::SPREAD);
        let is_first_property_computed_name = !is_empty_pattern
            && (*pattern.properties().at(0)).is_computed_name()
            && !matches!((*pattern.properties().at(0)).kind(), ObjectLiteralPropertyKind::SPREAD);
        if is_empty_pattern || is_only_rest_property || is_first_property_computed_name {
            let mut is_null_or_undefined = BytecodeLabel::new();
            let mut not_null_or_undefined = BytecodeLabel::new();
            self.builder().jump_if_undefined_or_null(is_null_or_undefined.p()).jump(not_null_or_undefined.p());
            self.builder().bind(is_null_or_undefined.p());
            self.builder().set_expression_position(pattern.base.base.base.p());
            self.builder().call_runtime_with_arg(FunctionId::ThrowPatternAssignmentNonCoercible, value);
            self.builder().bind(not_null_or_undefined.p());
        }
        let mut i: i32 = 0;
        let range = pattern.properties();
        for pattern_property in rt::values(range.begin_mut(), range.end_mut()) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            // The key of the pattern becomes the key into the RHS value, and the value
            // of the pattern becomes the target of the assignment.
            //
            // e.g. { a: b } = o becomes b = o.a
            let pattern_key = pattern_property.key();
            let mut target = pattern_property.value();
            let default_value = self.get_destructuring_default_value(target.p());
            self.builder().set_expression_position(target);
            // Calculate this property's key into the assignment RHS value, additionally
            // storing the key for rest_runtime_callargs if needed.
            //
            // The RHS is accessed using the key either by load_named_property (if
            // value_name is valid) or by load_keyed_property (otherwise).
            let mut value_name: Ptr<AstRawString> = Ptr::null();
            let mut value_key = Register::new(Register::INVALID_INDEX);
            if !matches!(pattern_property.kind(), ObjectLiteralPropertyKind::SPREAD) {
                if pattern_key.is_property_name() {
                    value_name = pattern_key.as_literal_mut().as_raw_property_name();
                }
                if pattern.builder_mut().has_rest_property() || value_name.is_null() {
                    if pattern.builder_mut().has_rest_property() {
                        value_key = rest_runtime_callargs.index(i.wrapping_add(1) as usize);
                    } else {
                        value_key = self.register_allocator().new_register();
                    }
                    if pattern_property.is_computed_name() {
                        // { [a()]: b().x } = c
                        // becomes
                        // var tmp = a()
                        // b().x = c[tmp]
                        rt::dcheck!(!pattern_key.is_property_name() || !pattern_key.is_number_literal());
                        self.visit_for_accumulator_value(pattern_key);
                        self.builder().to_name().store_accumulator_in_register(value_key);
                    } else {
                        // We only need the key for non-computed properties when it is numeric
                        // or is being saved for the rest_runtime_callargs.
                        rt::dcheck!(
                            pattern_key.is_number_literal()
                                || (pattern.builder_mut().has_rest_property() && pattern_key.is_property_name())
                        );
                        self.visit_for_register_value_with_destination(pattern_key, value_key);
                    }
                }
            }
            let lhs_data = self.prepare_assignment_lhs(target, AccumulatorPreservingMode::None);
            // Get the value from the RHS.
            if matches!(pattern_property.kind(), ObjectLiteralPropertyKind::SPREAD) {
                // DCHECK_EQ(i, pattern->properties()->length() - 1);
                rt::dcheck!(!value_key.is_valid());
                rt::dcheck!(value_name.is_null());
                if pattern.properties().length() == 1 {
                    // If there is only the rest property, we have no excluded properties.
                    // We can use the clone_object bytecode instead of the more expensive
                    // copy_data_properties_with_excluded_properties_on_stack runtime call.
                    // E.g. for `let { ...rest } = obj;`.
                    rt::dcheck!(pattern.builder_mut().has_rest_property());
                    let flags = CreateObjectLiteralFlags::encode(0, false) as i32;
                    let clone_index = self.feedback_index(self.feedback_spec().add_clone_object_slot());
                    self.builder().clone_object(value, flags, clone_index);
                } else {
                    self.builder().call_runtime_with_args(
                        FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack,
                        rest_runtime_callargs,
                    );
                }
            } else if !value_name.is_null() {
                self.builder().load_named_property(
                    value,
                    value_name,
                    self.feedback_index(self.feedback_spec().add_load_ic_slot()),
                );
            } else {
                rt::dcheck!(value_key.is_valid());
                self.builder()
                    .load_accumulator_with_register(value_key)
                    .load_keyed_property(value, self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()));
            }
            // {<pattern> = <init>} = <value>
            //   becomes
            // temp = <value>;
            // <pattern> = temp === undefined ? <init> : temp;
            if !default_value.is_null() {
                let mut value_not_undefined = BytecodeLabel::new();
                self.builder().jump_if_not_undefined(value_not_undefined.p());
                self.visit_in_hole_check_elision_scope_for_accumulator_value(default_value);
                self.builder().bind(value_not_undefined.p());
            }
            self.build_assignment(lhs_data.p(), op, lookup_hoisting_mode);
            i = i.wrapping_add(1);
        }
        if !self.execution_result().is_effect() {
            self.builder().load_accumulator_with_register(value);
        }
    }

    pub unsafe fn build_assignment(
        &self,
        lhs_data: Ptr<AssignmentLhsData>,
        op: TokenValue,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // Assign the value to the LHS.
        match lhs_data.assign_type() {
            AssignType::NON_PROPERTY => {
                let pattern_as_object = lhs_data.expr().as_object_literal_mut();
                if !pattern_as_object.is_null() {
                    // Split object literals into destructuring.
                    self.build_destructuring_object_assignment(pattern_as_object, op, lookup_hoisting_mode);
                } else {
                    let pattern_as_array = lhs_data.expr().as_array_literal_mut();
                    if !pattern_as_array.is_null() {
                        // Split object literals into destructuring.
                        self.build_destructuring_array_assignment(pattern_as_array, op, lookup_hoisting_mode);
                    } else {
                        rt::dcheck!(lhs_data.expr().base.is_variable_proxy());
                        let proxy = lhs_data.expr().as_variable_proxy_mut();
                        self.build_variable_assignment(proxy.var(), op, proxy.hole_check_mode(), lookup_hoisting_mode);
                    }
                }
            }
            AssignType::NAMED_PROPERTY => {
                self.build_set_named_property(lhs_data.object_expr(), lhs_data.object(), lhs_data.name());
            }
            AssignType::KEYED_PROPERTY => {
                let slot = self.feedback_spec().add_keyed_store_ic_slot(self.language_mode());
                let mut value = Register::new(Register::INVALID_INDEX);
                if !self.execution_result().is_effect() {
                    value = self.register_allocator().new_register();
                    self.builder().store_accumulator_in_register(value);
                }
                if V8_FLAGS.private_field_bytecodes.to_value() && lhs_data.is_private_field() {
                    let mut depth = lhs_data.depth();
                    let context = self.execution_context().previous(depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = context.reg();
                        depth = 0;
                    } else {
                        context_reg = self.execution_context().reg();
                    }
                    self.builder().set_private_field(
                        context_reg,
                        lhs_data.slot_index(),
                        depth,
                        lhs_data.object(),
                        self.feedback_index(slot),
                    );
                } else {
                    self.builder().set_keyed_property(
                        lhs_data.object(),
                        lhs_data.key(),
                        self.feedback_index(slot),
                        self.language_mode(),
                    );
                }
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                self.builder()
                    .store_accumulator_in_register(lhs_data.super_property_args().index(3))
                    .call_runtime_with_args(FunctionId::StoreToSuper, lhs_data.super_property_args());
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                self.builder()
                    .store_accumulator_in_register(lhs_data.super_property_args().index(3))
                    .call_runtime_with_args(FunctionId::StoreKeyedToSuper, lhs_data.super_property_args());
            }
            AssignType::PRIVATE_METHOD => {
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.build_invalid_property_access(
                    MessageTemplate::InvalidPrivateMethodWrite,
                    lhs_data.expr().as_property(),
                );
            }
            AssignType::PRIVATE_GETTER_ONLY => {
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.build_invalid_property_access(
                    MessageTemplate::InvalidPrivateSetterAccess,
                    lhs_data.expr().as_property(),
                );
            }
            AssignType::PRIVATE_SETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let mut value = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(value);
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.build_private_setter_access(lhs_data.object(), lhs_data.key(), value);
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let mut value = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(value);
                let property = lhs_data.expr().as_property();
                self.build_private_debug_dynamic_set(property, lhs_data.object(), value);
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
        }
    }

    pub unsafe fn visit_assignment(&self, expr: Ptr<Assignment>) {
        let lhs_data = self.prepare_assignment_lhs(expr.target(), AccumulatorPreservingMode::None);
        self.visit_for_accumulator_value(expr.value());
        self.builder().set_expression_position(expr.cast());
        self.build_assignment(lhs_data.p(), expr.op(), expr.lookup_hoisting_mode());
    }

    pub unsafe fn visit_compound_assignment(&self, expr: Ptr<CompoundAssignment>) {
        let lhs_data = self.prepare_assignment_lhs(expr.target(), AccumulatorPreservingMode::None);
        // Evaluate the value and potentially handle compound assignments by loading
        // the left-hand side value and performing a binary operation.
        match lhs_data.assign_type() {
            AssignType::NON_PROPERTY => {
                let proxy = expr.target().as_variable_proxy_mut();
                self.build_variable_load(proxy.var(), proxy.hole_check_mode(), TypeofMode::NotInside);
            }
            AssignType::NAMED_PROPERTY => {
                self.build_load_named_property(lhs_data.object_expr(), lhs_data.object(), lhs_data.name());
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                let slot = self.feedback_spec().add_keyed_load_ic_slot();
                if V8_FLAGS.private_field_bytecodes.to_value() && lhs_data.is_private_field() {
                    let mut depth = lhs_data.depth();
                    let context = self.execution_context().previous(depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = context.reg();
                        depth = 0;
                    } else {
                        context_reg = self.execution_context().reg();
                    }
                    self.builder().get_private_field(
                        context_reg,
                        lhs_data.slot_index(),
                        depth,
                        lhs_data.object(),
                        self.feedback_index(slot),
                    );
                    break 'switch;
                }
                self.builder().load_accumulator_with_register(lhs_data.key());
                self.build_load_keyed_property(lhs_data.object(), slot);
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                self.builder().call_runtime_with_args(
                    FunctionId::LoadFromSuper,
                    Ptr::to(&mut lhs_data.super_property_args()).truncate(3),
                );
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                self.builder().call_runtime_with_args(
                    FunctionId::LoadKeyedFromSuper,
                    Ptr::to(&mut lhs_data.super_property_args()).truncate(3),
                );
            }
            // build_assignment() will throw an error about the private method being
            // read-only.
            AssignType::PRIVATE_METHOD => {
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.builder().load_accumulator_with_register(lhs_data.key());
            }
            // For read-only properties, build_assignment() will throw an error about
            // the missing setter.
            AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.build_private_getter_access(lhs_data.object(), lhs_data.key());
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                // The property access is invalid, but if the brand check fails too, we
                // need to return the error from the brand check.
                let property = lhs_data.expr().as_property();
                self.build_private_brand_check(property, lhs_data.object());
                self.build_invalid_property_access(
                    MessageTemplate::InvalidPrivateGetterAccess,
                    lhs_data.expr().as_property(),
                );
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let property = lhs_data.expr().as_property();
                self.build_private_debug_dynamic_get(property, lhs_data.object());
            }
        }
        let binop = expr.binary_operation();
        let mut short_circuit = BytecodeLabel::new();
        if matches!(binop.op(), TokenValue::Nullish) {
            let mut nullish = BytecodeLabel::new();
            self.builder().jump_if_undefined_or_null(nullish.p()).jump(short_circuit.p()).bind(nullish.p());
            self.visit_in_hole_check_elision_scope_for_accumulator_value(expr.value());
        } else if matches!(binop.op(), TokenValue::Or) {
            self.builder().jump_if_true(ToBooleanMode::ConvertToBoolean, short_circuit.p());
            self.visit_in_hole_check_elision_scope_for_accumulator_value(expr.value());
        } else if matches!(binop.op(), TokenValue::And) {
            self.builder().jump_if_false(ToBooleanMode::ConvertToBoolean, short_circuit.p());
            self.visit_in_hole_check_elision_scope_for_accumulator_value(expr.value());
        } else if expr.value().is_smi_literal() {
            self.builder().binary_operation_smi_literal(
                binop.op(),
                expr.value().as_literal_mut().as_smi_literal(),
                FEEDBACK_IS_EMBEDDED,
            );
        } else {
            let old_value = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(old_value);
            self.visit_for_accumulator_value(expr.value());
            self.builder().binary_operation(binop.op(), old_value, FEEDBACK_IS_EMBEDDED);
        }
        self.builder().set_expression_position(expr.base.base.p());
        self.build_assignment(lhs_data.p(), expr.op(), expr.lookup_hoisting_mode());
        self.builder().bind(short_circuit.p());
    }

    /// Suspends the generator to resume at the next suspend_id, with output stored
    /// in the accumulator. When the generator is resumed, the sent value is loaded
    /// in the accumulator.
    pub unsafe fn build_suspend_point(&self, position: i32) {
        // Because we eliminate jump targets in dead code, we also eliminate resumes
        // when the suspend is not emitted because otherwise the below call to Bind
        // would start a new basic block and the code would be considered alive.
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        let suspend_id = self.suspend_count;
        self.m().suspend_count = suspend_id.wrapping_add(1);
        let registers = self.register_allocator().all_live_registers();
        // Save context, registers, and state. This bytecode then returns the value
        // in the accumulator.
        self.builder().set_expression_position_i32(position);
        self.builder().suspend_generator(self.generator_object(), registers, suspend_id);
        // Upon resume, we continue here.
        self.builder().bind_bytecode_jump_table(self.generator_jump_table, suspend_id);
        // Clobbers all registers and sets the accumulator to the
        // [[input_or_debug_pos]] slot of the generator object.
        self.builder().resume_generator(self.generator_object(), registers);
    }

    pub unsafe fn visit_yield(&self, expr: Ptr<Yield>) {
        self.builder().set_expression_position(expr.base.base.p());
        self.visit_for_accumulator_value(expr.expression());
        if self.builder().remainder_of_block_is_dead() {
            return;
        }
        let is_async = is_async_generator_function(self.function_kind());
        // If this is not the first yield
        if self.suspend_count > 0 {
            if is_async {
                // async_generator yields (with the exception of the initial yield)
                // delegate work to the async_generator_yield_with_await stub, which Awaits
                // the operand and on success, wraps the value in an IteratorResult.
                //
                // In the spec the Await is a separate operation, but they are combined
                // here to reduce bytecode size.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let args = self.register_allocator().new_register_list(2);
                // generator
                // value
                self.builder()
                    .move_register(self.generator_object(), args.index(0))
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::InlineAsyncGeneratorYieldWithAwait, args);
            } else {
                // Generator yields (with the exception of the initial yield) wrap the
                // value into IteratorResult.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let args = self.register_allocator().new_register_list(2);
                // value
                // generator
                self.builder()
                    .store_accumulator_in_register(args.index(0))
                    .move_register(self.generator_object(), args.index(1))
                    .call_runtime_with_args(FunctionId::InlineGeneratorYieldResult, args);
            }
        }
        self.build_suspend_point(expr.position());
        // At this point, the generator has been resumed, with the received value in
        // the accumulator.

        // TODO(caitp): remove once yield* desugaring for async generators is handled
        // in BytecodeGenerator.
        if matches!(expr.on_abrupt_resume(), OnAbruptResume::NoControl) {
            rt::dcheck!(is_async);
            return;
        }
        let input = self.register_allocator().new_register();
        self.builder()
            .store_accumulator_in_register(input)
            .call_runtime_with_arg(FunctionId::InlineGeneratorGetResumeMode, self.generator_object());
        // Now dispatch on resume mode. NextAllocSkipped is never observed here;
        // every resume path overwrites resume_mode first.
        const { assert!(ResumeMode::Next as i32 + 1 == ResumeMode::NextTrySkipAlloc as i32) };
        const { assert!(ResumeMode::NextTrySkipAlloc as i32 + 1 == ResumeMode::Return as i32) };
        const { assert!(ResumeMode::Return as i32 + 1 == ResumeMode::Throw as i32) };
        const { assert!(ResumeMode::Throw as i32 + 1 == ResumeMode::Rethrow as i32) };
        let jump_table = self.builder().allocate_jump_table(if is_async { 4 } else { 3 }, ResumeMode::Next as i32);
        self.builder().switch_on_smi_no_feedback(jump_table);
        if is_async {
            // Resume with rethrow (switch fallthrough).
            // This case is only necessary in async generators.
            self.builder().set_expression_position(expr.base.base.p());
            self.builder().load_accumulator_with_register(input);
            self.builder().re_throw();
            // Add label for Throw (next case).
            self.builder().bind_bytecode_jump_table(jump_table, ResumeMode::Throw as i32);
        }
        // Resume with throw (switch fallthrough in sync case).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::Throw.
        self.builder().set_expression_position(expr.base.base.p());
        self.builder().load_accumulator_with_register(input);
        self.builder().throw();
        // Resume with return.
        self.builder().bind_bytecode_jump_table(jump_table, ResumeMode::Return as i32);
        self.builder().load_accumulator_with_register(input);
        if is_async {
            self.execution_control().async_return_accumulator(NO_SOURCE_POSITION);
        } else {
            self.execution_control().return_accumulator(NO_SOURCE_POSITION);
        }
        // Resume with next.
        self.builder().bind_bytecode_jump_table(jump_table, ResumeMode::Next as i32);
        self.builder().bind_bytecode_jump_table(jump_table, ResumeMode::NextTrySkipAlloc as i32);
        self.build_increment_block_coverage_counter_if_enabled_ast_node(
            expr.base.base.base.p(),
            SourceRangeKind::Continuation,
        );
        self.builder().load_accumulator_with_register(input);
    }

    /// Desugaring of (yield* iterable)
    ///
    ///   do {
    ///     const Next = 0;
    ///     const Return = 1;
    ///     const Throw = 2;
    ///
    ///     let output; // uninitialized
    ///
    ///     let iteratorRecord = GetIterator(iterable);
    ///     let iterator = iteratorRecord.[[Iterator]];
    ///     let next = iteratorRecord.[[next_method]];
    ///     let input = undefined;
    ///     let resumeMode = Next;
    ///
    ///     while (true) {
    ///       // From the generator to the iterator:
    ///       // Forward input according to resumeMode and obtain output.
    ///       switch (resumeMode) {
    ///         case Next:
    ///           output = next.[[Call]](iterator, « »);;
    ///           break;
    ///         case Return:
    ///           let iteratorReturn = iterator.return;
    ///           if (IS_NULL_OR_UNDEFINED(iteratorReturn)) {
    ///             if (IS_ASYNC_GENERATOR) input = await input;
    ///             return input;
    ///           }
    ///           output = iteratorReturn.[[Call]](iterator, «input»);
    ///           break;
    ///         case Throw:
    ///           let iteratorThrow = iterator.throw;
    ///           if (IS_NULL_OR_UNDEFINED(iteratorThrow)) {
    ///             let iteratorReturn = iterator.return;
    ///             if (!IS_NULL_OR_UNDEFINED(iteratorReturn)) {
    ///               output = iteratorReturn.[[Call]](iterator, « »);
    ///               if (IS_ASYNC_GENERATOR) output = await output;
    ///               if (!IS_RECEIVER(output)) %ThrowIterResultNotAnObject(output);
    ///             }
    ///             throw make_type_error(ThrowMethodMissing);
    ///           }
    ///           output = iteratorThrow.[[Call]](iterator, «input»);
    ///           break;
    ///       }
    ///
    ///       if (IS_ASYNC_GENERATOR) output = await output;
    ///       if (!IS_RECEIVER(output)) %ThrowIterResultNotAnObject(output);
    ///       if (output.done) break;
    ///
    ///       // From the generator to its user:
    ///       // Forward output, receive new input, and determine resume mode.
    ///       if (IS_ASYNC_GENERATOR) {
    ///         // Resolve the promise for the current AsyncGeneratorRequest.
    ///         %_AsyncGeneratorResolve(output.value, /* done = */ false)
    ///       }
    ///       input = Suspend(output);
    ///       resumeMode = %generator_get_resume_mode();
    ///     }
    ///
    ///     if (resumeMode === Return) {
    ///       return output.value;
    ///     }
    ///     output.value
    ///   }
    pub unsafe fn visit_yield_star(&self, expr: Ptr<YieldStar>) {
        let output = self.register_allocator().new_register();
        let resume_mode = self.register_allocator().new_register();
        let iterator_type: IteratorType =
            if is_async_generator_function(self.function_kind()) { IteratorType::Async } else { IteratorType::Normal };
        {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let iterator_and_input = self.register_allocator().new_register_list(2);
            self.visit_for_accumulator_value(expr.expression());
            if self.builder().remainder_of_block_is_dead() {
                return;
            }
            // next method
            let iterator = self.build_get_iterator_record_register(
                self.register_allocator().new_register(),
                iterator_and_input.index(0),
                iterator_type,
            );
            let input = iterator_and_input.index(1);
            self.builder().load_undefined().store_accumulator_in_register(input);
            self.builder()
                .load_literal(Smi::from_int(ResumeMode::Next as i32))
                .store_accumulator_in_register(resume_mode);
            // This loop builder does not construct counters as the loop is not
            // visible to the user, and we therefore neither pass the block coverage
            // builder nor the expression.
            //
            // In addition to the normal suspend for yield*, a yield* in an async
            // generator has 2 additional suspends:
            //   - One for awaiting the iterator result of closing the generator when
            //     resumed with a "throw" completion, and a throw method is not
            //     present on the delegated iterator
            //   - One for awaiting the iterator result yielded by the delegated
            //     iterator

            rt::object!(
                loop_builder = LoopBuilder::construct(self.builder(), Ptr::null(), Ptr::null(), self.feedback_spec())
            );
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(self.p(), loop_builder));
            {
                rt::object!(after_switch = BytecodeLabels::construct(self.zone()));
                // The table is based at Return, so every mode below it (the whole
                // Next family) falls through to the default case below.
                let switch_jump_table = self.builder().allocate_jump_table(2, ResumeMode::Return as i32);
                self.builder().load_accumulator_with_register(resume_mode).switch_on_smi_no_feedback(switch_jump_table);
                // Fallthrough to default case.
                // TODO(ignition): Add debug code to check that {resume_mode} really is
                // {JSGeneratorObject::Next} or
                // {JSGeneratorObject::NextTrySkipAlloc} in this case.
                const { assert!((ResumeMode::Next as i32) < ResumeMode::Return as i32) };
                const { assert!((ResumeMode::NextTrySkipAlloc as i32) < ResumeMode::Return as i32) };
                let slot = self.feedback_spec().add_call_ic_slot();
                self.builder().call_property(iterator.next(), iterator_and_input, self.feedback_index(slot));
                self.builder().jump(after_switch.make());
                const { assert!(ResumeMode::Return as i32 + 1 == ResumeMode::Throw as i32) };
                self.builder().bind_bytecode_jump_table(switch_jump_table, ResumeMode::Return as i32);
                {
                    let return_string = self.ast_string_constants().return_string();
                    rt::object!(no_return_method = BytecodeLabels::construct(self.zone()));
                    self.build_call_iterator_method(
                        iterator.object(),
                        return_string,
                        iterator_and_input,
                        after_switch.make(),
                        no_return_method,
                    );
                    no_return_method.bind(self.builder());
                    self.builder().load_accumulator_with_register(input);
                    if matches!(iterator_type, IteratorType::Async) {
                        // Await input.
                        self.build_await(expr.position());
                        self.execution_control().async_return_accumulator(NO_SOURCE_POSITION);
                    } else {
                        self.execution_control().return_accumulator(NO_SOURCE_POSITION);
                    }
                }
                self.builder().bind_bytecode_jump_table(switch_jump_table, ResumeMode::Throw as i32);
                {
                    let throw_string = self.ast_string_constants().throw_string();
                    rt::object!(no_throw_method = BytecodeLabels::construct(self.zone()));
                    self.build_call_iterator_method(
                        iterator.object(),
                        throw_string,
                        iterator_and_input,
                        after_switch.make(),
                        no_throw_method,
                    );
                    // If there is no "throw" method, perform IteratorClose, and finally
                    // throw a type_error.
                    no_throw_method.bind(self.builder());
                    self.build_iterator_close(iterator.p(), expr.base.base.p());
                    self.builder().call_runtime(FunctionId::ThrowThrowMethodMissing);
                }
                after_switch.bind(self.builder());
            }
            if matches!(iterator_type, IteratorType::Async) {
                // Await the result of the method invocation.
                self.build_await(expr.position());
            }
            // Check that output is an object.
            let mut check_if_done = BytecodeLabel::new();
            self.builder()
                .store_accumulator_in_register(output)
                .jump_if_js_receiver(check_if_done.p())
                .call_runtime_with_arg(FunctionId::ThrowIteratorResultNotAnObject, output);
            self.builder().bind(check_if_done.p());
            // Break once output.done is true.
            self.builder().load_named_property(
                output,
                self.ast_string_constants().done_string(),
                self.feedback_index(self.feedback_spec().add_load_ic_slot()),
            );
            loop_builder.break_if_true(ToBooleanMode::ConvertToBoolean);
            // Suspend the current generator.
            if matches!(iterator_type, IteratorType::Normal) {
                self.builder().load_accumulator_with_register(output);
            } else {
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                rt::dcheck!(matches!(iterator_type, IteratorType::Async));
                // If generatorKind is async, perform
                // async_generator_resolve(output.value, /* done = */ false), which will
                // resolve the current AsyncGeneratorRequest's promise with
                // output.value.
                self.builder().load_named_property(
                    output,
                    self.ast_string_constants().value_string(),
                    self.feedback_index(self.feedback_spec().add_load_ic_slot()),
                );
                let args = self.register_allocator().new_register_list(3);
                // generator
                // value
                // done
                self.builder()
                    .move_register(self.generator_object(), args.index(0))
                    .store_accumulator_in_register(args.index(1))
                    .load_false()
                    .store_accumulator_in_register(args.index(2))
                    .call_runtime_with_args(FunctionId::InlineAsyncGeneratorResolve, args);
            }
            self.build_suspend_point(expr.position());
            self.builder().store_accumulator_in_register(input);
            self.builder()
                .call_runtime_with_arg(FunctionId::InlineGeneratorGetResumeMode, self.generator_object())
                .store_accumulator_in_register(resume_mode);
            loop_builder.bind_continue_target();
        }
        // Decide if we trigger a return or if the yield* expression should just
        // produce a value.
        let mut completion_is_output_value = BytecodeLabel::new();
        let output_value = self.register_allocator().new_register();
        self.builder()
            .load_named_property(
                output,
                self.ast_string_constants().value_string(),
                self.feedback_index(self.feedback_spec().add_load_ic_slot()),
            )
            .store_accumulator_in_register(output_value)
            .load_literal(Smi::from_int(ResumeMode::Return as i32))
            .compare_reference(resume_mode)
            .jump_if_false(ToBooleanMode::AlreadyBoolean, completion_is_output_value.p())
            .load_accumulator_with_register(output_value);
        if matches!(iterator_type, IteratorType::Async) {
            self.execution_control().async_return_accumulator(NO_SOURCE_POSITION);
        } else {
            self.execution_control().return_accumulator(NO_SOURCE_POSITION);
        }
        self.builder().bind(completion_is_output_value.p());
        self.build_increment_block_coverage_counter_if_enabled_ast_node(
            expr.base.base.base.p(),
            SourceRangeKind::Continuation,
        );
        self.builder().load_accumulator_with_register(output_value);
    }

    pub unsafe fn build_await(&self, position: i32) {
        // Rather than HandlerTable::UNCAUGHT, async functions use
        // HandlerTable::ASYNC_AWAIT to communicate that top-level exceptions are
        // transformed into promise rejections. This is necessary to prevent emitting
        // multiple debug events for the same uncaught exception. There is no point
        // in the body of an async function where catch prediction is
        // HandlerTable::UNCAUGHT.
        rt::dcheck!(
            !matches!(self.catch_prediction(), CatchPrediction::UNCAUGHT)
                || Scope::is_repl_mode_scope(&*self.info().scope())
        );
        {
            // Await(operand) and suspend.
            let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut await_intrinsic_id = FunctionId::DebugBreakOnBytecode;
            if is_async_generator_function(self.function_kind()) {
                await_intrinsic_id = FunctionId::InlineAsyncGeneratorAwait;
            } else {
                await_intrinsic_id = FunctionId::InlineAsyncFunctionAwait;
            }
            let args = self.register_allocator().new_register_list(2);
            self.builder()
                .move_register(self.generator_object(), args.index(0))
                .store_accumulator_in_register(args.index(1))
                .call_runtime_with_args(await_intrinsic_id, args);
        }
        self.build_suspend_point(position);
        let input = self.register_allocator().new_register();
        let resume_mode = self.register_allocator().new_register();
        // Now dispatch on resume mode. The skip-allocation handshake is only set on
        // JS_GENERATOR_OBJECT_TYPE receivers, which never await.
        let mut resume_next = BytecodeLabel::new();
        self.builder()
            .store_accumulator_in_register(input)
            .call_runtime_with_arg(FunctionId::InlineGeneratorGetResumeMode, self.generator_object())
            .store_accumulator_in_register(resume_mode)
            .load_literal(Smi::from_int(ResumeMode::Next as i32))
            .compare_reference(resume_mode)
            .jump_if_true(ToBooleanMode::AlreadyBoolean, resume_next.p());
        // Resume with "throw" completion (rethrow the received value).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::Throw.
        self.builder().load_accumulator_with_register(input).re_throw();
        // Resume with next.
        self.builder().bind(resume_next.p());
        self.builder().load_accumulator_with_register(input);
    }

    pub unsafe fn visit_await(&self, expr: Ptr<Await>) {
        self.builder().set_expression_position(expr.base.base.p());
        self.visit_for_accumulator_value(expr.expression());
        self.build_await(expr.position());
        self.build_increment_block_coverage_counter_if_enabled_ast_node(
            expr.base.base.base.p(),
            SourceRangeKind::Continuation,
        );
    }

    pub unsafe fn visit_throw(&self, expr: Ptr<Throw>) {
        self.allocate_block_coverage_slot_if_enabled(expr.base.base.p(), SourceRangeKind::Continuation);
        self.visit_for_accumulator_value(expr.exception());
        self.builder().set_expression_position(expr.cast());
        self.builder().throw();
    }

    pub unsafe fn visit_property_load(&self, obj: Register, property: Ptr<Property>) {
        if property.is_optional_chain_link() {
            rt::dcheck!(!self.optional_chaining_null_labels.is_null());
            let right_range =
                self.allocate_block_coverage_slot_if_enabled(property.base.base.p(), SourceRangeKind::Right);
            self.builder()
                .load_accumulator_with_register(obj)
                .jump_if_undefined_or_null(self.optional_chaining_null_labels.make());
            self.build_increment_block_coverage_counter_if_enabled(right_range);
        }
        let property_kind = Property::get_assign_type(property);
        match property_kind {
            AssignType::NON_PROPERTY => {
                unreachable!();
            }
            AssignType::NAMED_PROPERTY => {
                self.builder().set_expression_position(property.cast());
                let name = property.key().as_literal_mut().as_raw_property_name();
                self.build_load_named_property(property.obj(), obj, name);
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                if V8_FLAGS.private_field_bytecodes.to_value() && property.is_private_reference() {
                    self.builder().set_expression_position(property.cast());
                    rt::dcheck!(property.key().base.is_variable_proxy());
                    let var = property.key().as_variable_proxy_mut().var();
                    let mut depth = self.execution_context().context_chain_depth(var.scope());
                    let context = self.execution_context().previous(depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = context.reg();
                        depth = 0;
                    } else {
                        context_reg = self.execution_context().reg();
                    }
                    self.builder().get_private_field(
                        context_reg,
                        var.index(),
                        depth,
                        obj,
                        self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()),
                    );
                    break 'switch;
                }
                self.visit_for_accumulator_value_as_property_key(property.key());
                self.builder().set_expression_position(property.cast());
                self.build_load_keyed_property(obj, self.feedback_spec().add_keyed_load_ic_slot());
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                self.visit_named_super_property_load(property, Register::invalid_value());
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                self.visit_keyed_super_property_load(property, Register::invalid_value());
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                self.build_private_brand_check(property, obj);
                self.build_invalid_property_access(MessageTemplate::InvalidPrivateGetterAccess, property);
            }
            AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let key = self.visit_for_register_value(property.key());
                self.build_private_brand_check(property, obj);
                self.build_private_getter_access(obj, key);
            }
            AssignType::PRIVATE_METHOD => {
                self.build_private_brand_check(property, obj);
                // In the case of private methods, property->key() is the function to be
                // loaded (stored in a context slot), so load this directly.
                self.visit_for_accumulator_value(property.key());
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                self.build_private_debug_dynamic_get(property, obj);
            }
        }
    }

    pub unsafe fn build_private_debug_dynamic_get(&self, property: Ptr<Property>, obj: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let args = self.register_allocator().new_register_list(2);
        let private_name = property.key().as_variable_proxy_mut().var();
        self.builder()
            .move_register(obj, args.index(0))
            .load_literal_ast_raw_string(private_name.raw_name())
            .store_accumulator_in_register(args.index(1))
            .call_runtime_with_args(FunctionId::GetPrivateMember, args);
    }

    pub unsafe fn build_private_debug_dynamic_set(&self, property: Ptr<Property>, obj: Register, value: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let args = self.register_allocator().new_register_list(3);
        let private_name = property.key().as_variable_proxy_mut().var();
        self.builder()
            .move_register(obj, args.index(0))
            .load_literal_ast_raw_string(private_name.raw_name())
            .store_accumulator_in_register(args.index(1))
            .move_register(value, args.index(2))
            .call_runtime_with_args(FunctionId::SetPrivateMember, args);
    }

    pub unsafe fn build_private_debug_dynamic_in(
        &self,
        private_name: Ptr<Variable>,
        object_expression: Ptr<Expression>,
    ) {
        rt::dcheck!(matches!(private_name.mode(), VariableMode::Dynamic));
        self.visit_for_accumulator_value(object_expression);
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let args = self.register_allocator().new_register_list(2);
        self.builder().set_expression_position(object_expression);
        self.builder()
            .store_accumulator_in_register(args.index(0))
            .load_literal_ast_raw_string(private_name.raw_name())
            .store_accumulator_in_register(args.index(1))
            .call_runtime_with_args(FunctionId::HasPrivateMember, args);
        self.execution_result().set_result_is_boolean();
    }

    pub unsafe fn build_private_getter_access(&self, object: Register, accessor_pair: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let accessor = self.register_allocator().new_register();
        let args = self.register_allocator().new_register_list(1);
        self.builder()
            .call_runtime_with_arg(FunctionId::LoadPrivateGetter, accessor_pair)
            .store_accumulator_in_register(accessor)
            .move_register(object, args.index(0))
            .call_property(accessor, args, self.feedback_index(self.feedback_spec().add_call_ic_slot()));
    }

    pub unsafe fn build_private_setter_access(&self, object: Register, accessor_pair: Register, value: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let accessor = self.register_allocator().new_register();
        let args = self.register_allocator().new_register_list(2);
        self.builder()
            .call_runtime_with_arg(FunctionId::LoadPrivateSetter, accessor_pair)
            .store_accumulator_in_register(accessor)
            .move_register(object, args.index(0))
            .move_register(value, args.index(1))
            .call_property(accessor, args, self.feedback_index(self.feedback_spec().add_call_ic_slot()));
    }

    pub unsafe fn build_private_method_in(&self, private_name: Ptr<Variable>, object_expression: Ptr<Expression>) {
        rt::dcheck!(is_private_method_or_accessor_variable_mode(private_name.mode()));
        let scope = private_name.scope().as_class_scope_mut();
        if private_name.is_static() {
            // For static private methods, "#privatemethod in ..." only returns true for
            // the class constructor.
            if scope.class_variable().is_null() {
                // Can only happen via the debugger. See comment in
                // build_private_brand_check.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let args = self.register_allocator().new_register_list(2);
                self.builder()
                    .load_literal(Smi::from_enum_message_template(
                        MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger,
                    ))
                    .store_accumulator_in_register(args.index(0))
                    .load_literal_ast_raw_string(private_name.raw_name())
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::NewError, args)
                    .throw();
            } else {
                self.visit_for_accumulator_value(object_expression);
                let object = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(object);
                let mut is_object = BytecodeLabel::new();
                self.builder().jump_if_js_receiver(is_object.p());
                let args = self.register_allocator().new_register_list(3);
                self.builder()
                    .store_accumulator_in_register(args.index(2))
                    .load_literal(Smi::from_enum_message_template(MessageTemplate::InvalidInOperatorUse))
                    .store_accumulator_in_register(args.index(0))
                    .load_literal_ast_raw_string(private_name.raw_name())
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::NewTypeError, args)
                    .throw();
                self.builder().bind(is_object.p());
                self.build_variable_load_for_accumulator_value(
                    scope.class_variable(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                self.builder().compare_reference(object);
            }
        } else {
            self.build_variable_load_for_accumulator_value(scope.brand(), HoleCheckMode::Elided, TypeofMode::NotInside);
            let brand = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(brand);
            self.visit_for_accumulator_value(object_expression);
            self.builder().set_expression_position(object_expression);
            let slot = self.feedback_spec().add_keyed_has_ic_slot();
            self.builder().compare_operation(TokenValue::In, brand, self.feedback_index(slot));
            self.execution_result().set_result_is_boolean();
        }
    }

    pub unsafe fn build_private_brand_check(&self, property: Ptr<Property>, object: Register) {
        let private_name = property.key().as_variable_proxy_mut().var();
        rt::dcheck!(is_private_method_or_accessor_variable_mode(private_name.mode()));
        let scope = private_name.scope().as_class_scope_mut();
        self.builder().set_expression_position(property.cast());
        if private_name.is_static() {
            // For static private methods, the only valid receiver is the class.
            // Load the class constructor.
            if scope.class_variable().is_null() {
                // If the static private method has not been used used in source
                // code (either explicitly or through the presence of eval), but is
                // accessed by the debugger at runtime, reference to the class variable
                // is not available since it was not be context-allocated. Therefore we
                // can't build a branch check, and throw an reference_error as if the
                // method was optimized away.
                // TODO(joyee): get a reference to the class constructor through
                // something other than scope->class_variable() in this scenario.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let args = self.register_allocator().new_register_list(2);
                self.builder()
                    .load_literal(Smi::from_enum_message_template(
                        MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger,
                    ))
                    .store_accumulator_in_register(args.index(0))
                    .load_literal_ast_raw_string(private_name.raw_name())
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::NewError, args)
                    .throw();
            } else {
                self.build_variable_load_for_accumulator_value(
                    scope.class_variable(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                let mut return_check = BytecodeLabel::new();
                self.builder().compare_reference(object).jump_if_true(ToBooleanMode::AlreadyBoolean, return_check.p());
                let name = scope.class_variable().raw_name();
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let args = self.register_allocator().new_register_list(2);
                self.builder()
                    .load_literal(Smi::from_enum_message_template(MessageTemplate::InvalidPrivateBrandStatic))
                    .store_accumulator_in_register(args.index(0))
                    .load_literal_ast_raw_string(name)
                    .store_accumulator_in_register(args.index(1))
                    .call_runtime_with_args(FunctionId::NewTypeError, args)
                    .throw();
                self.builder().bind(return_check.p());
            }
        } else {
            self.build_variable_load_for_accumulator_value(scope.brand(), HoleCheckMode::Elided, TypeofMode::NotInside);
            self.builder()
                .load_keyed_property(object, self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()));
        }
    }

    pub unsafe fn visit_property_load_for_register(&self, obj: Register, expr: Ptr<Property>, destination: Register) {
        rt::object!(result_scope = ValueResultScope::construct(self.p()));
        self.visit_property_load(obj, expr);
        self.builder().store_accumulator_in_register(destination);
    }

    /// Visit a named super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn visit_named_super_property_load(&self, property: Ptr<Property>, opt_receiver_out: Register) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        if V8_FLAGS.super_ic.to_value() {
            let receiver = self.register_allocator().new_register();
            self.build_this_variable_load();
            self.builder().store_accumulator_in_register(receiver);
            self.build_variable_load(
                property.obj().as_super_property_reference().home_object().var(),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            self.builder().set_expression_position(property.cast());
            let name = property.key().as_literal_mut().as_raw_property_name();
            let slot = self.get_cached_load_super_ic_slot(name);
            self.builder().load_named_property_from_super(receiver, name, self.feedback_index(slot));
            if opt_receiver_out.is_valid() {
                self.builder().move_register(receiver, opt_receiver_out);
            }
        } else {
            let args = self.register_allocator().new_register_list(3);
            self.build_this_variable_load();
            self.builder().store_accumulator_in_register(args.index(0));
            self.build_variable_load(
                property.obj().as_super_property_reference().home_object().var(),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            self.builder().store_accumulator_in_register(args.index(1));
            self.builder().set_expression_position(property.cast());
            self.builder()
                .load_literal_ast_raw_string(property.key().as_literal_mut().as_raw_property_name())
                .store_accumulator_in_register(args.index(2))
                .call_runtime_with_args(FunctionId::LoadFromSuper, args);
            if opt_receiver_out.is_valid() {
                self.builder().move_register(args.index(0), opt_receiver_out);
            }
        }
    }

    /// Visit a keyed super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn visit_keyed_super_property_load(&self, property: Ptr<Property>, opt_receiver_out: Register) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let args = self.register_allocator().new_register_list(3);
        self.build_this_variable_load();
        self.builder().store_accumulator_in_register(args.index(0));
        self.build_variable_load(
            property.obj().as_super_property_reference().home_object().var(),
            HoleCheckMode::Elided,
            TypeofMode::NotInside,
        );
        self.builder().store_accumulator_in_register(args.index(1));
        self.visit_for_register_value_with_destination(property.key(), args.index(2));
        self.builder().set_expression_position(property.cast());
        self.builder().call_runtime_with_args(FunctionId::LoadKeyedFromSuper, args);
        if opt_receiver_out.is_valid() {
            self.builder().move_register(args.index(0), opt_receiver_out);
        }
    }

    pub unsafe fn build_optional_chain(&self, expression_func: impl Fn() + Copy) {
        self.build_optional_chain_with_else_func(expression_func, move || {
            self.builder().load_undefined();
        });
    }

    pub unsafe fn visit_optional_chain(&self, expr: Ptr<OptionalChain>) {
        self.build_optional_chain(move || {
            self.visit_for_accumulator_value(expr.expression());
        });
    }

    pub unsafe fn visit_property(&self, expr: Ptr<Property>) {
        let property_kind = Property::get_assign_type(expr);
        if !matches!(property_kind, AssignType::NAMED_SUPER_PROPERTY | AssignType::KEYED_SUPER_PROPERTY) {
            let obj = self.visit_for_register_value(expr.obj());
            self.visit_property_load(obj, expr);
        } else {
            self.visit_property_load(Register::invalid_value(), expr);
        }
    }

    /// Visit the arguments expressions in |args| and store them in |args_regs|,
    /// growing |args_regs| for each argument visited.
    pub unsafe fn visit_arguments(&self, args: Ptr<ZoneList<Ptr<Expression>>>, arg_regs: Ptr<RegisterList>) {
        // Visit arguments.
        self.builder().update_max_arguments(args.length());
        let mut i: i32 = 0;
        while i < args.length() {
            self.visit_and_push_into_register_list(*args.at(i), arg_regs);
            i += 1;
        }
    }

    pub unsafe fn visit_call(&self, mut expr: Ptr<Call>) {
        let callee_expr = expr.expression();
        let call_type = expr.get_call_type();
        if matches!(call_type, CallType::SUPER_CALL) {
            self.visit_call_super(expr);
            return;
        }
        // We compile the call differently depending on the presence of spreads and
        // their positions.
        //
        // If there is only one spread and it is the final argument, there is a
        // special CallWithSpread bytecode.
        //
        // If there is a non-final spread, we rewrite calls like
        //     callee(1, ...x, 2)
        // to
        //     %reflect_apply(callee, receiver, [1, ...x, 2])
        //
        // For direct eval calls with a final spread like eval(...iter), we also use
        // %reflect_apply so we can extract the first argument for eval resolution.
        let spread_position = expr.spread_position();
        let eval_with_final_spread = matches!(spread_position, SpreadPosition::HasFinalSpread)
            && expr.is_possibly_eval()
            && expr.arguments().length() > 0;
        let use_reflect_apply = matches!(spread_position, SpreadPosition::HasNonFinalSpread) || eval_with_final_spread;
        // Grow the args list as we visit receiver / arguments to avoid allocating all
        // the registers up-front. Otherwise these registers are unavailable during
        // receiver / argument visiting and we can end up with memory leaks due to
        // registers keeping objects alive.
        let mut args = self.register_allocator().new_growable_register_list();
        // The callee is the first register in args for ease of calling %reflect_apply
        // if we have a non-final spread. For all other cases it is popped from args
        // before emitting the call below.
        let callee = self.register_allocator().grow_register_list(args.p());
        let mut implicit_undefined_receiver = false;
        // TODO(petermarshall): We have a lot of call bytecodes that are very similar,
        // see if we can reduce the number by adding a separate argument which
        // specifies the call type (e.g., property, spread, tailcall, etc.).

        // Prepare the callee and the receiver to the function call. This depends on
        // the semantics of the underlying call type.
        match call_type {
            CallType::NAMED_PROPERTY_CALL | CallType::KEYED_PROPERTY_CALL | CallType::PRIVATE_CALL => {
                let property = callee_expr.as_property();
                self.visit_and_push_into_register_list(property.obj(), args.p());
                self.visit_property_load_for_register(args.last_register(), property, callee);
            }
            CallType::GLOBAL_CALL => {
                // Receiver is undefined for global calls.
                if matches!(spread_position, SpreadPosition::NoSpread) {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    self.build_push_undefined_into_register_list(args.p());
                }
                // Load callee as a global variable.
                let proxy = callee_expr.as_variable_proxy_mut();
                self.build_variable_load_for_accumulator_value(
                    proxy.var(),
                    proxy.hole_check_mode(),
                    TypeofMode::NotInside,
                );
                self.builder().store_accumulator_in_register(callee);
            }
            CallType::WITH_CALL => {
                let receiver = self.register_allocator().grow_register_list(args.p());
                rt::dcheck!(AstNode::as_variable_proxy_mut(&*callee_expr).var().is_lookup_slot());
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                let name = self.register_allocator().new_register();
                // Call %LoadLookupSlotForCall to get the callee and receiver.
                let result_pair = self.register_allocator().new_register_list(2);
                let variable = callee_expr.as_variable_proxy_mut().var();
                self.builder()
                    .load_literal_ast_raw_string(variable.raw_name())
                    .store_accumulator_in_register(name)
                    .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, name, result_pair)
                    .move_register(result_pair.index(0), callee)
                    .move_register(result_pair.index(1), receiver);
            }
            CallType::OTHER_CALL => {
                // Receiver is undefined for other calls.
                if matches!(spread_position, SpreadPosition::NoSpread) {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    self.build_push_undefined_into_register_list(args.p());
                }
                self.visit_for_register_value_with_destination(callee_expr, callee);
            }
            CallType::NAMED_SUPER_PROPERTY_CALL => {
                let receiver = self.register_allocator().grow_register_list(args.p());
                let property = callee_expr.as_property();
                self.visit_named_super_property_load(property, receiver);
                self.builder().store_accumulator_in_register(callee);
            }
            CallType::KEYED_SUPER_PROPERTY_CALL => {
                let receiver = self.register_allocator().grow_register_list(args.p());
                let property = callee_expr.as_property();
                self.visit_keyed_super_property_load(property, receiver);
                self.builder().store_accumulator_in_register(callee);
            }
            CallType::NAMED_OPTIONAL_CHAIN_PROPERTY_CALL
            | CallType::KEYED_OPTIONAL_CHAIN_PROPERTY_CALL
            | CallType::PRIVATE_OPTIONAL_CHAIN_CALL => {
                let chain = callee_expr.as_optional_chain();
                let property = chain.expression().as_property();
                self.build_optional_chain_with_else_func(
                    {
                        let args = args.p();
                        move || {
                            self.visit_and_push_into_register_list(property.obj(), args);
                            self.visit_property_load(args.last_register(), property);
                        }
                    },
                    {
                        let args = args.p();
                        move || {
                            self.builder().load_undefined().store_accumulator_in_register(args.last_register());
                        }
                    },
                );
                self.builder().store_accumulator_in_register(callee);
            }
            CallType::SUPER_CALL => {
                unreachable!();
            }
        }
        if expr.is_optional_chain_link() {
            rt::dcheck!(!self.optional_chaining_null_labels.is_null());
            let right_range =
                self.allocate_block_coverage_slot_if_enabled(expr.base.base.base.p(), SourceRangeKind::Right);
            self.builder()
                .load_accumulator_with_register(callee)
                .jump_if_undefined_or_null(self.optional_chaining_null_labels.make());
            self.build_increment_block_coverage_counter_if_enabled(right_range);
        }
        let mut receiver_arg_count: i32 = -1;
        if use_reflect_apply {
            // If we're building %reflect_apply, build the array literal and put it in
            // the 3rd argument.
            rt::dcheck!(!implicit_undefined_receiver);
            rt::dcheck!(args.register_count() == 2);
            self.build_create_array_literal(expr.arguments(), Ptr::null());
            self.builder().store_accumulator_in_register(self.register_allocator().grow_register_list(args.p()));
        } else {
            // If we're not building %reflect_apply and don't need to build an array
            // literal, pop the callee and evaluate all arguments to the function call
            // and store in sequential args registers.
            args = args.pop_left();
            self.visit_arguments(expr.arguments(), args.p());
            receiver_arg_count = if implicit_undefined_receiver { 0 } else { 1 };
            check_eq!(
                receiver_arg_count.wrapping_add(expr.arguments().length()),
                args.register_count(),
                c"receiver_arg_count + expr->arguments()->length() == args.register_count()"
            );
        }
        // Resolve callee for a potential direct eval call. This block will mutate the
        // callee value.
        if expr.is_possibly_eval() && expr.arguments().length() > 0 {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let runtime_call_args = self.register_allocator().new_register_list(6);
            // Set up arguments for ResolvePossiblyDirectEval by copying callee, source
            // strings and function closure, and loading language and
            // position.

            // Move the first arg.
            if use_reflect_apply {
                let feedback_slot_index = self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot());
                let args_array = args.index(2);
                self.builder()
                    .load_literal(Smi::from_int(0))
                    .load_keyed_property(args_array, feedback_slot_index)
                    .store_accumulator_in_register(runtime_call_args.index(1));
            } else {
                rt::dcheck!(receiver_arg_count >= 0);
                self.builder().move_register(args.index(receiver_arg_count as usize), runtime_call_args.index(1));
            }
            let mut scope_with_context = self.current_scope();
            let mut private_name_lookup_skips_outer_class = false;
            if !scope_with_context.needs_context() {
                private_name_lookup_skips_outer_class = scope_with_context.private_name_lookup_skips_outer_class();
                scope_with_context = scope_with_context.get_outer_scope_with_context();
            } else if scope_with_context.is_class_scope() {
                private_name_lookup_skips_outer_class = scope_with_context.as_class_scope_mut().is_parsing_heritage();
            }
            if !scope_with_context.is_null()
                && scope_with_context.is_outer_scope_up_to_closure_scope_of(self.current_scope())
            {
                self.eval_calls
                    .emplace_back_3::<Ptr<Ptr<Call>>, Ptr<Ptr<Scope>>, _, _>(expr.p(), scope_with_context.p());
            }
            let eval_flags = ResolveEvalFlags::encode(self.language_mode(), private_name_lookup_skips_outer_class);
            self.builder()
                .move_register(callee, runtime_call_args.index(0))
                .move_register(Register::function_closure(), runtime_call_args.index(2))
                .load_literal(Smi::from_int(eval_flags))
                .store_accumulator_in_register(runtime_call_args.index(3))
                .load_literal(Smi::from_int(expr.eval_scope_info_index() as i32))
                .store_accumulator_in_register(runtime_call_args.index(4))
                .load_literal(Smi::from_int(expr.position()))
                .store_accumulator_in_register(runtime_call_args.index(5));
            // Call ResolvePossiblyDirectEval and modify the callee.
            self.builder()
                .call_runtime_with_args(FunctionId::ResolvePossiblyDirectEval, runtime_call_args)
                .store_accumulator_in_register(callee);
        }
        self.builder().set_expression_position(expr.base.base.p());
        if use_reflect_apply {
            self.builder().call_js_runtime(ContextField::REFLECT_APPLY_INDEX as i32, args);
        } else if matches!(spread_position, SpreadPosition::HasFinalSpread) {
            rt::dcheck!(!implicit_undefined_receiver);
            self.builder().call_with_spread(callee, args, self.feedback_index(self.feedback_spec().add_call_ic_slot()));
        } else if matches!(call_type, CallType::NAMED_PROPERTY_CALL | CallType::KEYED_PROPERTY_CALL) {
            rt::dcheck!(!implicit_undefined_receiver);
            self.builder().call_property(callee, args, self.feedback_index(self.feedback_spec().add_call_ic_slot()));
        } else if implicit_undefined_receiver {
            self.builder().call_undefined_receiver(
                callee,
                args,
                self.feedback_index(self.feedback_spec().add_call_ic_slot()),
            );
        } else {
            self.builder().call_any_receiver(
                callee,
                args,
                self.feedback_index(self.feedback_spec().add_call_ic_slot()),
            );
        }
    }

    pub unsafe fn visit_call_super(&self, expr: Ptr<Call>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let super_ = expr.expression().as_super_call_reference();
        let args = expr.arguments();
        // We compile the super call differently depending on the presence of spreads
        // and their positions.
        //
        // If there is only one spread and it is the final argument, there is a
        // special ConstructWithSpread bytecode.
        //
        // It there is a non-final spread, we rewrite something like
        //    super(1, ...x, 2)
        // to
        //    %reflect_construct(constructor, [1, ...x, 2], new_target)
        //
        // That is, we implement (non-last-arg) spreads in super calls via our
        // mechanism for spreads in array literals.
        let spread_position = expr.spread_position();
        // Prepare the constructor to the super call.
        let this_function = self.visit_for_register_value(super_.this_function_var().cast());
        // This register will initially hold the constructor, then afterward it will
        // hold the instance -- the lifetimes of the two don't need to overlap, and
        // this way find_non_default_constructor_or_construct can choose to write either
        // the instance or the constructor into the same register.
        let constructor_then_instance = self.register_allocator().new_register();
        let mut super_ctor_call_done = BytecodeLabel::new();
        if matches!(spread_position, SpreadPosition::HasNonFinalSpread) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut construct_args = RegisterList::with_register(constructor_then_instance);
            let constructor = constructor_then_instance.p();
            // Generate the array containing all arguments.
            self.build_create_array_literal(args, Ptr::null());
            let args_array = self.register_allocator().grow_register_list(construct_args.p());
            self.builder().store_accumulator_in_register(args_array);
            let new_target = self.register_allocator().grow_register_list(construct_args.p());
            self.visit_for_register_value_with_destination(super_.new_target_var().cast(), new_target);
            self.build_get_and_check_super_constructor(
                this_function,
                new_target,
                *constructor,
                super_ctor_call_done.p(),
            );
            // Now pass that array to %reflect_construct.
            self.builder().call_js_runtime(ContextField::REFLECT_CONSTRUCT_INDEX as i32, construct_args);
        } else {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let mut args_regs = self.register_allocator().new_growable_register_list();
            self.visit_arguments(args, args_regs.p());
            // The new target is loaded into the new_target register from the
            // {new.target} variable.
            let new_target = self.register_allocator().new_register();
            self.visit_for_register_value_with_destination(super_.new_target_var().cast(), new_target);
            let constructor = constructor_then_instance.p();
            self.build_get_and_check_super_constructor(
                this_function,
                new_target,
                *constructor,
                super_ctor_call_done.p(),
            );
            self.builder().load_accumulator_with_register(new_target);
            self.builder().set_expression_position(expr.base.base.p());
            let feedback_slot_index = self.feedback_index(self.feedback_spec().add_call_ic_slot());
            if matches!(spread_position, SpreadPosition::HasFinalSpread) {
                self.builder().construct_with_spread(*constructor, args_regs, feedback_slot_index);
            } else {
                rt::dcheck!(matches!(spread_position, SpreadPosition::NoSpread));
                // Call construct.
                // TODO(turbofan): For now we do gather feedback on super constructor
                // calls, utilizing the existing machinery to inline the actual call
                // target and the JSCreate for the implicit receiver allocation. This
                // is not an ideal solution for super constructor calls, but it gets
                // the job done for now. In the long run we might want to revisit this
                // and come up with a better way.
                self.builder().construct(*constructor, args_regs, feedback_slot_index);
            }
        }
        // From here onwards, constructor_then_instance will hold the instance.
        let instance = constructor_then_instance.p();
        self.builder().store_accumulator_in_register(*instance);
        self.builder().bind(super_ctor_call_done.p());
        self.build_instance_initialization_after_super_call(this_function, *instance);
        self.builder().load_accumulator_with_register(*instance);
    }

    pub unsafe fn build_instance_initialization_after_super_call(&self, this_function: Register, instance: Register) {
        // Explicit calls to the super constructor using super() perform an
        // implicit binding assignment to the 'this' variable.
        //
        // Default constructors don't need have to do the assignment because
        // 'this' isn't accessed in default constructors.
        if !is_default_constructor(self.info().literal().kind()) {
            let var = self.closure_scope().get_receiver_scope().receiver();
            self.builder().load_accumulator_with_register(instance);
            self.build_variable_assignment(var, TokenValue::Init, HoleCheckMode::Required, LookupHoistingMode::Normal);
        }
        // The constructor scope always needs ScopeInfo, so we are certain that
        // the first constructor scope found in the outer scope chain is the
        // scope that we are looking for for this super() call.
        // Note that this doesn't necessarily mean that the constructor needs
        // a context, if it doesn't this would get handled specially in
        // build_private_brand_initialization().
        let constructor_scope = self.info().scope().get_constructor_scope();
        // We can rely on the class_scope_has_private_brand bit to tell if the
        // constructor needs private brand initialization, and if that's
        // the case we are certain that its outer class scope requires a context to
        // keep the brand variable, so we can just get the brand variable
        // from the outer scope.
        if constructor_scope.class_scope_has_private_brand() {
            rt::dcheck!(Scope::outer_scope(&*constructor_scope).is_class_scope());
            let class_scope = constructor_scope.outer_scope().as_class_scope_mut();
            rt::dcheck!(!class_scope.brand().is_null());
            let brand = class_scope.brand();
            self.build_private_brand_initialization(instance, brand);
        }
        // The derived constructor has the correct bit set always, so we
        // don't emit code to load and call the initializer if not
        // required.
        //
        // For the arrow function or eval case, we always emit code to load
        // and call the initializer.
        //
        // TODO(gsathya): In the future, we could tag nested arrow functions
        // or eval with the correct bit so that we do the load conditionally
        // if required.
        if self.info().literal().requires_instance_members_initializer()
            || !is_derived_constructor(self.info().literal().kind())
        {
            self.build_instance_member_initialization(this_function, instance);
        }
    }

    pub unsafe fn build_get_and_check_super_constructor(
        &self,
        this_function: Register,
        new_target: Register,
        constructor: Register,
        super_ctor_call_done: Ptr<BytecodeLabel>,
    ) {
        let omit_super_ctor =
            V8_FLAGS.omit_default_ctors.to_value() && is_derived_constructor(self.info().literal().kind());
        if omit_super_ctor {
            self.build_super_call_optimization(this_function, new_target, constructor, super_ctor_call_done);
        } else {
            self.builder().load_accumulator_with_register(this_function).get_super_constructor(constructor);
        }
        // Check if the constructor is in fact a constructor.
        self.builder().throw_if_not_super_constructor(constructor);
    }

    pub unsafe fn build_super_call_optimization(
        &self,
        this_function: Register,
        new_target: Register,
        constructor_then_instance: Register,
        super_ctor_call_done: Ptr<BytecodeLabel>,
    ) {
        // DCHECK(v8_flags.omit_default_ctors);
        let output = self.register_allocator().new_register_list(2);
        self.builder().find_non_default_constructor_or_construct(this_function, new_target, output);
        self.builder().move_register(output.index(1), constructor_then_instance);
        self.builder()
            .load_accumulator_with_register(output.index(0))
            .jump_if_true(ToBooleanMode::AlreadyBoolean, super_ctor_call_done);
    }

    pub unsafe fn visit_call_new(&self, expr: Ptr<CallNew>) {
        let mut args = self.register_allocator().new_growable_register_list();
        // Load the constructor. It's in the first register in args for ease of
        // calling %reflect_construct if we have a non-final spread. For all other
        // cases it is popped before emitting the construct below.
        self.visit_and_push_into_register_list(expr.expression(), args.p());
        // We compile the new differently depending on the presence of spreads and
        // their positions.
        //
        // If there is only one spread and it is the final argument, there is a
        // special ConstructWithSpread bytecode.
        //
        // If there is a non-final spread, we rewrite calls like
        //     new ctor(1, ...x, 2)
        // to
        //     %reflect_construct(ctor, [1, ...x, 2])
        let spread_position = expr.spread_position();
        if matches!(spread_position, SpreadPosition::HasNonFinalSpread) {
            self.build_create_array_literal(expr.arguments(), Ptr::null());
            self.builder().set_expression_position(expr.base.base.p());
            self.builder()
                .store_accumulator_in_register(self.register_allocator().grow_register_list(args.p()))
                .call_js_runtime(ContextField::REFLECT_CONSTRUCT_INDEX as i32, args);
            return;
        }
        let constructor = args.first_register();
        args = args.pop_left();
        self.visit_arguments(expr.arguments(), args.p());
        // The accumulator holds new target which is the same as the
        // constructor for CallNew.
        self.builder().set_expression_position(expr.base.base.p());
        self.builder().load_accumulator_with_register(constructor);
        let feedback_slot_index = self.feedback_index(self.feedback_spec().add_call_ic_slot());
        if matches!(spread_position, SpreadPosition::HasFinalSpread) {
            self.builder().construct_with_spread(constructor, args, feedback_slot_index);
        } else {
            rt::dcheck!(matches!(spread_position, SpreadPosition::NoSpread));
            self.builder().construct(constructor, args, feedback_slot_index);
        }
    }

    pub unsafe fn visit_super_call_forward_args(&self, expr: Ptr<SuperCallForwardArgs>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let super_ = expr.expression();
        let this_function = self.visit_for_register_value(super_.this_function_var().cast());
        let new_target = self.visit_for_register_value(super_.new_target_var().cast());
        // This register initially holds the constructor, then the instance.
        let constructor_then_instance = self.register_allocator().new_register();
        let mut super_ctor_call_done = BytecodeLabel::new();
        let constructor = constructor_then_instance.p();
        self.build_get_and_check_super_constructor(this_function, new_target, *constructor, super_ctor_call_done.p());
        self.builder().load_accumulator_with_register(new_target);
        self.builder().set_expression_position(expr.cast());
        let feedback_slot_index = self.feedback_index(self.feedback_spec().add_call_ic_slot());
        self.builder().construct_forward_all_args(*constructor, feedback_slot_index);
        // From here onwards, constructor_then_instance holds the instance.
        let instance = constructor_then_instance.p();
        self.builder().store_accumulator_in_register(*instance);
        self.builder().bind(super_ctor_call_done.p());
        self.build_instance_initialization_after_super_call(this_function, *instance);
        self.builder().load_accumulator_with_register(*instance);
    }

    pub unsafe fn visit_call_runtime(&self, expr: Ptr<CallRuntime>) {
        // Evaluate all arguments to the runtime call.
        let mut args = self.register_allocator().new_growable_register_list();
        self.visit_arguments(expr.arguments(), args.p());
        let function_id = expr.function().function_id;
        self.builder().call_runtime_with_args(function_id, args);
    }

    /// Dispatched from visit_unary_operation.
    pub unsafe fn visit_void(&self, expr: Ptr<UnaryOperation>) {
        self.visit_for_effect(expr.expression());
        self.builder().load_undefined();
    }

    /// Visits a typeof expression for the value on which to perform the typeof.
    pub unsafe fn visit_for_type_of_value(&self, expr: Ptr<Expression>) {
        if expr.is_variable_proxy() {
            // Typeof does not throw a reference error on global variables, hence we
            // perform a non-contextual load in case the operand is a variable proxy.
            let proxy = expr.as_variable_proxy_mut();
            self.build_variable_load_for_accumulator_value(proxy.var(), proxy.hole_check_mode(), TypeofMode::Inside);
        } else {
            self.visit_for_accumulator_value(expr);
        }
    }

    pub unsafe fn visit_type_of(&self, expr: Ptr<UnaryOperation>) {
        self.visit_for_type_of_value(expr.expression());
        self.builder().type_of(self.feedback_index(self.feedback_spec().add_type_of_slot()));
        self.execution_result().set_result_is_internalized_string();
    }

    pub unsafe fn visit_not(&self, expr: Ptr<UnaryOperation>) {
        if self.execution_result().is_effect() {
            self.visit_for_effect(expr.expression());
        } else if self.execution_result().is_test() {
            // No actual logical negation happening, we just swap the control flow, by
            // swapping the target labels and the fallthrough branch, and visit in the
            // same test result context.
            let test_result = self.execution_result().as_test();
            test_result.invert_control_flow();
            self.visit_in_same_test_execution_scope(expr.expression());
        } else {
            let unary_op = expr.expression().as_unary_operation();
            if !unary_op.is_null() && matches!(unary_op.op(), TokenValue::Not) {
                // Shortcut repeated nots, to capture the `!!foo` pattern for converting
                // expressions to booleans.
                let type_hint = self.visit_for_accumulator_value(unary_op.expression());
                self.builder().to_boolean(Self::to_boolean_mode_from_type_hint(type_hint));
            } else {
                let type_hint = self.visit_for_accumulator_value(expr.expression());
                self.builder().logical_not(Self::to_boolean_mode_from_type_hint(type_hint));
            }
            // Always returns a boolean value.
            self.execution_result().set_result_is_boolean();
        }
    }

    pub unsafe fn visit_unary_operation(&self, expr: Ptr<UnaryOperation>) {
        match expr.op() {
            TokenValue::Not => {
                self.visit_not(expr);
            }
            TokenValue::TypeOf => {
                self.visit_type_of(expr);
            }
            TokenValue::Void => {
                self.visit_void(expr);
            }
            TokenValue::Delete => {
                self.visit_delete(expr);
            }
            TokenValue::Add => {
                self.visit_for_accumulator_value(expr.expression());
                self.builder().set_expression_position(expr.cast());
                self.builder()
                    .unary_operation(expr.op(), self.feedback_index(self.feedback_spec().add_binary_op_ic_slot()));
            }
            TokenValue::Sub | TokenValue::BitNot => {
                self.visit_for_accumulator_value(expr.expression());
                self.builder().set_expression_position(expr.cast());
                self.builder().unary_operation(expr.op(), FEEDBACK_IS_EMBEDDED);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_delete(&self, unary: Ptr<UnaryOperation>) {
        let expr = unary.expression();
        if expr.is_property() {
            // Delete of an object property is allowed both in sloppy
            // and strict modes.
            let property = expr.as_property();
            rt::dcheck!(!property.is_private_reference());
            if property.is_super_access() {
                // Delete of super access is not allowed.
                self.build_this_variable_load();
                self.visit_for_effect(property.key());
                self.builder().call_runtime(FunctionId::ThrowUnsupportedSuperError);
            } else {
                let object = self.visit_for_register_value(property.obj());
                self.visit_for_accumulator_value(property.key());
                self.builder().delete(object, self.language_mode());
            }
        } else if expr.is_optional_chain() {
            let expr_inner = expr.as_optional_chain().expression();
            if expr_inner.is_property() {
                let property = expr_inner.as_property();
                rt::dcheck!(!property.is_private_reference());
                let mut done = BytecodeLabel::new();
                rt::object!(label_scope = OptionalChainNullLabelScope::construct(self.p()));
                self.visit_for_accumulator_value(property.obj());
                if property.is_optional_chain_link() {
                    let right_range =
                        self.allocate_block_coverage_slot_if_enabled(property.base.base.p(), SourceRangeKind::Right);
                    self.builder().jump_if_undefined_or_null(label_scope.labels().make());
                    self.build_increment_block_coverage_counter_if_enabled(right_range);
                }
                let object = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(object);
                if property.is_optional_chain_link() {
                    self.visit_in_hole_check_elision_scope_for_accumulator_value(property.key());
                } else {
                    self.visit_for_accumulator_value(property.key());
                }
                self.builder().delete(object, self.language_mode());
                self.builder().jump(done.p());
                label_scope.labels().bind(self.builder());
                self.builder().load_true();
                self.builder().bind(done.p());
            } else {
                self.visit_for_effect(expr);
                self.builder().load_true();
            }
        } else if expr.is_variable_proxy() && !expr.as_variable_proxy_mut().is_new_target() {
            // Delete of an unqualified identifier is allowed in sloppy mode but is
            // not allowed in strict mode.
            rt::dcheck!(is_sloppy(self.language_mode()));
            let variable = expr.as_variable_proxy_mut().var();
            match variable.location() {
                VariableLocation::PARAMETER
                | VariableLocation::LOCAL
                | VariableLocation::CONTEXT
                | VariableLocation::REPL_GLOBAL => {
                    // Deleting local var/let/const, context variables, and arguments
                    // does not have any effect.
                    self.builder().load_false();
                }
                // TODO(adamk): Falling through to the runtime results in correct
                // behavior, but does unnecessary context-walking (since scope
                // analysis has already proven that the variable doesn't exist in
                // any non-global scope). Consider adding a DeleteGlobal bytecode
                // that knows how to deal with ScriptContexts as well as global
                // object properties.
                VariableLocation::UNALLOCATED | VariableLocation::LOOKUP => {
                    let name_reg = self.register_allocator().new_register();
                    self.builder()
                        .load_literal_ast_raw_string(variable.raw_name())
                        .store_accumulator_in_register(name_reg)
                        .call_runtime_with_arg(FunctionId::DeleteLookupSlot, name_reg);
                }
                VariableLocation::MODULE => {
                    // Modules are always in strict mode and unqualified identifiers are not
                    // allowed in strict mode.
                    unreachable!();
                }
            }
        } else {
            // Delete of an unresolvable reference, new.target, and this returns true.
            self.visit_for_effect(expr);
            self.builder().load_true();
        }
    }

    pub unsafe fn visit_count_operation(&self, expr: Ptr<CountOperation>) {
        rt::dcheck!(expr.expression().is_valid_reference_expression());
        // Left-hand side can only be a property, a global or a variable slot.
        let property = expr.expression().as_property();
        let assign_type = Property::get_assign_type(property);
        let is_postfix = expr.is_postfix() && !self.execution_result().is_effect();
        // Evaluate LHS expression and get old value.
        let mut object = Register::new(Register::INVALID_INDEX);
        let mut key = Register::new(Register::INVALID_INDEX);
        let mut old_value = Register::new(Register::INVALID_INDEX);
        let mut super_property_args = RegisterList::new();
        let mut name = Ptr::<AstRawString>::null();
        match assign_type {
            AssignType::NON_PROPERTY => {
                let proxy = expr.expression().as_variable_proxy_mut();
                self.build_variable_load_for_accumulator_value(
                    proxy.var(),
                    proxy.hole_check_mode(),
                    TypeofMode::NotInside,
                );
            }
            AssignType::NAMED_PROPERTY => {
                object = self.visit_for_register_value(property.obj());
                name = property.key().as_literal_mut().as_raw_property_name();
                self.builder().load_named_property(
                    object,
                    name,
                    self.feedback_index(self.get_cached_load_ic_slot(property.obj(), name)),
                );
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                object = self.visit_for_register_value(property.obj());
                if V8_FLAGS.private_field_bytecodes.to_value() && property.is_private_reference() {
                    let var = property.key().as_variable_proxy_mut().var();
                    let mut depth = self.execution_context().context_chain_depth(var.scope());
                    let context = self.execution_context().previous(depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = context.reg();
                        depth = 0;
                    } else {
                        context_reg = self.execution_context().reg();
                    }
                    self.builder().get_private_field(
                        context_reg,
                        var.index(),
                        depth,
                        object,
                        self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()),
                    );
                    break 'switch;
                }
                // Use visit for accumulator here since we need the key in the accumulator
                // for the load_keyed_property.
                key = self.register_allocator().new_register();
                self.visit_for_accumulator_value(property.key());
                self.builder()
                    .store_accumulator_in_register(key)
                    .load_keyed_property(object, self.feedback_index(self.feedback_spec().add_keyed_load_ic_slot()));
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                super_property_args = self.register_allocator().new_register_list(4);
                let load_super_args = super_property_args.truncate(3);
                self.build_this_variable_load();
                self.builder().store_accumulator_in_register(load_super_args.index(0));
                self.build_variable_load(
                    property.obj().as_super_property_reference().home_object().var(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                self.builder().store_accumulator_in_register(load_super_args.index(1));
                self.builder()
                    .load_literal_ast_raw_string(property.key().as_literal_mut().as_raw_property_name())
                    .store_accumulator_in_register(load_super_args.index(2))
                    .call_runtime_with_args(FunctionId::LoadFromSuper, load_super_args);
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                super_property_args = self.register_allocator().new_register_list(4);
                let load_super_args = super_property_args.truncate(3);
                self.build_this_variable_load();
                self.builder().store_accumulator_in_register(load_super_args.index(0));
                self.build_variable_load(
                    property.obj().as_super_property_reference().home_object().var(),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                self.builder().store_accumulator_in_register(load_super_args.index(1));
                self.visit_for_register_value_with_destination(property.key(), load_super_args.index(2));
                self.builder().call_runtime_with_args(FunctionId::LoadKeyedFromSuper, load_super_args);
            }
            AssignType::PRIVATE_METHOD => {
                object = self.visit_for_register_value(property.obj());
                self.build_private_brand_check(property, object);
                self.build_invalid_property_access(MessageTemplate::InvalidPrivateMethodWrite, property);
                return;
            }
            AssignType::PRIVATE_GETTER_ONLY => {
                object = self.visit_for_register_value(property.obj());
                self.build_private_brand_check(property, object);
                self.build_invalid_property_access(MessageTemplate::InvalidPrivateSetterAccess, property);
                return;
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                object = self.visit_for_register_value(property.obj());
                self.build_private_brand_check(property, object);
                self.build_invalid_property_access(MessageTemplate::InvalidPrivateGetterAccess, property);
                return;
            }
            AssignType::PRIVATE_GETTER_AND_SETTER => {
                object = self.visit_for_register_value(property.obj());
                key = self.visit_for_register_value(property.key());
                self.build_private_brand_check(property, object);
                self.build_private_getter_access(object, key);
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                object = self.visit_for_register_value(property.obj());
                self.build_private_debug_dynamic_get(property, object);
            }
        }
        if is_postfix {
            // Save result for postfix expressions.
            let count_slot = self.feedback_spec().add_binary_op_ic_slot();
            old_value = self.register_allocator().new_register();
            // Convert old value into a number before saving it.
            // TODO(ignition): Think about adding proper PostInc/PostDec bytecodes
            // instead of this ToNumeric + Inc/Dec dance.
            self.builder().to_numeric(self.feedback_index(count_slot)).store_accumulator_in_register(old_value);
        }
        // Perform +1/-1 operation.
        self.builder().unary_operation(expr.op(), FEEDBACK_IS_EMBEDDED);
        // Store the value.
        self.builder().set_expression_position(expr.cast());
        match assign_type {
            AssignType::NON_PROPERTY => {
                let proxy = expr.expression().as_variable_proxy_mut();
                self.build_variable_assignment(
                    proxy.var(),
                    expr.op(),
                    proxy.hole_check_mode(),
                    LookupHoistingMode::Normal,
                );
            }
            AssignType::NAMED_PROPERTY => {
                let slot = self.get_cached_store_ic_slot(property.obj(), name);
                let mut value = Register::new(Register::INVALID_INDEX);
                if !self.execution_result().is_effect() {
                    value = self.register_allocator().new_register();
                    self.builder().store_accumulator_in_register(value);
                }
                self.builder().set_named_property_ast_raw_string(
                    object,
                    name,
                    self.feedback_index(slot),
                    self.language_mode(),
                );
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
            AssignType::KEYED_PROPERTY => {
                let slot = self.feedback_spec().add_keyed_store_ic_slot(self.language_mode());
                let mut value = Register::new(Register::INVALID_INDEX);
                if !self.execution_result().is_effect() {
                    value = self.register_allocator().new_register();
                    self.builder().store_accumulator_in_register(value);
                }
                if V8_FLAGS.private_field_bytecodes.to_value() && property.is_private_reference() {
                    let var = property.key().as_variable_proxy_mut().var();
                    let mut depth = self.execution_context().context_chain_depth(var.scope());
                    let context = self.execution_context().previous(depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = context.reg();
                        depth = 0;
                    } else {
                        context_reg = self.execution_context().reg();
                    }
                    self.builder().set_private_field(
                        context_reg,
                        var.index(),
                        depth,
                        object,
                        self.feedback_index(slot),
                    );
                } else {
                    self.builder().set_keyed_property(object, key, self.feedback_index(slot), self.language_mode());
                }
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                self.builder()
                    .store_accumulator_in_register(super_property_args.index(3))
                    .call_runtime_with_args(FunctionId::StoreToSuper, super_property_args);
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                self.builder()
                    .store_accumulator_in_register(super_property_args.index(3))
                    .call_runtime_with_args(FunctionId::StoreKeyedToSuper, super_property_args);
            }
            AssignType::PRIVATE_SETTER_ONLY | AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_METHOD => {
                unreachable!();
            }
            AssignType::PRIVATE_GETTER_AND_SETTER => {
                let mut value = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(value);
                self.build_private_setter_access(object, key, value);
                if !self.execution_result().is_effect() {
                    self.builder().load_accumulator_with_register(value);
                }
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let mut value = self.register_allocator().new_register();
                self.builder().store_accumulator_in_register(value);
                self.build_private_debug_dynamic_set(property, object, value);
            }
        }
        // Restore old value for postfix expressions.
        if is_postfix {
            self.builder().load_accumulator_with_register(old_value);
        }
    }

    pub unsafe fn visit_binary_operation(&self, binop: Ptr<BinaryOperation>) {
        match binop.op() {
            TokenValue::Comma => {
                self.visit_comma_expression(binop);
            }
            TokenValue::Or => {
                self.visit_logical_or_expression(binop);
            }
            TokenValue::And => {
                self.visit_logical_and_expression(binop);
            }
            TokenValue::Nullish => {
                self.visit_nullish_expression(binop);
            }
            _ => {
                self.visit_arithmetic_expression(binop);
            }
        }
    }

    pub unsafe fn visit_nary_operation(&self, expr: Ptr<NaryOperation>) {
        match expr.op() {
            TokenValue::Comma => {
                self.visit_nary_comma_expression(expr);
            }
            TokenValue::Or => {
                self.visit_nary_logical_or_expression(expr);
            }
            TokenValue::And => {
                self.visit_nary_logical_and_expression(expr);
            }
            TokenValue::Nullish => {
                self.visit_nary_nullish_expression(expr);
            }
            _ => {
                self.visit_nary_arithmetic_expression(expr);
            }
        }
    }

    pub unsafe fn build_literal_compare_nil(&self, op: TokenValue, nil: NilValue) {
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            match test_result.fallthrough() {
                TestFallthrough::Then => {
                    self.builder().jump_if_not_nil(test_result.new_else_label(), op, nil);
                }
                TestFallthrough::Else => {
                    self.builder().jump_if_nil(test_result.new_then_label(), op, nil);
                }
                TestFallthrough::None => {
                    self.builder()
                        .jump_if_nil(test_result.new_then_label(), op, nil)
                        .jump(test_result.new_else_label());
                }
            }
            test_result.set_result_consumed_by_test();
        } else {
            self.builder().compare_nil(op, nil);
        }
    }

    pub unsafe fn build_literal_strict_compare_boolean(&self, literal: Ptr<Literal>) {
        rt::dcheck!(Expression::is_boolean_literal(&*literal));
        let result = self.register_allocator().new_register();
        self.builder().store_accumulator_in_register(result);
        self.builder().load_boolean(literal.as_boolean_literal());
        self.builder().compare_reference(result);
    }

    pub unsafe fn is_local_variable_with_internalized_string_hint(&self, expr: Ptr<Expression>) -> bool {
        let proxy = expr.as_variable_proxy_mut();
        !proxy.is_null()
            && proxy.is_resolved()
            && proxy.var().is_stack_local()
            && self.get_type_hint_for_local_variable(proxy.var()) == Self::INTERNALIZED_STRING
    }
}

pub unsafe fn is_typeof(expr: Ptr<Expression>) -> bool {
    let maybe_unary = expr.as_unary_operation();
    !maybe_unary.is_null() && matches!(maybe_unary.op(), TokenValue::TypeOf)
}

pub unsafe fn is_char_u(str_: Ptr<AstRawString>) -> bool { str_.length() == 1 && str_.first_character() == b'u' as u16 }

pub unsafe fn is_literal_compare_typeof(
    expr: Ptr<CompareOperation>,
    sub_expr: Ptr<Ptr<Expression>>,
    flag: Ptr<LiteralFlag>,
    negate: Ptr<bool>,
    ast_constants: Ptr<AstStringConstants>,
) -> bool {
    // Note: The parser normalizes `typeof x !== 'string'` to
    // `!(typeof x === 'string')` at the AST level, so we only see Eq/EqStrict
    // here, never NotEq/NotEqStrict. The wrapping Not is handled by visit_not,
    // which applies invert_control_flow in test context.
    // See ParseBinaryContinuation in parser-base.h.
    rt::dcheck!(!matches!(expr.op(), TokenValue::NotEq));
    rt::dcheck!(!matches!(expr.op(), TokenValue::NotEqStrict));
    if is_typeof(expr.left()) && expr.right().is_string_literal() {
        let right_lit = expr.right().as_literal_mut();
        if Token::is_equality_op(expr.op()) {
            // typeof(x) === 'string'
            *flag.m() = TestTypeOfFlags::get_flag_for_literal(ast_constants, right_lit);
            *negate.m() = false;
        } else if matches!(expr.op(), TokenValue::GreaterThan) && is_char_u(right_lit.as_raw_string()) {
            // typeof(x) > 'u'
            // Minifier may convert `typeof(x) === 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            // Check the test OnlyUndefinedGreaterThanU in bytecodes-unittest.cc
            *flag.m() = LiteralFlag::Undefined;
            *negate.m() = false;
        } else if matches!(expr.op(), TokenValue::LessThan) && is_char_u(right_lit.as_raw_string()) {
            // typeof(x) < 'u'
            // Minifier may convert `typeof(x) !== 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            *flag.m() = LiteralFlag::Undefined;
            *negate.m() = true;
        } else {
            return false;
        }
        *sub_expr.m() = expr.left().as_unary_operation().expression();
        return true;
    }
    if is_typeof(expr.right()) && expr.left().is_string_literal() {
        let left_lit = expr.left().as_literal_mut();
        if Token::is_equality_op(expr.op()) {
            // 'string' === typeof(x)
            *flag.m() = TestTypeOfFlags::get_flag_for_literal(ast_constants, left_lit);
            *negate.m() = false;
        } else if matches!(expr.op(), TokenValue::LessThan) && is_char_u(left_lit.as_raw_string()) {
            // 'u' < typeof(x)
            *flag.m() = LiteralFlag::Undefined;
            *negate.m() = false;
        } else if matches!(expr.op(), TokenValue::GreaterThan) && is_char_u(left_lit.as_raw_string()) {
            // 'u' > typeof(x)
            *flag.m() = LiteralFlag::Undefined;
            *negate.m() = true;
        } else {
            return false;
        }
        *sub_expr.m() = expr.right().as_unary_operation().expression();
        return true;
    }
    false
}

impl BytecodeGenerator {
    pub unsafe fn visit_compare_operation(&self, expr: Ptr<CompareOperation>) {
        let mut sub_expr = Ptr::<Expression>::null();
        let mut literal = Ptr::<Literal>::null();
        let mut flag = LiteralFlag::Number;
        let mut negate = false;
        if is_literal_compare_typeof(expr, sub_expr.p(), flag.p(), negate.p(), self.ast_string_constants()) {
            // Emit a fast literal comparison for expressions of the form:
            // typeof(x) === 'string'.
            self.visit_for_type_of_value(sub_expr);
            self.builder().set_expression_position(expr.cast());
            if matches!(flag, LiteralFlag::Other) {
                rt::dcheck!(!negate);
                self.builder().load_false();
            } else {
                self.builder().compare_type_of(flag);
                if negate {
                    if self.execution_result().is_test() {
                        self.execution_result().as_test().invert_control_flow();
                    } else {
                        self.builder().logical_not(ToBooleanMode::AlreadyBoolean);
                    }
                }
            }
        } else if expr.is_literal_strict_compare_boolean(sub_expr.p(), literal.p()) {
            rt::dcheck!(matches!(expr.op(), TokenValue::EqStrict));
            self.visit_for_accumulator_value(sub_expr);
            self.builder().set_expression_position(expr.cast());
            self.build_literal_strict_compare_boolean(literal);
        } else if expr.is_literal_compare_undefined(sub_expr.p()) {
            self.visit_for_accumulator_value(sub_expr);
            self.builder().set_expression_position(expr.cast());
            self.build_literal_compare_nil(expr.op(), NilValue::UndefinedValue);
        } else if expr.is_literal_compare_null(sub_expr.p()) {
            self.visit_for_accumulator_value(sub_expr);
            self.builder().set_expression_position(expr.cast());
            self.build_literal_compare_nil(expr.op(), NilValue::NullValue);
        } else if expr.is_literal_compare_equal_variable(sub_expr.p(), literal.p())
            && self.is_local_variable_with_internalized_string_hint(sub_expr)
        {
            self.builder().load_literal_ast_raw_string(literal.as_raw_string());
            self.builder()
                .compare_reference(self.get_register_for_local_variable(sub_expr.as_variable_proxy_mut().var()));
        } else {
            if matches!(expr.op(), TokenValue::In) && expr.left().is_private_name() {
                let var = expr.left().as_variable_proxy_mut().var();
                if is_private_method_or_accessor_variable_mode(var.mode()) {
                    self.build_private_method_in(var, expr.right());
                    return;
                }
                if matches!(var.mode(), VariableMode::Dynamic) {
                    self.build_private_debug_dynamic_in(var, expr.right());
                    return;
                }
                // For private fields, the code below does the right thing.
            }
            let lhs = self.visit_for_register_value(expr.left());
            self.visit_for_accumulator_value(expr.right());
            self.builder().set_expression_position(expr.cast());
            let mut slot = FeedbackSlot::new();
            if matches!(expr.op(), TokenValue::In) {
                slot = self.feedback_spec().add_keyed_has_ic_slot();
            } else if matches!(expr.op(), TokenValue::InstanceOf) {
                slot = self.feedback_spec().add_instance_of_slot();
            }
            // feedback is embedded for other compare operations

            self.builder().compare_operation(
                expr.op(),
                lhs,
                if slot.is_invalid() { FEEDBACK_IS_EMBEDDED } else { self.feedback_index(slot) },
            );
        }
        // Always returns a boolean value.
        self.execution_result().set_result_is_boolean();
    }

    /// Dispatched from visit_binary_operation.
    pub unsafe fn visit_arithmetic_expression(&self, expr: Ptr<BinaryOperation>) {
        let mut slot = FeedbackSlot::new();
        // We special-case string concatenation when the result is used as a property
        // key. In this case, we know it will eventually be internalized and it's
        // better to do so early.
        //
        // For now, we handle only the specialized situation in which one side is a
        // string constant.
        // TODO(jgruber): Generalize. ConsString literals, property-key but no
        // string-literal, string-literal but no property-key.
        let maybe_emit_specialized_string_add = matches!(expr.op(), TokenValue::Add)
            && self.execution_result().is_value_as_property_key()
            && V8_FLAGS.cache_property_key_string_adds.to_value();
        let mut emit_add_string_constant_internalize = false;
        let mut as_variant = AddStringConstantAndInternalizeVariant::LhsIsStringConstant;
        if maybe_emit_specialized_string_add {
            // Is lhs a string constant?
            emit_add_string_constant_internalize =
                expr.left().is_literal() && expr.left().as_literal_mut().is_raw_string();
            if !emit_add_string_constant_internalize {
                // Is rhs a string constant?
                emit_add_string_constant_internalize =
                    expr.right().is_literal() && expr.right().as_literal_mut().is_raw_string();
                if emit_add_string_constant_internalize {
                    as_variant = AddStringConstantAndInternalizeVariant::RhsIsStringConstant;
                }
            }
        }
        let mut subexpr = Ptr::<Expression>::null();
        let mut literal = TaggedSmi::new();
        if expr.is_smi_literal_operation(subexpr.p(), literal.p()) {
            let type_hint = self.visit_for_accumulator_value(subexpr);
            self.builder().set_expression_position(expr.cast());
            self.builder().binary_operation_smi_literal(expr.op(), literal, FEEDBACK_IS_EMBEDDED);
            if matches!(expr.op(), TokenValue::Add) && Self::is_string_type_hint(type_hint) {
                self.execution_result().set_result_is_string();
            }
        } else {
            let lhs_type = self.visit_for_accumulator_value(expr.left());
            let lhs = self.register_allocator().new_register();
            self.builder().store_accumulator_in_register(lhs);
            let rhs_type = self.visit_for_accumulator_value(expr.right());
            if matches!(expr.op(), TokenValue::Add)
                && (Self::is_string_type_hint(lhs_type) || Self::is_string_type_hint(rhs_type))
            {
                self.execution_result().set_result_is_string();
            }
            if emit_add_string_constant_internalize {
                slot = self.feedback_spec().add_string_add_and_internalize_ic_slot();
                // Subtle: Stack overflows can cause the AST to be visited only
                // partially. Visitation is eventually aborted and the resulting
                // bytecode discarded.
                // DCHECK_IMPLIES(!has_stack_overflow(), is_string_type_hint(as_variant == ASVariant::LhsIsStringConstant ?
                //     lhs_type : rhs_type));
                self.builder().set_expression_position(expr.cast());
                self.builder().add_string_constant_internalize(expr.op(), lhs, self.feedback_index(slot), as_variant);
            } else {
                self.builder().set_expression_position(expr.cast());
                self.builder().binary_operation(expr.op(), lhs, FEEDBACK_IS_EMBEDDED);
            }
        }
    }

    /// Dispatched from visit_nary_operation.
    pub unsafe fn visit_nary_arithmetic_expression(&self, expr: Ptr<NaryOperation>) {
        // TODO(leszeks): Add support for lhs smi in commutative ops.
        let mut type_hint = self.visit_for_accumulator_value(expr.first());
        let mut i: usize = 0;
        while i < expr.subsequent_length() {
            {
                let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
                if expr.subsequent(i).is_smi_literal() {
                    self.builder().set_expression_position_i32(expr.subsequent_op_position(i));
                    self.builder().binary_operation_smi_literal(
                        expr.op(),
                        expr.subsequent(i).as_literal_mut().as_smi_literal(),
                        FEEDBACK_IS_EMBEDDED,
                    );
                } else {
                    let lhs = self.register_allocator().new_register();
                    self.builder().store_accumulator_in_register(lhs);
                    let rhs_hint = self.visit_for_accumulator_value(expr.subsequent(i));
                    if Self::is_string_type_hint(rhs_hint) {
                        type_hint = Self::STRING;
                    }
                    self.builder().set_expression_position_i32(expr.subsequent_op_position(i));
                    self.builder().binary_operation(expr.op(), lhs, FEEDBACK_IS_EMBEDDED);
                }
            }
            i += 1;
        }
        if Self::is_string_type_hint(type_hint) && matches!(expr.op(), TokenValue::Add) {
            // If any operand of an ADD is a String, a String is produced.
            self.execution_result().set_result_is_string();
        }
    }

    /// Note: the actual spreading is performed by the surrounding expression's
    /// visitor.
    pub unsafe fn visit_spread(&self, expr: Ptr<Spread>) { self.visit(expr.expression().cast()); }

    pub unsafe fn visit_empty_parentheses(&self, expr: Ptr<EmptyParentheses>) { unreachable!() }

    pub unsafe fn visit_import_call_expression(&self, expr: Ptr<ImportCallExpression>) {
        let register_count: i32 = if !expr.import_options().is_null() { 4 } else { 3 };
        // args is a list of [ function_closure, specifier, phase, import_options ].
        let args = self.register_allocator().new_register_list(register_count);
        self.builder().move_register(Register::function_closure(), args.index(0));
        self.visit_for_register_value_with_destination(expr.specifier(), args.index(1));
        self.builder().load_literal(Smi::from_int(expr.phase() as i32)).store_accumulator_in_register(args.index(2));
        if !expr.import_options().is_null() {
            self.visit_for_register_value_with_destination(expr.import_options(), args.index(3));
        }
        self.builder().call_runtime_with_args(FunctionId::DynamicImportCall, args);
    }

    pub unsafe fn build_get_iterator(&self, hint: IteratorType) {
        if matches!(hint, IteratorType::Async) {
            let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let obj = self.register_allocator().new_register();
            let method = self.register_allocator().new_register();
            // Set method to get_method(obj, @@asyncIterator)
            self.builder()
                .store_accumulator_in_register(obj)
                .load_async_iterator_property(obj, self.feedback_index(self.feedback_spec().add_load_ic_slot()));
            let mut async_iterator_undefined = BytecodeLabel::new();
            let mut done = BytecodeLabel::new();
            self.builder().jump_if_undefined_or_null(async_iterator_undefined.p());
            // Let iterator be Call(method, obj)
            self.builder().store_accumulator_in_register(method).call_property(
                method,
                RegisterList::with_register(obj),
                self.feedback_index(self.feedback_spec().add_call_ic_slot()),
            );
            // If Type(iterator) is not Object, throw a type_error exception.
            self.builder().jump_if_js_receiver(done.p());
            self.builder().call_runtime(FunctionId::ThrowSymbolAsyncIteratorInvalid);
            self.builder().bind(async_iterator_undefined.p());
            // If method is undefined,
            //     Let syncMethod be get_method(obj, @@iterator)
            self.builder()
                .load_iterator_property(obj, self.feedback_index(self.feedback_spec().add_load_ic_slot()))
                .store_accumulator_in_register(method);
            //     Let syncIterator be Call(syncMethod, obj)
            self.builder().call_property(
                method,
                RegisterList::with_register(obj),
                self.feedback_index(self.feedback_spec().add_call_ic_slot()),
            );
            // Return CreateAsyncFromSyncIterator(syncIterator)
            // alias `method` register as it's no longer used
            let sync_iter = method;
            self.builder()
                .store_accumulator_in_register(sync_iter)
                .call_runtime_with_arg(FunctionId::InlineCreateAsyncFromSyncIterator, sync_iter);
            self.builder().bind(done.p());
        } else {
            let _scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let obj = self.register_allocator().new_register();
            let load_feedback_index = self.feedback_index(self.feedback_spec().add_load_ic_slot());
            let call_feedback_index = self.feedback_index(self.feedback_spec().add_call_ic_slot());
            // Let method be get_method(obj, @@iterator) and
            // iterator be Call(method, obj). If iterator is
            // not JSReceiver, then throw type_error.
            self.builder().store_accumulator_in_register(obj).get_iterator(
                obj,
                load_feedback_index,
                call_feedback_index,
            );
        }
    }

    /// Create an IteratorRecord with pre-allocated registers holding the next
    /// method and iterator object.
    /// Returns an IteratorRecord which is valid for the lifetime of the current
    /// register_allocation_scope.
    pub unsafe fn build_get_iterator_record_register(
        &self,
        next: Register,
        object: Register,
        hint: IteratorType,
    ) -> BytecodeGeneratorIteratorRecord {
        rt::dcheck!(next.is_valid() && object.is_valid());
        self.build_get_iterator(hint);
        self.builder()
            .store_accumulator_in_register(object)
            .load_named_property(
                object,
                self.ast_string_constants().next_string(),
                self.feedback_index(self.feedback_spec().add_load_ic_slot()),
            )
            .store_accumulator_in_register(next);
        BytecodeGeneratorIteratorRecord::new(object, next, hint)
    }

    /// Create an IteratorRecord allocating new registers to hold the next method
    /// and iterator object.
    pub unsafe fn build_get_iterator_record(&self, hint: IteratorType) -> BytecodeGeneratorIteratorRecord {
        let next = self.register_allocator().new_register();
        let object = self.register_allocator().new_register();
        self.build_get_iterator_record_register(next, object, hint)
    }

    pub unsafe fn build_iterator_next(&self, iterator: Ptr<BytecodeGeneratorIteratorRecord>, next_result: Register) {
        rt::dcheck!(next_result.is_valid());
        self.builder().call_property(
            iterator.next(),
            RegisterList::with_register(iterator.object()),
            self.feedback_index(self.feedback_spec().add_call_ic_slot()),
        );
        // TODO(408061015): Optimize AsyncArrayIterators by splitting the optimized
        // bytecode to get the next result, await the result, and then get value and
        // done.
        if matches!(iterator.type_(), IteratorType::Async) {
            self.build_await(NO_SOURCE_POSITION);
        }
        let mut is_object = BytecodeLabel::new();
        self.builder()
            .store_accumulator_in_register(next_result)
            .jump_if_js_receiver(is_object.p())
            .call_runtime_with_arg(FunctionId::ThrowIteratorResultNotAnObject, next_result)
            .bind(is_object.p());
    }

    pub unsafe fn build_call_iterator_method(
        &self,
        iterator: Register,
        method_name: Ptr<AstRawString>,
        receiver_and_args: RegisterList,
        if_called: Ptr<BytecodeLabel>,
        if_notcalled: Ptr<BytecodeLabels>,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let method = self.register_allocator().new_register();
        let slot = self.feedback_spec().add_load_ic_slot();
        self.builder()
            .load_named_property(iterator, method_name, self.feedback_index(slot))
            .jump_if_undefined_or_null(if_notcalled.make())
            .store_accumulator_in_register(method)
            .call_property(method, receiver_and_args, self.feedback_index(self.feedback_spec().add_call_ic_slot()))
            .jump(if_called);
    }

    pub unsafe fn build_iterator_close(&self, iterator: Ptr<BytecodeGeneratorIteratorRecord>, expr: Ptr<Expression>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        rt::object!(done = BytecodeLabels::construct(self.zone()));
        let mut if_called = BytecodeLabel::new();
        let args = RegisterList::with_register(iterator.object());
        self.build_call_iterator_method(
            iterator.object(),
            self.ast_string_constants().return_string(),
            args,
            if_called.p(),
            done,
        );
        self.builder().bind(if_called.p());
        if matches!(iterator.type_(), IteratorType::Async) {
            rt::dcheck!(!expr.is_null());
            self.build_await(expr.position());
        }
        self.builder().jump_if_js_receiver(done.make());
        {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            let return_result = self.register_allocator().new_register();
            self.builder()
                .store_accumulator_in_register(return_result)
                .call_runtime_with_arg(FunctionId::ThrowIteratorResultNotAnObject, return_result);
        }
        done.bind(self.builder());
    }

    pub unsafe fn visit_get_template_object(&self, expr: Ptr<GetTemplateObject>) {
        self.builder().set_expression_position(expr.cast());
        let entry = self.builder().allocate_deferred_constant_pool_entry();
        self.template_objects.push_back(Ptr::to(&mut make_pair::<
            Ptr<Ptr<GetTemplateObject>>,
            Ptr<usize>,
            _,
            _,
            Ptr<GetTemplateObject>,
            usize,
        >(expr, entry)));
        let literal_slot = self.feedback_spec().add_literal_slot();
        self.builder().get_template_object(entry, self.feedback_index(literal_slot));
    }

    pub unsafe fn visit_template_literal(&self, expr: Ptr<TemplateLiteral>) {
        let parts = expr.string_parts();
        let substitutions = expr.substitutions();
        // Template strings with no substitutions are turned into StringLiterals.
        // DCHECK_GT(substitutions.length(), 0);
        // DCHECK_EQ(parts.length(), substitutions.length() + 1);
        // Generate string concatenation.
        let last_part = self.register_allocator().new_register();
        let mut last_part_valid = false;
        self.builder().set_expression_position(expr.cast());
        let mut i: i32 = 0;
        while i < substitutions.length() {
            if i != 0 {
                self.builder().store_accumulator_in_register(last_part);
                last_part_valid = true;
            }
            if !(*parts.index(i)).is_empty() {
                self.builder().load_literal_ast_raw_string(*parts.index(i));
                if last_part_valid {
                    self.builder().binary_operation(TokenValue::Add, last_part, FEEDBACK_IS_EMBEDDED);
                }
                self.builder().store_accumulator_in_register(last_part);
                last_part_valid = true;
            }
            let type_hint = self.visit_for_accumulator_value(*substitutions.index(i));
            if !Self::is_string_type_hint(type_hint) {
                self.builder().to_string();
            }
            if last_part_valid {
                self.builder().binary_operation(TokenValue::Add, last_part, FEEDBACK_IS_EMBEDDED);
            }
            last_part_valid = false;
            i += 1;
        }
        if !(*parts.last()).is_empty() {
            self.builder().store_accumulator_in_register(last_part);
            self.builder().load_literal_ast_raw_string(*parts.last());
            self.builder().binary_operation(TokenValue::Add, last_part, FEEDBACK_IS_EMBEDDED);
        }
    }

    pub unsafe fn build_this_variable_load(&self) {
        let receiver_scope = self.closure_scope().get_receiver_scope();
        let var = receiver_scope.receiver();
        // TODO(littledan): implement 'this' hole check elimination.
        let hole_check_mode: HoleCheckMode = if is_derived_constructor(receiver_scope.function_kind()) {
            HoleCheckMode::Required
        } else {
            HoleCheckMode::Elided
        };
        self.build_variable_load(var, hole_check_mode, TypeofMode::NotInside);
    }

    pub unsafe fn visit_this_expression(&self, expr: Ptr<ThisExpression>) { self.build_this_variable_load(); }

    pub unsafe fn visit_super_call_reference(&self, expr: Ptr<SuperCallReference>) {
        // Handled by visit_call().
        unreachable!()
    }

    pub unsafe fn visit_super_property_reference(&self, expr: Ptr<SuperPropertyReference>) {
        // Handled by VisitAssignment(), visit_call(), visit_delete() and
        // visit_property_load().
        unreachable!()
    }

    pub unsafe fn visit_comma_expression(&self, binop: Ptr<BinaryOperation>) {
        self.visit_for_effect(binop.left());
        self.builder().set_expression_as_statement_position(binop.right(), true);
        self.visit(binop.right().cast());
    }

    pub unsafe fn visit_nary_comma_expression(&self, expr: Ptr<NaryOperation>) {
        rt::dcheck!(expr.subsequent_length() > 0);
        self.visit_for_effect(expr.first());
        let mut i: usize = 0;
        while i < expr.subsequent_length().wrapping_sub(1) {
            self.builder().set_expression_as_statement_position(expr.subsequent(i), true);
            self.visit_for_effect(expr.subsequent(i));
            i += 1;
        }
        self.builder()
            .set_expression_as_statement_position(expr.subsequent(expr.subsequent_length().wrapping_sub(1)), true);
        self.visit(expr.subsequent(expr.subsequent_length().wrapping_sub(1)).cast());
    }

    /// Visit a (non-RHS) test for a logical op, which falls through if the test
    /// fails or jumps to the appropriate labels if it succeeds.
    pub unsafe fn visit_logical_test_sub_expression(
        &self,
        token: TokenValue,
        expr: Ptr<Expression>,
        then_labels: Ptr<BytecodeLabels>,
        else_labels: Ptr<BytecodeLabels>,
        coverage_slot: i32,
    ) {
        rt::dcheck!(matches!(token, TokenValue::Or | TokenValue::And | TokenValue::Nullish));
        rt::object!(test_next = BytecodeLabels::construct(self.zone()));
        if matches!(token, TokenValue::Or) {
            self.visit_for_test(expr, then_labels, test_next, TestFallthrough::Else);
        } else if matches!(token, TokenValue::And) {
            self.visit_for_test(expr, test_next, else_labels, TestFallthrough::Then);
        } else {
            rt::dcheck!(matches!(token, TokenValue::Nullish));
            self.visit_for_nullish_test(expr, then_labels, test_next, else_labels);
        }
        test_next.bind(self.builder());
        self.build_increment_block_coverage_counter_if_enabled(coverage_slot);
    }

    /// Visit a logical OR/AND within a test context, rewiring the jumps based
    /// on the expression values.
    pub unsafe fn visit_logical_test(
        &self,
        token: TokenValue,
        left: Ptr<Expression>,
        right: Ptr<Expression>,
        right_coverage_slot: i32,
    ) {
        rt::dcheck!(matches!(token, TokenValue::Or | TokenValue::And | TokenValue::Nullish));
        let test_result = self.execution_result().as_test();
        let then_labels = test_result.then_labels();
        let else_labels = test_result.else_labels();
        let fallthrough = test_result.fallthrough();
        self.visit_logical_test_sub_expression(token, left, then_labels, else_labels, right_coverage_slot);
        // The last test has the same then, else and fallthrough as the parent test.
        let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
        self.visit_for_test(right, then_labels, else_labels, fallthrough);
    }

    pub unsafe fn visit_nary_logical_test(
        &self,
        token: TokenValue,
        expr: Ptr<NaryOperation>,
        coverage_slots: Ptr<NaryCodeCoverageSlots>,
    ) {
        rt::dcheck!(matches!(token, TokenValue::Or | TokenValue::And | TokenValue::Nullish));
        rt::dcheck!(expr.subsequent_length() > 0);
        let test_result = self.execution_result().as_test();
        let then_labels = test_result.then_labels();
        let else_labels = test_result.else_labels();
        let fallthrough = test_result.fallthrough();
        self.visit_logical_test_sub_expression(
            token,
            expr.first(),
            then_labels,
            else_labels,
            coverage_slots.get_slot_for(0),
        );
        let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
        let mut i: usize = 0;
        while i < expr.subsequent_length().wrapping_sub(1) {
            self.visit_logical_test_sub_expression(
                token,
                expr.subsequent(i),
                then_labels,
                else_labels,
                coverage_slots.get_slot_for(i + 1),
            );
            i += 1;
        }
        // The last test has the same then, else and fallthrough as the parent test.
        self.visit_for_test(
            expr.subsequent(expr.subsequent_length().wrapping_sub(1)),
            then_labels,
            else_labels,
            fallthrough,
        );
    }

    /// Helpers for binary and nary logical op value expressions.
    pub unsafe fn visit_logical_or_sub_expression(
        &self,
        expr: Ptr<Expression>,
        end_labels: Ptr<BytecodeLabels>,
        coverage_slot: i32,
    ) -> bool {
        if expr.to_boolean_is_true() {
            self.visit_for_accumulator_value(expr);
            end_labels.bind(self.builder());
            return true;
        } else if !expr.to_boolean_is_false() {
            let type_hint = self.visit_for_accumulator_value(expr);
            self.builder().jump_if_true(Self::to_boolean_mode_from_type_hint(type_hint), end_labels.make());
        }
        self.build_increment_block_coverage_counter_if_enabled(coverage_slot);
        false
    }

    pub unsafe fn visit_logical_and_sub_expression(
        &self,
        expr: Ptr<Expression>,
        end_labels: Ptr<BytecodeLabels>,
        coverage_slot: i32,
    ) -> bool {
        if expr.to_boolean_is_false() {
            self.visit_for_accumulator_value(expr);
            end_labels.bind(self.builder());
            return true;
        } else if !expr.to_boolean_is_true() {
            let type_hint = self.visit_for_accumulator_value(expr);
            self.builder().jump_if_false(Self::to_boolean_mode_from_type_hint(type_hint), end_labels.make());
        }
        self.build_increment_block_coverage_counter_if_enabled(coverage_slot);
        false
    }

    /// Helper for binary and nary nullish op value expressions.
    pub unsafe fn visit_nullish_sub_expression(
        &self,
        expr: Ptr<Expression>,
        end_labels: Ptr<BytecodeLabels>,
        coverage_slot: i32,
    ) -> bool {
        if expr.is_literal_but_not_null_or_undefined() {
            self.visit_for_accumulator_value(expr);
            end_labels.bind(self.builder());
            return true;
        } else if !expr.is_null_or_undefined_literal() {
            self.visit_for_accumulator_value(expr);
            let mut is_null_or_undefined = BytecodeLabel::new();
            self.builder().jump_if_undefined_or_null(is_null_or_undefined.p()).jump(end_labels.make());
            self.builder().bind(is_null_or_undefined.p());
        }
        self.build_increment_block_coverage_counter_if_enabled(coverage_slot);
        false
    }

    pub unsafe fn visit_logical_or_expression(&self, binop: Ptr<BinaryOperation>) {
        let left = binop.left();
        let right = binop.right();
        let right_coverage_slot =
            self.allocate_block_coverage_slot_if_enabled(binop.base.base.p(), SourceRangeKind::Right);
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if left.to_boolean_is_true() {
                self.builder().jump(test_result.new_then_label());
            } else if left.to_boolean_is_false() && right.to_boolean_is_false() {
                self.build_increment_block_coverage_counter_if_enabled(right_coverage_slot);
                self.builder().jump(test_result.new_else_label());
            } else {
                self.visit_logical_test(TokenValue::Or, left, right, right_coverage_slot);
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_logical_or_sub_expression(left, end_labels, right_coverage_slot) {
                return;
            }
            self.visit_in_hole_check_elision_scope_for_accumulator_value(right);
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn visit_nary_logical_or_expression(&self, expr: Ptr<NaryOperation>) {
        let first = expr.first();
        rt::dcheck!(expr.subsequent_length() > 0);
        rt::scoped!(NaryCodeCoverageSlots, coverage_slots = NaryCodeCoverageSlots::new(self.p(), expr));
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if first.to_boolean_is_true() {
                self.builder().jump(test_result.new_then_label());
            } else {
                self.visit_nary_logical_test(TokenValue::Or, expr, coverage_slots.p());
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_logical_or_sub_expression(first, end_labels, coverage_slots.get_slot_for(0)) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            let mut i: usize = 0;
            while i < expr.subsequent_length().wrapping_sub(1) {
                if self.visit_logical_or_sub_expression(
                    expr.subsequent(i),
                    end_labels,
                    coverage_slots.get_slot_for(i + 1),
                ) {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's true, because we need its
            // actual value.
            self.visit_for_accumulator_value(expr.subsequent(expr.subsequent_length().wrapping_sub(1)));
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn visit_logical_and_expression(&self, binop: Ptr<BinaryOperation>) {
        let left = binop.left();
        let right = binop.right();
        let right_coverage_slot =
            self.allocate_block_coverage_slot_if_enabled(binop.base.base.p(), SourceRangeKind::Right);
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if left.to_boolean_is_false() {
                self.builder().jump(test_result.new_else_label());
            } else if left.to_boolean_is_true() && right.to_boolean_is_true() {
                self.build_increment_block_coverage_counter_if_enabled(right_coverage_slot);
                self.builder().jump(test_result.new_then_label());
            } else {
                self.visit_logical_test(TokenValue::And, left, right, right_coverage_slot);
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_logical_and_sub_expression(left, end_labels, right_coverage_slot) {
                return;
            }
            self.visit_in_hole_check_elision_scope_for_accumulator_value(right);
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn visit_nary_logical_and_expression(&self, expr: Ptr<NaryOperation>) {
        let first = expr.first();
        rt::dcheck!(expr.subsequent_length() > 0);
        rt::scoped!(NaryCodeCoverageSlots, coverage_slots = NaryCodeCoverageSlots::new(self.p(), expr));
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if first.to_boolean_is_false() {
                self.builder().jump(test_result.new_else_label());
            } else {
                self.visit_nary_logical_test(TokenValue::And, expr, coverage_slots.p());
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_logical_and_sub_expression(first, end_labels, coverage_slots.get_slot_for(0)) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            let mut i: usize = 0;
            while i < expr.subsequent_length().wrapping_sub(1) {
                if self.visit_logical_and_sub_expression(
                    expr.subsequent(i),
                    end_labels,
                    coverage_slots.get_slot_for(i + 1),
                ) {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's false, because we need its
            // actual value.
            self.visit_for_accumulator_value(expr.subsequent(expr.subsequent_length().wrapping_sub(1)));
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn visit_nullish_expression(&self, binop: Ptr<BinaryOperation>) {
        let left = binop.left();
        let right = binop.right();
        let right_coverage_slot =
            self.allocate_block_coverage_slot_if_enabled(binop.base.base.p(), SourceRangeKind::Right);
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if left.is_literal_but_not_null_or_undefined() && left.to_boolean_is_true() {
                self.builder().jump(test_result.new_then_label());
            } else if left.is_null_or_undefined_literal() && right.is_null_or_undefined_literal() {
                self.build_increment_block_coverage_counter_if_enabled(right_coverage_slot);
                self.builder().jump(test_result.new_else_label());
            } else {
                self.visit_logical_test(TokenValue::Nullish, left, right, right_coverage_slot);
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_nullish_sub_expression(left, end_labels, right_coverage_slot) {
                return;
            }
            self.visit_in_hole_check_elision_scope_for_accumulator_value(right);
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn visit_nary_nullish_expression(&self, expr: Ptr<NaryOperation>) {
        let first = expr.first();
        rt::dcheck!(expr.subsequent_length() > 0);
        rt::scoped!(NaryCodeCoverageSlots, coverage_slots = NaryCodeCoverageSlots::new(self.p(), expr));
        if self.execution_result().is_test() {
            let test_result = self.execution_result().as_test();
            if first.is_literal_but_not_null_or_undefined() && first.to_boolean_is_true() {
                self.builder().jump(test_result.new_then_label());
            } else {
                self.visit_nary_logical_test(TokenValue::Nullish, expr, coverage_slots.p());
            }
            test_result.set_result_consumed_by_test();
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(self.zone()));
            if self.visit_nullish_sub_expression(first, end_labels, coverage_slots.get_slot_for(0)) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
            let mut i: usize = 0;
            while i < expr.subsequent_length().wrapping_sub(1) {
                if self.visit_nullish_sub_expression(expr.subsequent(i), end_labels, coverage_slots.get_slot_for(i + 1))
                {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's nullish, because we need its
            // actual value.
            self.visit_for_accumulator_value(expr.subsequent(expr.subsequent_length().wrapping_sub(1)));
            end_labels.bind(self.builder());
        }
    }

    pub unsafe fn build_new_local_activation_context(&self) {
        rt::object!(value_execution_result = ValueResultScope::construct(self.p()));
        let scope = self.closure_scope().cast::<Scope>();
        let _cmp = self.current_scope() == self.closure_scope().cast();
        rt::check!(_cmp, v8_fatal, c"current_scope() == closure_scope()");
        // Create the appropriate context.
        rt::dcheck!(scope.is_function_scope() || scope.is_eval_scope());
        let slot_count = scope.num_heap_slots().wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32);
        if slot_count <= ConstructorBuiltins::maximum_function_context_slots() {
            match scope.scope_type() {
                ScopeType::EVAL_SCOPE => {
                    self.builder().create_eval_context(scope, slot_count);
                }
                ScopeType::FUNCTION_SCOPE => {
                    self.builder().create_function_context(scope, slot_count);
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            let arg = self.register_allocator().new_register();
            self.builder()
                .load_literal_scope(scope)
                .store_accumulator_in_register(arg)
                .call_runtime_with_arg(FunctionId::NewFunctionContext, arg);
            self.register_allocator().release_register(arg);
        }
    }

    pub unsafe fn build_local_activation_context_initialization(&self) {
        let scope = self.closure_scope();
        if scope.has_this_declaration() && scope.receiver().is_context_slot() {
            let variable = scope.receiver();
            let receiver = self.builder().receiver();
            // Context variable (at bottom of the context chain).
            rt::dcheck!(0 == Scope::context_chain_length(&*scope, variable.scope()));
            self.builder().load_accumulator_with_register(receiver).store_context_slot(
                self.execution_context().reg(),
                variable,
                0,
            );
        }
        // Copy parameters into context if necessary.
        let num_parameters = scope.num_parameters();
        for i in 0..num_parameters {
            let variable = scope.parameter(i);
            if !variable.is_context_slot() {
                continue;
            }
            let parameter = self.builder().parameter(i);
            // Context variable (at bottom of the context chain).
            rt::dcheck!(0 == Scope::context_chain_length(&*scope, variable.scope()));
            self.builder().load_accumulator_with_register(parameter).store_context_slot(
                self.execution_context().reg(),
                variable,
                0,
            );
        }
    }

    pub unsafe fn build_new_local_block_context(&self, scope: Ptr<Scope>) {
        rt::object!(value_execution_result = ValueResultScope::construct(self.p()));
        rt::dcheck!(scope.is_block_scope());
        self.builder().create_block_context(scope);
    }

    pub unsafe fn build_new_local_with_context(&self, scope: Ptr<Scope>) {
        rt::object!(value_execution_result = ValueResultScope::construct(self.p()));
        let extension_object = self.register_allocator().new_register();
        self.builder().to_object(extension_object);
        self.builder().create_with_context(extension_object, scope);
        self.register_allocator().release_register(extension_object);
    }

    pub unsafe fn build_new_local_catch_context(&self, scope: Ptr<Scope>) {
        rt::object!(value_execution_result = ValueResultScope::construct(self.p()));
        // DCHECK(scope->catch_variable()->is_context_slot());
        let exception = self.register_allocator().new_register();
        self.builder().store_accumulator_in_register(exception);
        self.builder().create_catch_context(exception, scope);
        self.register_allocator().release_register(exception);
    }

    pub unsafe fn visit_literal_accessor(&self, property: Ptr<LiteralProperty>, value_out: Register) {
        if property.is_null() {
            self.builder().load_null().store_accumulator_in_register(value_out);
        } else {
            self.visit_for_register_value_with_destination(property.value(), value_out);
        }
    }

    pub unsafe fn visit_arguments_object(&self, variable: Ptr<Variable>) {
        if variable.is_null() {
            return;
        }
        rt::dcheck!(variable.is_context_slot() || variable.is_stack_allocated());
        // Allocate and initialize a new arguments object and assign to the
        // {arguments} variable.
        self.builder().create_arguments(self.closure_scope().get_arguments_type());
        self.build_variable_assignment(variable, TokenValue::Assign, HoleCheckMode::Elided, LookupHoistingMode::Normal);
    }

    pub unsafe fn visit_rest_arguments_array(&self, rest: Ptr<Variable>) {
        if rest.is_null() {
            return;
        }
        // Allocate and initialize a new rest parameter and assign to the {rest}
        // variable.
        self.builder().create_arguments(CreateArgumentsType::RestParameter);
        rt::dcheck!(rest.is_context_slot() || rest.is_stack_allocated());
        self.build_variable_assignment(rest, TokenValue::Assign, HoleCheckMode::Elided, LookupHoistingMode::Normal);
    }

    pub unsafe fn visit_this_function_variable(&self, variable: Ptr<Variable>) {
        if variable.is_null() {
            return;
        }
        // Store the closure we were called with in the given variable.
        self.builder().load_accumulator_with_register(Register::function_closure());
        self.build_variable_assignment(variable, TokenValue::Init, HoleCheckMode::Elided, LookupHoistingMode::Normal);
    }

    pub unsafe fn visit_new_target_variable(&self, variable: Ptr<Variable>) {
        if variable.is_null() {
            return;
        }
        // The generator resume trampoline abuses the new.target register
        // to pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructible, so don't
        // assign anything to the new.target variable.
        if is_resumable_function(self.info().literal().kind()) {
            return;
        }
        if matches!(variable.location(), VariableLocation::LOCAL) {
            // The new.target register was already assigned by entry trampoline.
            rt::dcheck!(self.incoming_new_target().index() == self.get_register_for_local_variable(variable).index());
            return;
        }
        // Store the new target we were called with in the given variable.
        self.builder().load_accumulator_with_register(self.incoming_new_target());
        self.build_variable_assignment(variable, TokenValue::Init, HoleCheckMode::Elided, LookupHoistingMode::Normal);
    }

    /// Create a generator object if necessary and initialize the
    /// {.generator_object} variable.
    pub unsafe fn build_generator_object_variable_initialization(&self) {
        rt::dcheck!(is_resumable_function(self.info().literal().kind()));
        let generator_object_var = self.closure_scope().generator_object_var();
        let _register_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
        let args = self.register_allocator().new_register_list(2);
        let function_id: FunctionId = if (is_async_function(self.info().literal().kind())
            && !is_async_generator_function(self.info().literal().kind()))
            || is_module_with_top_level_await(self.info().literal().kind())
        {
            FunctionId::InlineAsyncFunctionEnter
        } else {
            FunctionId::InlineCreateJSGeneratorObject
        };
        self.builder()
            .move_register(Register::function_closure(), args.index(0))
            .move_register(self.builder().receiver(), args.index(1))
            .call_runtime_with_args(function_id, args)
            .store_accumulator_in_register(self.generator_object());
        if matches!(generator_object_var.location(), VariableLocation::LOCAL) {
            // The generator object register is already set to the variable's local
            // register.
            rt::dcheck!(
                self.generator_object().index() == self.get_register_for_local_variable(generator_object_var).index()
            );
        } else {
            self.build_variable_assignment(
                generator_object_var,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
    }

    pub unsafe fn build_push_undefined_into_register_list(&self, reg_list: Ptr<RegisterList>) {
        let reg = self.register_allocator().grow_register_list(reg_list);
        self.builder().load_undefined().store_accumulator_in_register(reg);
    }

    pub unsafe fn build_load_property_key(&self, property: Ptr<LiteralProperty>, out_reg: Register) {
        if property.key().is_string_literal() {
            self.builder()
                .load_literal_ast_raw_string(property.key().as_literal_mut().as_raw_string())
                .store_accumulator_in_register(out_reg);
        } else {
            self.visit_for_accumulator_value(property.key());
            self.builder().to_name().store_accumulator_in_register(out_reg);
        }
    }

    pub unsafe fn allocate_block_coverage_slot_if_enabled(&self, node: Ptr<AstNode>, kind: SourceRangeKind) -> i32 {
        if self.block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            self.block_coverage_builder.allocate_block_coverage_slot(node.cast(), kind)
        }
    }

    pub unsafe fn allocate_nary_block_coverage_slot_if_enabled(&self, node: Ptr<NaryOperation>, index: usize) -> i32 {
        if self.block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            self.block_coverage_builder.allocate_nary_block_coverage_slot(node, index)
        }
    }

    pub unsafe fn allocate_conditional_chain_block_coverage_slot_if_enabled(
        &self,
        node: Ptr<ConditionalChain>,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        if self.block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            self.block_coverage_builder.allocate_conditional_chain_block_coverage_slot(node, kind, index)
        }
    }

    pub unsafe fn build_increment_block_coverage_counter_if_enabled_ast_node(
        &self,
        node: Ptr<AstNode>,
        kind: SourceRangeKind,
    ) {
        if self.block_coverage_builder.is_null() {
            return;
        }
        self.block_coverage_builder.increment_block_counter_zone_object(node.cast(), kind);
    }

    pub unsafe fn build_increment_block_coverage_counter_if_enabled(&self, coverage_array_slot: i32) {
        if !self.block_coverage_builder.is_null() {
            self.block_coverage_builder.increment_block_counter(coverage_array_slot);
        }
    }

    /// Visitors for obtaining expression result in the accumulator, in a
    /// register, or just getting the effect. Some visitors return a TypeHint
    /// which specifies the type of the result of the visited expression.
    /// Visits the expression |expr| and places the result in the accumulator.
    pub unsafe fn visit_for_accumulator_value(&self, expr: Ptr<Expression>) -> TypeHint {
        rt::object!(accumulator_scope = ValueResultScope::construct(self.p()));
        self.visit_for_accumulator_value_impl(expr, accumulator_scope)
    }

    pub unsafe fn visit_for_accumulator_value_as_property_key(&self, expr: Ptr<Expression>) -> TypeHint {
        rt::object!(
            accumulator_scope =
                ValueResultScope::construct_with_kind(self.p(), ExpressionResultScopeKind::ValueAsPropertyKey)
        );
        self.visit_for_accumulator_value_impl(expr, accumulator_scope)
    }

    pub unsafe fn visit_for_accumulator_value_impl(
        &self,
        expr: Ptr<Expression>,
        accumulator_scope: Ptr<ValueResultScope>,
    ) -> TypeHint {
        self.visit(expr.cast());
        // Record the type hint for the result of current expression in accumulator.
        let type_hint = accumulator_scope.type_hint();
        let optimizer = self.builder().get_register_optimizer();
        if !optimizer.is_null() && type_hint != Self::UNKNOWN {
            optimizer.set_type_hint_for_accumulator(type_hint);
        }
        type_hint
    }

    pub unsafe fn visit_for_accumulator_value_or_the_hole(&self, expr: Ptr<Expression>) {
        if expr.is_null() {
            self.builder().load_the_hole();
        } else {
            self.visit_for_accumulator_value(expr);
        }
    }

    /// Visits the expression |expr| and discards the result.
    pub unsafe fn visit_for_effect(&self, expr: Ptr<Expression>) {
        rt::object!(effect_scope = EffectResultScope::construct(self.p()));
        self.visit(expr.cast());
    }

    /// Visits the expression |expr| and returns the register containing
    /// the expression result.
    pub unsafe fn visit_for_register_value(&self, expr: Ptr<Expression>) -> Register {
        self.visit_for_accumulator_value(expr);
        let result = self.register_allocator().new_register();
        self.builder().store_accumulator_in_register(result);
        result
    }

    /// Visits the expression |expr| and stores the expression result in
    /// |destination|.
    #[inline(always)]
    pub unsafe fn visit_for_register_value_with_destination(&self, expr: Ptr<Expression>, destination: Register) {
        rt::object!(register_scope = ValueResultScope::construct(self.p()));
        self.visit(expr.cast());
        self.builder().store_accumulator_in_register(destination);
    }

    /// Visits the expression |expr| and pushes the result into a new register
    /// added to the end of |reg_list|.
    pub unsafe fn visit_and_push_into_register_list(&self, expr: Ptr<Expression>, reg_list: Ptr<RegisterList>) {
        {
            rt::object!(register_scope = ValueResultScope::construct(self.p()));
            self.visit(expr.cast());
        }
        // Grow the register list after visiting the expression to avoid reserving
        // the register across the expression evaluation, which could cause memory
        // leaks for deep expressions due to dead objects being kept alive by pointers
        // in registers.
        let destination = self.register_allocator().grow_register_list(reg_list);
        self.builder().store_accumulator_in_register(destination);
    }

    pub unsafe fn build_test(
        &self,
        mode: ToBooleanMode,
        then_labels: Ptr<BytecodeLabels>,
        else_labels: Ptr<BytecodeLabels>,
        fallthrough: TestFallthrough,
    ) {
        match fallthrough {
            TestFallthrough::Then => {
                self.builder().jump_if_false(mode, else_labels.make());
            }
            TestFallthrough::Else => {
                self.builder().jump_if_true(mode, then_labels.make());
            }
            TestFallthrough::None => {
                self.builder().jump_if_true(mode, then_labels.make());
                self.builder().jump(else_labels.make());
            }
        }
    }

    /// Visits the expression |expr| for testing its boolean value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn visit_for_test(
        &self,
        expr: Ptr<Expression>,
        mut then_labels: Ptr<BytecodeLabels>,
        mut else_labels: Ptr<BytecodeLabels>,
        mut fallthrough: TestFallthrough,
    ) {
        let result_consumed: bool;
        let type_hint: TypeHint;
        {
            // To make sure that all temporary registers are returned before generating
            // jumps below, we ensure that the result scope is deleted before doing so.
            // Dead registers might be materialized otherwise.
            rt::object!(test_result = TestResultScope::construct(self.p(), then_labels, else_labels, fallthrough));
            self.visit(expr.cast());
            result_consumed = test_result.result_consumed_by_test();
            type_hint = test_result.type_hint();
            // Labels and fallthrough might have been mutated, so update based on
            // TestResultScope.
            then_labels = test_result.then_labels();
            else_labels = test_result.else_labels();
            fallthrough = test_result.fallthrough();
        }
        if !result_consumed {
            self.build_test(Self::to_boolean_mode_from_type_hint(type_hint), then_labels, else_labels, fallthrough);
        }
    }

    /// Visits the expression |expr| for testing its nullish value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn visit_for_nullish_test(
        &self,
        expr: Ptr<Expression>,
        then_labels: Ptr<BytecodeLabels>,
        test_next_labels: Ptr<BytecodeLabels>,
        else_labels: Ptr<BytecodeLabels>,
    ) {
        // Nullish short circuits on undefined or null, otherwise we fall back to
        // build_test with no fallthrough.
        // TODO(joshualitt): We should do this in a TestResultScope.
        let type_hint = self.visit_for_accumulator_value(expr);
        let mode = Self::to_boolean_mode_from_type_hint(type_hint);
        // Skip the nullish shortcircuit if we already have a boolean.
        if !matches!(mode, ToBooleanMode::AlreadyBoolean) {
            self.builder().jump_if_undefined_or_null(test_next_labels.make());
        }
        self.build_test(mode, then_labels, else_labels, TestFallthrough::None);
    }

    pub unsafe fn visit_in_same_test_execution_scope(&self, expr: Ptr<Expression>) {
        rt::dcheck!(self.execution_result().is_test());
        {
            let _reg_scope = rt::scoped(RegisterAllocationScope::new(self.p()));
            self.visit(expr.cast());
        }
        if !self.execution_result().as_test().result_consumed_by_test() {
            let result_scope = self.execution_result().as_test();
            self.build_test(
                Self::to_boolean_mode_from_type_hint(result_scope.type_hint()),
                result_scope.then_labels(),
                result_scope.else_labels(),
                result_scope.fallthrough(),
            );
            result_scope.set_result_consumed_by_test();
        }
    }

    /// Visit a statement and switch scopes, the context is in the accumulator.
    pub unsafe fn visit_in_scope(&self, stmt: Ptr<Statement>, scope: Ptr<Scope>) {
        // DCHECK(scope->declarations()->is_empty());
        let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(self.p(), scope));
        rt::object!(
            context_scope =
                BytecodeGeneratorContextScope::construct(self.p(), scope, Register::new(Register::INVALID_INDEX))
        );
        self.visit(stmt.cast());
    }

    pub unsafe fn visit_in_hole_check_elision_scope_for_accumulator_value(&self, expr: Ptr<Expression>) -> TypeHint {
        let _elider = rt::scoped(HoleCheckElisionScope::new(self.p()));
        self.visit_for_accumulator_value(expr)
    }

    // DCHECK_EQ(VariableLocation::LOCAL, variable->location());
    pub unsafe fn get_register_for_local_variable(&self, variable: Ptr<Variable>) -> Register {
        self.builder().local(variable.index())
    }

    pub unsafe fn get_type_hint_for_local_variable(&self, variable: Ptr<Variable>) -> TypeHint {
        let optimizer = self.builder().get_register_optimizer();
        if !optimizer.is_null() {
            let reg = self.get_register_for_local_variable(variable);
            return optimizer.get_type_hint(reg);
        }
        Self::ANY
    }

    #[inline]
    pub unsafe fn function_kind(&self) -> FunctionKind { self.info().literal().kind() }

    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode { self.current_scope().language_mode() }

    #[inline]
    pub unsafe fn incoming_new_target(&self) -> Register {
        rt::dcheck!(!is_resumable_function(self.info().literal().kind()));
        sbxcheck!(self.incoming_new_target_or_generator.is_valid(), c"incoming_new_target_or_generator_.is_valid()");
        self.incoming_new_target_or_generator
    }

    #[inline]
    pub unsafe fn generator_object(&self) -> Register {
        rt::dcheck!(is_resumable_function(self.info().literal().kind()));
        sbxcheck!(self.incoming_new_target_or_generator.is_valid(), c"incoming_new_target_or_generator_.is_valid()");
        self.incoming_new_target_or_generator
    }

    #[inline]
    pub unsafe fn feedback_spec(&self) -> Ptr<FeedbackVectorSpec> { self.info().feedback_vector_spec() }

    #[inline]
    // DCHECK(!slot.is_invalid());
    pub unsafe fn feedback_index(&self, slot: FeedbackSlot) -> i32 { FeedbackVector::get_index(slot) }

    /// Returns a cached slot, or create and cache a new slot if one doesn't
    /// already exists.
    pub unsafe fn get_cached_load_global_ic_slot(
        &self,
        typeof_mode: TypeofMode,
        variable: Ptr<Variable>,
    ) -> FeedbackSlot {
        let slot_kind: SlotKind = if matches!(typeof_mode, TypeofMode::Inside) {
            SlotKind::LoadGlobalInsideTypeof
        } else {
            SlotKind::LoadGlobalNotInsideTypeof
        };
        let mut slot = FeedbackSlot::with_id(self.feedback_slot_cache().get(slot_kind, variable));
        if !slot.is_invalid() {
            return slot;
        }
        slot = self.feedback_spec().add_load_global_ic_slot(typeof_mode);
        self.feedback_slot_cache().put(slot_kind, variable, self.feedback_index(slot));
        slot
    }

    pub unsafe fn get_cached_store_global_ic_slot(
        &self,
        language_mode: LanguageMode,
        variable: Ptr<Variable>,
    ) -> FeedbackSlot {
        let slot_kind: SlotKind =
            if is_strict(language_mode) { SlotKind::StoreGlobalStrict } else { SlotKind::StoreGlobalSloppy };
        let mut slot = FeedbackSlot::with_id(self.feedback_slot_cache().get(slot_kind, variable));
        if !slot.is_invalid() {
            return slot;
        }
        slot = self.feedback_spec().add_store_global_ic_slot(language_mode);
        self.feedback_slot_cache().put(slot_kind, variable, self.feedback_index(slot));
        slot
    }

    pub unsafe fn get_cached_load_ic_slot(&self, expr: Ptr<Expression>, name: Ptr<AstRawString>) -> FeedbackSlot {
        rt::dcheck!(!expr.base.is_super_property_reference());
        if !V8_FLAGS.ignition_share_named_property_feedback.to_value() {
            return self.feedback_spec().add_load_ic_slot();
        }
        let slot_kind = SlotKind::LoadProperty;
        if !expr.is_variable_proxy() {
            return self.feedback_spec().add_load_ic_slot();
        }
        let proxy = expr.as_variable_proxy();
        let mut slot = FeedbackSlot::with_id(self.feedback_slot_cache().get_i32(slot_kind, proxy.var().index(), name));
        if !slot.is_invalid() {
            return slot;
        }
        slot = self.feedback_spec().add_load_ic_slot();
        self.feedback_slot_cache().put_i32(slot_kind, proxy.var().index(), name, self.feedback_index(slot));
        slot
    }

    pub unsafe fn get_cached_load_super_ic_slot(&self, name: Ptr<AstRawString>) -> FeedbackSlot {
        if !V8_FLAGS.ignition_share_named_property_feedback.to_value() {
            return self.feedback_spec().add_load_ic_slot();
        }
        let slot_kind = SlotKind::LoadSuperProperty;
        let mut slot = FeedbackSlot::with_id(self.feedback_slot_cache().get_ast_raw_string(slot_kind, name));
        if !slot.is_invalid() {
            return slot;
        }
        slot = self.feedback_spec().add_load_ic_slot();
        self.feedback_slot_cache().put_ast_raw_string(slot_kind, name, self.feedback_index(slot));
        slot
    }

    pub unsafe fn get_cached_store_ic_slot(&self, expr: Ptr<Expression>, name: Ptr<AstRawString>) -> FeedbackSlot {
        if !V8_FLAGS.ignition_share_named_property_feedback.to_value() {
            return self.feedback_spec().add_store_ic_slot(self.language_mode());
        }
        let slot_kind: SlotKind =
            if is_strict(self.language_mode()) { SlotKind::SetNamedStrict } else { SlotKind::SetNamedSloppy };
        if !expr.is_variable_proxy() {
            return self.feedback_spec().add_store_ic_slot(self.language_mode());
        }
        let proxy = expr.as_variable_proxy();
        let mut slot = FeedbackSlot::with_id(self.feedback_slot_cache().get_i32(slot_kind, proxy.var().index(), name));
        if !slot.is_invalid() {
            return slot;
        }
        slot = self.feedback_spec().add_store_ic_slot(self.language_mode());
        self.feedback_slot_cache().put_i32(slot_kind, proxy.var().index(), name, self.feedback_index(slot));
        slot
    }

    pub unsafe fn get_new_closure_slot(&self, literal: Ptr<FunctionLiteral>) -> i32 {
        // DCHECK_EQ(feedback_slot_cache()->Get(FeedbackSlotCache::SlotKind::ClosureFeedbackCell, literal), -1);
        let index = self
            .feedback_spec()
            .add_create_closure_parameter_count(js_parameter_count(literal.parameter_count()) as u16);
        index
    }

    pub unsafe fn get_dummy_compare_ic_slot(&self) -> FeedbackSlot { self.dummy_feedback_slot.get() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/interpreter/bytecode_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
